use super::{InputEvent, SystemStatus};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, GetCurrentThreadId, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetClassNameW, GetCursorInfo, GetCursorPos,
    GetForegroundWindow, GetMessageW, GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible,
    LoadCursorW, PostThreadMessageW, SetWindowLongW, SetWindowPos, SetWindowsHookExW, ShowWindow,
    UnhookWindowsHookEx, CURSORINFO, CURSOR_SHOWING, EVENT_SYSTEM_MOVESIZEEND,
    EVENT_SYSTEM_MOVESIZESTART, GWL_EXSTYLE, GWL_STYLE, HHOOK, HWND_TOPMOST, IDC_APPSTARTING,
    IDC_WAIT, MSG, MSLLHOOKSTRUCT, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE, WH_MOUSE_LL, WINEVENT_OUTOFCONTEXT, WM_APP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WS_EX_TOPMOST, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX,
};

const MAX_QUEUED_EVENTS: usize = 256;
const VOLUME_POLL_INTERVAL: Duration = Duration::from_millis(400);
const STATUS_POLL_INTERVAL: Duration = Duration::from_millis(200);
const WM_REHOOK: u32 = WM_APP + 1;
const TIMER_ACCESS_FLAGS: u32 = 0x0010_0002; // SYNCHRONIZE | TIMER_MODIFY_STATE

static LAST_MOUSE_TICK: AtomicU32 = AtomicU32::new(0);
static LAST_HOOK_TICK: AtomicU32 = AtomicU32::new(0);

struct HookState {
    last_polled_cursor: AtomicU64,
    has_polled_cursor: AtomicBool,
    last_rehook_tick: AtomicU32,
    last_fg_hwnd: AtomicIsize,
    self_hwnd: AtomicIsize,
    events: Mutex<VecDeque<InputEvent>>,
}

impl HookState {
    fn new(self_hwnd: isize) -> Self {
        let now = unsafe { GetTickCount() };
        LAST_MOUSE_TICK.store(now, Ordering::Relaxed);
        LAST_HOOK_TICK.store(now, Ordering::Relaxed);
        Self {
            last_polled_cursor: AtomicU64::new(0),
            has_polled_cursor: AtomicBool::new(false),
            last_rehook_tick: AtomicU32::new(now),
            last_fg_hwnd: AtomicIsize::new(0),
            self_hwnd: AtomicIsize::new(self_hwnd),
            events: Mutex::new(VecDeque::with_capacity(32)),
        }
    }

    fn try_push_event(&self, ev: InputEvent) {
        if let Ok(mut q) = self.events.try_lock() {
            if q.len() >= MAX_QUEUED_EVENTS {
                q.pop_front();
            }
            q.push_back(ev);
        }
    }
}

static ACTIVE_HOOK_STATE: Mutex<Option<Arc<HookState>>> = Mutex::new(None);

fn with_active_state_nonblocking(f: impl FnOnce(&HookState)) {
    if let Ok(guard) = ACTIVE_HOOK_STATE.try_lock() {
        if let Some(state) = guard.as_ref() {
            f(state);
        }
    }
}

// Read-only low-level mouse hook: lock-free on WM_MOUSEMOVE, try_lock on buttons/wheel, never blocks events.
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        let now = GetTickCount();
        LAST_HOOK_TICK.store(now, Ordering::Relaxed);
        LAST_MOUSE_TICK.store(now, Ordering::Relaxed);
        let msg = wparam.0 as u32;
        if msg != WM_MOUSEMOVE {
            with_active_state_nonblocking(|state| match msg {
                WM_LBUTTONDOWN => state.try_push_event(InputEvent::ButtonDown(0)),
                WM_LBUTTONUP => state.try_push_event(InputEvent::ButtonUp(0)),
                WM_RBUTTONDOWN => state.try_push_event(InputEvent::ButtonDown(1)),
                WM_RBUTTONUP => state.try_push_event(InputEvent::ButtonUp(1)),
                WM_MBUTTONDOWN => state.try_push_event(InputEvent::ButtonDown(2)),
                WM_MBUTTONUP => state.try_push_event(InputEvent::ButtonUp(2)),
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                    let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
                    let delta = ((info.mouseData >> 16) as i16) as i32;
                    state.try_push_event(InputEvent::Wheel(delta));
                }
                _ => {}
            });
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    with_active_state_nonblocking(|state| {
        if hwnd.0 as isize == state.self_hwnd.load(Ordering::Relaxed) {
            return;
        }
        if event == EVENT_SYSTEM_MOVESIZESTART {
            state.try_push_event(InputEvent::WindowDrag(true));
        } else if event == EVENT_SYSTEM_MOVESIZEEND {
            state.try_push_event(InputEvent::WindowDrag(false));
        }
    });
}

// Read-only CoreAudio endpoint master volume probe. Never modifies user volume.
struct VolumeProbe {
    com_initialized: bool,
    enumerator: Option<IMMDeviceEnumerator>,
    device: Option<IMMDevice>,
    endpoint: Option<IAudioEndpointVolume>,
}

impl VolumeProbe {
    fn new() -> Self {
        Self {
            com_initialized: false,
            enumerator: None,
            device: None,
            endpoint: None,
        }
    }

    fn clear_interfaces(&mut self) {
        self.endpoint = None;
        self.device = None;
        self.enumerator = None;
    }

    fn read(&mut self) -> Option<f32> {
        unsafe {
            if !self.com_initialized {
                let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
                if hr.is_ok() {
                    self.com_initialized = true;
                }
            }
            if self.endpoint.is_none() {
                let enumerator: IMMDeviceEnumerator =
                    match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                        Ok(v) => v,
                        Err(_) => {
                            self.clear_interfaces();
                            return None;
                        }
                    };
                let device = match enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    Ok(v) => v,
                    Err(_) => {
                        self.clear_interfaces();
                        return None;
                    }
                };
                let endpoint: IAudioEndpointVolume = match device.Activate(CLSCTX_ALL, None) {
                    Ok(v) => v,
                    Err(_) => {
                        self.clear_interfaces();
                        return None;
                    }
                };
                self.enumerator = Some(enumerator);
                self.device = Some(device);
                self.endpoint = Some(endpoint);
            }
            match self.endpoint.as_ref()?.GetMasterVolumeLevelScalar() {
                Ok(v) if v.is_finite() => Some(v),
                _ => {
                    self.clear_interfaces();
                    None
                }
            }
        }
    }
}

impl Drop for VolumeProbe {
    fn drop(&mut self) {
        self.clear_interfaces();
        if self.com_initialized {
            unsafe {
                CoUninitialize();
            }
            self.com_initialized = false;
        }
    }
}

// Keylogger-free typing detection: compares GetLastInputInfo() vs mouse-only timestamp.
fn is_typing_ghost() -> bool {
    unsafe {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if !GetLastInputInfo(&mut lii).as_bool() {
            return false;
        }
        let now_tick = GetTickCount();
        let mouse_tick = LAST_MOUSE_TICK.load(Ordering::Relaxed);
        let since_input = now_tick.wrapping_sub(lii.dwTime);
        let since_mouse = now_tick.wrapping_sub(mouse_tick);
        let keyboard_newer = lii.dwTime.wrapping_sub(mouse_tick);
        since_input < 2500
            && since_mouse > 350
            && keyboard_newer > 250
            && keyboard_newer < 60_000
    }
}

fn is_loading_cursor(wait_cursor: isize, busy_cursor: isize) -> bool {
    if wait_cursor == 0 && busy_cursor == 0 {
        return false;
    }
    unsafe {
        let mut ci = CURSORINFO {
            cbSize: std::mem::size_of::<CURSORINFO>() as u32,
            ..Default::default()
        };
        if GetCursorInfo(&mut ci).is_err() {
            return false;
        }
        if (ci.flags.0 & CURSOR_SHOWING.0) == 0 {
            return false;
        }
        let h = ci.hCursor.0 as isize;
        h != 0 && (h == wait_cursor || h == busy_cursor)
    }
}

fn is_fullscreen_active(self_hwnd: isize, cursor_x: i32, cursor_y: i32) -> bool {
    unsafe {
        match SHQueryUserNotificationState() {
            Ok(QUNS_RUNNING_D3D_FULL_SCREEN) | Ok(QUNS_PRESENTATION_MODE) => return true,
            Ok(QUNS_BUSY) => {}
            _ => return false,
        }

        let fg = GetForegroundWindow();
        if fg.0.is_null()
            || fg.0 as isize == self_hwnd
            || IsIconic(fg).as_bool()
            || !IsWindowVisible(fg).as_bool()
        {
            return false;
        }
        let mut buf = [0u16; 128];
        let len = GetClassNameW(fg, &mut buf);
        if len > 0 {
            let class_name = String::from_utf16_lossy(&buf[..len as usize]);
            if matches!(
                class_name.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "NotifyIconOverflowWindow"
                    | "Windows.UI.Core.CoreWindow"
                    | "ApplicationFrameWindow"
                    | "XamlExplorerHostIslandWindow"
                    | "ForegroundStaging"
                    | "Shell_InputSwitchTopLevelWindow"
            ) {
                return false;
            }
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return false;
        }
        let mon = MonitorFromPoint(
            POINT {
                x: cursor_x,
                y: cursor_y,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        if mon.is_invalid() {
            return false;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

pub struct PlatformMonitor {
    enabled: bool,
    state: Arc<HookState>,
    thread_id: Arc<AtomicU32>,
    thread: Option<JoinHandle<()>>,
    status_shared: Arc<Mutex<SystemStatus>>,
    status_cursor: Arc<AtomicU64>,
    status_stop: Arc<(Mutex<bool>, Condvar)>,
    status_thread: Option<JoinHandle<()>>,
    frame_timer: Option<isize>,
    synced_buttons: [bool; 3],
    cached_status: SystemStatus,
}

impl PlatformMonitor {
    pub fn start(enabled: bool, self_hwnd: isize) -> Self {
        let state = Arc::new(HookState::new(self_hwnd));
        let thread_id = Arc::new(AtomicU32::new(0));
        let mut thread = None;
        let status_shared = Arc::new(Mutex::new(SystemStatus::default()));
        let status_cursor = Arc::new(AtomicU64::new(0));
        let status_stop = Arc::new((Mutex::new(false), Condvar::new()));
        let mut status_thread = None;

        if enabled {
            if self_hwnd != 0 {
                unsafe {
                    let hwnd = HWND(self_hwnd as *mut _);
                    let style = GetWindowLongW(hwnd, GWL_STYLE);
                    let cleaned = style & !(WS_MINIMIZEBOX.0 as i32) & !(WS_MAXIMIZEBOX.0 as i32);
                    if cleaned != style {
                        let _ = SetWindowLongW(hwnd, GWL_STYLE, cleaned);
                    }
                }
            }
            if let Ok(mut guard) = ACTIVE_HOOK_STATE.lock() {
                *guard = Some(state.clone());
            }
            let ready = Arc::new((Mutex::new(false), Condvar::new()));
            let ready_bg = ready.clone();
            let tid_bg = thread_id.clone();

            thread = Some(thread::spawn(move || unsafe {
                tid_bg.store(GetCurrentThreadId(), Ordering::Release);
                let hmod = GetModuleHandleW(None).ok().map(Into::into);
                let mut mouse_hook: Option<HHOOK> =
                    SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0).ok();
                let win_hook: HWINEVENTHOOK = SetWinEventHook(
                    EVENT_SYSTEM_MOVESIZESTART,
                    EVENT_SYSTEM_MOVESIZEEND,
                    None,
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                );

                {
                    let (lock, cvar) = &*ready_bg;
                    if let Ok(mut done) = lock.lock() {
                        *done = true;
                        cvar.notify_all();
                    }
                }

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if msg.message == WM_REHOOK {
                        if let Some(h) = mouse_hook.take() {
                            let _ = UnhookWindowsHookEx(h);
                        }
                        mouse_hook =
                            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0).ok();
                    } else {
                        let _ = DispatchMessageW(&msg);
                    }
                }

                if let Some(h) = mouse_hook {
                    let _ = UnhookWindowsHookEx(h);
                }
                if !win_hook.is_invalid() {
                    let _ = UnhookWinEvent(win_hook);
                }
            }));

            let (lock, cvar) = &*ready;
            if let Ok(mut done) = lock.lock() {
                while !*done {
                    let res = cvar.wait_timeout(done, Duration::from_secs(2));
                    done = match res {
                        Ok((g, timeout)) => {
                            if timeout.timed_out() {
                                break;
                            }
                            g
                        }
                        Err(_) => break,
                    };
                }
            };

            // Dedicated background thread for slow COM / RPC / cursor queries.
            let st_shared = status_shared.clone();
            let st_cursor = status_cursor.clone();
            let st_stop = status_stop.clone();
            status_thread = Some(thread::spawn(move || {
                let (wait_cursor, busy_cursor) = unsafe {
                    let w = LoadCursorW(None, IDC_WAIT).map(|h| h.0 as isize).unwrap_or(0);
                    let b = LoadCursorW(None, IDC_APPSTARTING)
                        .map(|h| h.0 as isize)
                        .unwrap_or(0);
                    (w, b)
                };
                let mut volume_probe = VolumeProbe::new();
                let mut last_vol_poll: Option<Instant> = None;
                let mut cached = SystemStatus::default();
                loop {
                    let now = Instant::now();
                    if last_vol_poll
                        .is_none_or(|prev| now.duration_since(prev) >= VOLUME_POLL_INTERVAL)
                    {
                        last_vol_poll = Some(now);
                        cached.volume = volume_probe.read();
                    }
                    let packed = st_cursor.load(Ordering::Relaxed);
                    let cx = (packed >> 32) as u32 as i32;
                    let cy = packed as u32 as i32;
                    cached.loading_cursor = is_loading_cursor(wait_cursor, busy_cursor);
                    cached.fullscreen = is_fullscreen_active(self_hwnd, cx, cy);
                    cached.typing_ghost = is_typing_ghost();
                    if let Ok(mut guard) = st_shared.lock() {
                        *guard = cached;
                    }
                    let (lock, cvar) = &*st_stop;
                    if let Ok(stop) = lock.lock() {
                        if *stop {
                            break;
                        }
                        let res = cvar.wait_timeout(stop, STATUS_POLL_INTERVAL);
                        if let Ok((g, _)) = res {
                            if *g {
                                break;
                            }
                        }
                    } else {
                        break;
                    }
                }
            }));
        }

        let frame_timer = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ACCESS_FLAGS,
            )
            .ok()
            .and_then(|h| if h.is_invalid() { None } else { Some(h.0 as isize) })
        };

        Self {
            enabled,
            state,
            thread_id,
            thread,
            status_shared,
            status_cursor,
            status_stop,
            status_thread,
            frame_timer,
            synced_buttons: [false; 3],
            cached_status: SystemStatus::default(),
        }
    }

    pub fn is_supported(&self) -> bool {
        true
    }

    pub fn window_size(&self) -> Option<(i32, i32)> {
        let raw = self.state.self_hwnd.load(Ordering::Relaxed);
        if raw == 0 {
            return None;
        }
        unsafe {
            let mut r = RECT::default();
            if GetWindowRect(HWND(raw as *mut _), &mut r).is_ok() {
                let w = r.right - r.left;
                let h = r.bottom - r.top;
                if w > 0 && h > 0 {
                    return Some((w, h));
                }
            }
        }
        None
    }

    pub fn monitor_bounds(&self, x: i32, y: i32) -> Option<([i32; 4], [i32; 4])> {
        unsafe {
            let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            if mon.is_invalid() {
                return None;
            }
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(mon, &mut mi).as_bool() {
                return None;
            }
            let m = mi.rcMonitor;
            let w = mi.rcWork;
            Some(([m.left, m.top, m.right, m.bottom], [w.left, w.top, w.right, w.bottom]))
        }
    }

    pub fn move_window_fast(&self, x: i32, y: i32) -> bool {
        let raw = self.state.self_hwnd.load(Ordering::Relaxed);
        if raw == 0 {
            return false;
        }
        unsafe {
            SetWindowPos(
                HWND(raw as *mut _),
                None,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            )
            .is_ok()
        }
    }

    pub fn sleep_frame(&self, ms: u32) {
        if let Some(raw) = self.frame_timer {
            unsafe {
                let h = HANDLE(raw as *mut _);
                let due: i64 = -(ms as i64 * 10_000);
                if SetWaitableTimer(h, &due, 0, None, None, false).is_ok() {
                    let _ = WaitForSingleObject(h, ms.saturating_add(50));
                    return;
                }
            }
        }
        thread::sleep(Duration::from_millis(ms as u64));
    }

    pub fn ensure_overlay_visible(&self, force: bool) {
        if !self.enabled {
            return;
        }
        let raw = self.state.self_hwnd.load(Ordering::Relaxed);
        if raw == 0 {
            return;
        }
        unsafe {
            let hwnd = HWND(raw as *mut _);
            let style = GetWindowLongW(hwnd, GWL_STYLE);
            let cleaned = style & !(WS_MINIMIZEBOX.0 as i32) & !(WS_MAXIMIZEBOX.0 as i32);
            if cleaned != style {
                let _ = SetWindowLongW(hwnd, GWL_STYLE, cleaned);
            }
            let fg = GetForegroundWindow().0 as isize;
            let prev_fg = self.state.last_fg_hwnd.swap(fg, Ordering::Relaxed);
            let fg_changed = fg != prev_fg;
            let iconic = IsIconic(hwnd).as_bool();
            let visible = IsWindowVisible(hwnd).as_bool();
            let topmost = (GetWindowLongW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as i32) != 0;

            if !(force || iconic || !visible || !topmost || fg_changed) {
                return;
            }
            if iconic || !visible {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_ASYNCWINDOWPOS,
            );
        }
    }

    pub fn take_cursor(&self) -> Option<(i32, i32)> {
        if !self.enabled {
            return None;
        }
        unsafe {
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_ok() {
                let packed = ((pt.x as u32 as u64) << 32) | (pt.y as u32 as u64);
                let prev = self.state.last_polled_cursor.swap(packed, Ordering::Relaxed);
                let had_prev = self.state.has_polled_cursor.swap(true, Ordering::Relaxed);
                if had_prev && prev != packed {
                    let now_tick = GetTickCount();
                    LAST_MOUSE_TICK.store(now_tick, Ordering::Relaxed);
                    let last_hook = LAST_HOOK_TICK.load(Ordering::Relaxed);
                    let last_rehook = self.state.last_rehook_tick.load(Ordering::Relaxed);
                    if now_tick.wrapping_sub(last_hook) > 500
                        && now_tick.wrapping_sub(last_rehook) > 2000
                    {
                        self.state.last_rehook_tick.store(now_tick, Ordering::Relaxed);
                        let tid = self.thread_id.load(Ordering::Acquire);
                        if tid != 0 {
                            let _ = PostThreadMessageW(tid, WM_REHOOK, WPARAM(0), LPARAM(0));
                        }
                    }
                }
                return Some((pt.x, pt.y));
            }
        }
        None
    }

    pub fn drain_events(&mut self) -> Vec<InputEvent> {
        if !self.enabled {
            return Vec::new();
        }
        let mut out: Vec<InputEvent> = match self.state.events.lock() {
            Ok(mut q) => q.drain(..).collect(),
            Err(_) => Vec::new(),
        };
        for ev in &out {
            match *ev {
                InputEvent::ButtonDown(i) if (i as usize) < 3 => {
                    self.synced_buttons[i as usize] = true;
                }
                InputEvent::ButtonUp(i) if (i as usize) < 3 => {
                    self.synced_buttons[i as usize] = false;
                }
                _ => {}
            }
        }
        let vks = [VK_LBUTTON.0 as i32, VK_RBUTTON.0 as i32, VK_MBUTTON.0 as i32];
        for (i, vk) in vks.into_iter().enumerate() {
            let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
            if down != self.synced_buttons[i] {
                self.synced_buttons[i] = down;
                unsafe {
                    LAST_MOUSE_TICK.store(GetTickCount(), Ordering::Relaxed);
                }
                if down {
                    out.push(InputEvent::ButtonDown(i as u8));
                } else {
                    out.push(InputEvent::ButtonUp(i as u8));
                    if i == 0 {
                        out.push(InputEvent::WindowDrag(false));
                    }
                }
            }
        }
        out
    }

    pub fn poll_status(&mut self, cursor_x: i32, cursor_y: i32) -> SystemStatus {
        if !self.enabled {
            return SystemStatus::default();
        }
        let packed = ((cursor_x as u32 as u64) << 32) | (cursor_y as u32 as u64);
        self.status_cursor.store(packed, Ordering::Relaxed);
        if let Ok(guard) = self.status_shared.try_lock() {
            self.cached_status = *guard;
        }
        self.cached_status
    }
}

impl Drop for PlatformMonitor {
    fn drop(&mut self) {
        {
            let (lock, cvar) = &*self.status_stop;
            if let Ok(mut stop) = lock.lock() {
                *stop = true;
                cvar.notify_all();
            }
        }
        if let Some(handle) = self.status_thread.take() {
            let _ = handle.join();
        }
        let tid = self.thread_id.load(Ordering::Acquire);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
        if let Some(raw) = self.frame_timer.take() {
            unsafe {
                let _ = CloseHandle(HANDLE(raw as *mut _));
            }
        }
        if let Ok(mut guard) = ACTIVE_HOOK_STATE.lock() {
            if guard
                .as_ref()
                .is_some_and(|s| Arc::ptr_eq(s, &self.state))
            {
                *guard = None;
            }
        }
    }
}
