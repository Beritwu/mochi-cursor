use super::{InputEvent, PointerContext, SystemStatus};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_FILE_NOT_FOUND, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, GetCurrentThreadId, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW,
    GetAncestor, GetClassNameW, GetCursorInfo, GetCursorPos, GetForegroundWindow, GetMessageW,
    GetWindow, GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible, LoadCursorW,
    PostThreadMessageW, RegisterClassW, SetWindowLongW, SetWindowPos, SetWindowsHookExW,
    ShowWindow, UnhookWindowsHookEx, UnregisterClassW, WindowFromPoint, CURSORINFO,
    CURSOR_SHOWING, EVENT_SYSTEM_DRAGDROPEND, EVENT_SYSTEM_DRAGDROPSTART,
    EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART, GA_ROOT, GWL_EXSTYLE, GWL_STYLE,
    GW_OWNER, HHOOK, HWND_TOPMOST, IDC_APPSTARTING, IDC_IBEAM, IDC_WAIT, MSG, MSLLHOOKSTRUCT,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
    SW_SHOWNOACTIVATE, WH_MOUSE_LL, WINDOW_EX_STYLE, WINEVENT_OUTOFCONTEXT, WM_APP, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WNDCLASSW, WS_CAPTION, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_OVERLAPPED,
};

const MAX_QUEUED_EVENTS: usize = 256;
const VOLUME_POLL_INTERVAL: Duration = Duration::from_millis(120);
const STATUS_POLL_INTERVAL: Duration = Duration::from_millis(120);
const STATUS_IDLE_POLL_INTERVAL: Duration = Duration::from_millis(320);
const VOLUME_ENDPOINT_REFRESH_INTERVAL: Duration = Duration::from_secs(3);
const WM_REHOOK: u32 = WM_APP + 1;
const WM_POWERBROADCAST: u32 = 0x0218;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const PBT_APMRESUMESUSPEND: usize = 0x0007;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
const POWER_HELPER_CLASS: &str = "PopurrsPowerHelper";
const TIMER_ACCESS_FLAGS: u32 = 0x0010_0002; // SYNCHRONIZE | TIMER_MODIFY_STATE

static LAST_MOUSE_TICK: AtomicU32 = AtomicU32::new(0);
static LAST_HOOK_TICK: AtomicU32 = AtomicU32::new(0);

struct HookState {
    last_polled_cursor: AtomicU64,
    has_polled_cursor: AtomicBool,
    last_rehook_tick: AtomicU32,
    last_fg_hwnd: AtomicIsize,
    self_hwnd: AtomicIsize,
    toy_hwnd: AtomicIsize,
    audio_refresh_needed: AtomicBool,
    display_changed: AtomicBool,
    hook_tid: AtomicU32,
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
            toy_hwnd: AtomicIsize::new(0),
            audio_refresh_needed: AtomicBool::new(false),
            display_changed: AtomicBool::new(false),
            hook_tid: AtomicU32::new(0),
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
        } else if event == EVENT_SYSTEM_DRAGDROPSTART {
            state.try_push_event(InputEvent::OleDrag(true));
        } else if event == EVENT_SYSTEM_DRAGDROPEND {
            state.try_push_event(InputEvent::OleDrag(false));
        }
    });
}

// Read-only CoreAudio endpoint master volume probe. Never modifies user volume.
struct VolumeProbe {
    com_initialized: bool,
    enumerator: Option<IMMDeviceEnumerator>,
    device: Option<IMMDevice>,
    endpoint: Option<IAudioEndpointVolume>,
    last_refresh: Option<Instant>,
}

impl VolumeProbe {
    fn new() -> Self {
        Self {
            com_initialized: false,
            enumerator: None,
            device: None,
            endpoint: None,
            last_refresh: None,
        }
    }

    fn clear_interfaces(&mut self) {
        self.endpoint = None;
        self.device = None;
        self.enumerator = None;
        self.last_refresh = None;
    }

    fn read(&mut self) -> Option<f32> {
        unsafe {
            if !self.com_initialized {
                let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
                if hr.is_ok() {
                    self.com_initialized = true;
                }
            }
            let needs_refresh = self.endpoint.is_none()
                || self
                    .last_refresh
                    .is_none_or(|prev| prev.elapsed() >= VOLUME_ENDPOINT_REFRESH_INTERVAL);
            if needs_refresh {
                self.endpoint = None;
                self.device = None;
                let enumerator: IMMDeviceEnumerator =
                    match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                        Ok(v) => v,
                        Err(_) => {
                            self.clear_interfaces();
                            return None;
                        }
                    };
                let device = match enumerator
                    .GetDefaultAudioEndpoint(eRender, eConsole)
                    .or_else(|_| enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia))
                {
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
                self.last_refresh = Some(Instant::now());
            }
            let ep = self.endpoint.as_ref()?;
            let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            if muted {
                return Some(0.0);
            }
            match ep.GetMasterVolumeLevelScalar() {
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

unsafe extern "system" fn power_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_POWERBROADCAST
            if wparam.0 == PBT_APMRESUMEAUTOMATIC || wparam.0 == PBT_APMRESUMESUSPEND =>
        {
            with_active_state_nonblocking(|state| {
                state.audio_refresh_needed.store(true, Ordering::Relaxed);
                state.display_changed.store(true, Ordering::Relaxed);
                let tid = state.hook_tid.load(Ordering::Acquire);
                if tid != 0 {
                    let _ = PostThreadMessageW(tid, WM_REHOOK, WPARAM(0), LPARAM(0));
                }
            });
        }
        WM_DISPLAYCHANGE => {
            with_active_state_nonblocking(|state| {
                state.display_changed.store(true, Ordering::Relaxed);
            });
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(test)]
pub fn scale_px_for_dpi(logical_px: i32, dpi_scale: f64) -> i32 {
    let s = if dpi_scale.is_finite() {
        dpi_scale.clamp(0.75, 4.0)
    } else {
        1.0
    };
    ((logical_px as f64) * s).round().max(1.0) as i32
}

pub fn is_rect_covering_monitor_fullscreen(
    win: [i32; 4],
    mon: [i32; 4],
    work: [i32; 4],
    has_caption: bool,
) -> bool {
    let covers_mon =
        win[0] <= mon[0] && win[1] <= mon[1] && win[2] >= mon[2] && win[3] >= mon[3];
    if !covers_mon {
        return false;
    }
    let work_smaller_than_mon =
        work[0] > mon[0] || work[1] > mon[1] || work[2] < mon[2] || work[3] < mon[3];
    if work_smaller_than_mon {
        true
    } else {
        !has_caption
    }
}

fn is_fullscreen_active(self_hwnd: isize, toy_hwnd: isize, cursor_x: i32, cursor_y: i32) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        let cursor_mon = MonitorFromPoint(
            POINT {
                x: cursor_x,
                y: cursor_y,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        if cursor_mon.is_invalid() {
            return false;
        }
        let same_mon = if fg.0.is_null() {
            true
        } else {
            let fg_mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            !fg_mon.is_invalid() && fg_mon == cursor_mon
        };

        if let Ok(QUNS_RUNNING_D3D_FULL_SCREEN) | Ok(QUNS_PRESENTATION_MODE) =
            SHQueryUserNotificationState()
        {
            if same_mon {
                return true;
            }
        }

        if fg.0.is_null()
            || !same_mon
            || fg.0 as isize == self_hwnd
            || (toy_hwnd != 0 && fg.0 as isize == toy_hwnd)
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
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(cursor_mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        let w = mi.rcWork;
        let has_caption = (GetWindowLongW(fg, GWL_STYLE) as u32 & WS_CAPTION.0) == WS_CAPTION.0;
        is_rect_covering_monitor_fullscreen(
            [r.left, r.top, r.right, r.bottom],
            [m.left, m.top, m.right, m.bottom],
            [w.left, w.top, w.right, w.bottom],
            has_caption,
        )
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
    ibeam_cursor: isize,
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
            let hook_state_bg = state.clone();

            thread = Some(thread::spawn(move || unsafe {
                let tid = GetCurrentThreadId();
                tid_bg.store(tid, Ordering::Release);
                hook_state_bg.hook_tid.store(tid, Ordering::Release);
                let hmod = GetModuleHandleW(None).ok().map(Into::into);
                let cls_wide = to_wide_nul(POWER_HELPER_CLASS);
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(power_wnd_proc),
                    hInstance: hmod.unwrap_or_default(),
                    lpszClassName: PCWSTR(cls_wide.as_ptr()),
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
                // Top-level invisible helper window (NOT HWND_MESSAGE) receives WM_POWERBROADCAST & WM_DISPLAYCHANGE.
                let helper_hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    PCWSTR(cls_wide.as_ptr()),
                    PCWSTR(cls_wide.as_ptr()),
                    WS_OVERLAPPED,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    hmod,
                    None,
                )
                .ok();

                let mut mouse_hook: Option<HHOOK> =
                    SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0).ok();
                let mut win_hook: HWINEVENTHOOK = SetWinEventHook(
                    EVENT_SYSTEM_MOVESIZESTART,
                    EVENT_SYSTEM_DRAGDROPEND,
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
                        if !win_hook.is_invalid() {
                            let _ = UnhookWinEvent(win_hook);
                        }
                        mouse_hook =
                            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0).ok();
                        win_hook = SetWinEventHook(
                            EVENT_SYSTEM_MOVESIZESTART,
                            EVENT_SYSTEM_DRAGDROPEND,
                            None,
                            Some(win_event_proc),
                            0,
                            0,
                            WINEVENT_OUTOFCONTEXT,
                        );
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
                if let Some(hw) = helper_hwnd {
                    let _ = DestroyWindow(hw);
                }
                let _ = UnregisterClassW(PCWSTR(cls_wide.as_ptr()), hmod);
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
            let st_state = state.clone();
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
                let mut last_wall = SystemTime::now();
                let mut last_mono = Instant::now();
                let mut cached = SystemStatus::default();
                loop {
                    let now = Instant::now();
                    let wall_now = SystemTime::now();
                    let mono_dt = now.duration_since(last_mono);
                    let wall_dt = wall_now.duration_since(last_wall).unwrap_or(Duration::ZERO);
                    last_mono = now;
                    last_wall = wall_now;
                    if wall_dt > mono_dt.saturating_add(Duration::from_secs(8)) {
                        st_state.audio_refresh_needed.store(true, Ordering::Relaxed);
                        st_state.display_changed.store(true, Ordering::Relaxed);
                        let tid = st_state.hook_tid.load(Ordering::Acquire);
                        if tid != 0 {
                            unsafe {
                                let _ = PostThreadMessageW(tid, WM_REHOOK, WPARAM(0), LPARAM(0));
                            }
                        }
                    }
                    if st_state.audio_refresh_needed.swap(false, Ordering::Relaxed) {
                        volume_probe.clear_interfaces();
                        last_vol_poll = None;
                    }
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
                    cached.fullscreen = is_fullscreen_active(
                        self_hwnd,
                        st_state.toy_hwnd.load(Ordering::Relaxed),
                        cx,
                        cy,
                    );
                    cached.typing_ghost = is_typing_ghost();
                    if let Ok(mut guard) = st_shared.lock() {
                        *guard = cached;
                    }
                    let wait_dur = {
                        let now_tick = unsafe { GetTickCount() };
                        let mouse_tick = LAST_MOUSE_TICK.load(Ordering::Relaxed);
                        if now_tick.wrapping_sub(mouse_tick) > 5000 && !cached.loading_cursor {
                            STATUS_IDLE_POLL_INTERVAL
                        } else {
                            STATUS_POLL_INTERVAL
                        }
                    };
                    let (lock, cvar) = &*st_stop;
                    if let Ok(stop) = lock.lock() {
                        if *stop {
                            break;
                        }
                        let res = cvar.wait_timeout(stop, wait_dur);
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

        let ibeam_cursor = unsafe {
            LoadCursorW(None, IDC_IBEAM)
                .map(|h| h.0 as isize)
                .unwrap_or(0)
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
            ibeam_cursor,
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

    pub fn monitor_dpi_scale(&self, x: i32, y: i32) -> f64 {
        unsafe {
            let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            if mon.is_invalid() {
                return 1.0;
            }
            let mut dpi_x: u32 = 96;
            let mut dpi_y: u32 = 96;
            if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
                && dpi_x >= 48
            {
                (dpi_x as f64 / 96.0).clamp(0.75, 4.0)
            } else {
                1.0
            }
        }
    }

    pub fn resize_hwnd_physical(&self, raw: isize, w: i32, h: i32) -> bool {
        if raw == 0 || w <= 0 || h <= 0 {
            return false;
        }
        unsafe {
            SetWindowPos(
                HWND(raw as *mut _),
                None,
                0,
                0,
                w,
                h,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            )
            .is_ok()
        }
    }

    pub fn take_display_changed(&self) -> bool {
        self.state.display_changed.swap(false, Ordering::Relaxed)
    }

    pub fn set_toy_hwnd(&self, hwnd: isize) {
        self.state.toy_hwnd.store(hwnd, Ordering::Relaxed);
        if self.enabled && hwnd != 0 {
            unsafe {
                let h = HWND(hwnd as *mut _);
                let style = GetWindowLongW(h, GWL_STYLE);
                let cleaned = style & !(WS_MINIMIZEBOX.0 as i32) & !(WS_MAXIMIZEBOX.0 as i32);
                if cleaned != style {
                    let _ = SetWindowLongW(h, GWL_STYLE, cleaned);
                }
                let ex = GetWindowLongW(h, GWL_EXSTYLE);
                let wanted = ex | (WS_EX_NOACTIVATE.0 as i32) | (WS_EX_TOOLWINDOW.0 as i32);
                if wanted != ex {
                    let _ = SetWindowLongW(h, GWL_EXSTYLE, wanted);
                }
            }
        }
    }

    pub fn move_hwnd_fast(&self, raw: isize, x: i32, y: i32) -> bool {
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

    pub fn ensure_hwnd_topmost(&self, raw: isize) {
        if !self.enabled || raw == 0 {
            return;
        }
        unsafe {
            let hwnd = HWND(raw as *mut _);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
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

    pub fn move_window_fast(&self, x: i32, y: i32) -> bool {
        self.move_hwnd_fast(self.state.self_hwnd.load(Ordering::Relaxed), x, y)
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
                        out.push(InputEvent::OleDrag(false));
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

    pub fn inspect_pointer_context(&self, x: i32, y: i32) -> PointerContext {
        if !self.enabled {
            return PointerContext::default();
        }
        unsafe {
            let mut ibeam_cursor = false;
            if self.ibeam_cursor != 0 {
                let mut ci = CURSORINFO {
                    cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                    ..Default::default()
                };
                if GetCursorInfo(&mut ci).is_ok()
                    && (ci.flags.0 & CURSOR_SHOWING.0) != 0
                    && ci.hCursor.0 as isize == self.ibeam_cursor
                {
                    ibeam_cursor = true;
                }
            }

            let drag_cls = to_wide_nul("SysDragImage");
            let shell_drag_active = FindWindowW(PCWSTR(drag_cls.as_ptr()), None)
                .map(|h| !h.0.is_null() && IsWindowVisible(h).as_bool())
                .unwrap_or(false);

            let mut file_surface = false;
            let self_hwnd = self.state.self_hwnd.load(Ordering::Relaxed);
            let hwnd = WindowFromPoint(POINT { x, y });
            if !hwnd.0.is_null() && hwnd.0 as isize != self_hwnd {
                let mut child_buf = [0u16; 128];
                let child_len = GetClassNameW(hwnd, &mut child_buf);
                let child_class = String::from_utf16_lossy(&child_buf[..child_len.max(0) as usize]);

                let root = GetAncestor(hwnd, GA_ROOT);
                let root_hwnd = if root.0.is_null() { hwnd } else { root };
                let mut root_buf = [0u16; 128];
                let root_len = GetClassNameW(root_hwnd, &mut root_buf);
                let root_class = String::from_utf16_lossy(&root_buf[..root_len.max(0) as usize]);

                file_surface = classify_file_surface(&root_class, &child_class, ibeam_cursor);
            }

            PointerContext {
                ibeam_cursor,
                file_surface,
                shell_drag_active,
            }
        }
    }

    pub fn window_rect_by_hwnd(&self, raw_hwnd: isize) -> Option<[i32; 4]> {
        if !self.enabled || raw_hwnd == 0 {
            return None;
        }
        visible_window_rect(HWND(raw_hwnd as *mut _))
    }

    pub fn is_hwnd_at_point(&self, target_hwnd: isize, x: i32, y: i32) -> bool {
        if !self.enabled || target_hwnd == 0 {
            return false;
        }
        unsafe {
            let hit = WindowFromPoint(POINT { x, y });
            if hit.0.is_null() {
                return false;
            }
            if hit.0 as isize == target_hwnd {
                return true;
            }
            let root = GetAncestor(hit, GA_ROOT);
            !root.0.is_null() && root.0 as isize == target_hwnd
        }
    }

    pub fn foreground_perch_target(&self) -> Option<(isize, [i32; 4], bool)> {
        if !self.enabled {
            return None;
        }
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null() {
                return None;
            }
            let mut root = GetAncestor(fg, GA_ROOT);
            if root.0.is_null() {
                root = fg;
            }
            // Walk up owned popups/dialogs to their owning top-level app window.
            for _ in 0..4 {
                let owner = GetWindow(root, GW_OWNER).unwrap_or_default();
                if owner.0.is_null() {
                    break;
                }
                let next = GetAncestor(owner, GA_ROOT);
                root = if next.0.is_null() { owner } else { next };
            }
            let self_hwnd = self.state.self_hwnd.load(Ordering::Relaxed);
            let toy_hwnd = self.state.toy_hwnd.load(Ordering::Relaxed);
            if root.0.is_null()
                || root.0 as isize == self_hwnd
                || (toy_hwnd != 0 && root.0 as isize == toy_hwnd)
            {
                return None;
            }
            let ex = GetWindowLongW(root, GWL_EXSTYLE) as u32;
            if (ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0)) != 0 {
                return None;
            }
            let mut buf = [0u16; 128];
            let len = GetClassNameW(root, &mut buf);
            if len > 0 {
                let cls = String::from_utf16_lossy(&buf[..len as usize]);
                if is_ignored_perch_class(&cls) {
                    return None;
                }
            }
            let r = visible_window_rect(root)?;
            if (r[2] - r[0]) < 320 || (r[3] - r[1]) < 200 {
                return None;
            }
            let zoomed = windows::Win32::UI::WindowsAndMessaging::IsZoomed(root).as_bool();
            Some((root.0 as isize, r, zoomed))
        }
    }
}

fn is_ignored_perch_class(cls: &str) -> bool {
    matches!(
        cls,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "ForegroundStaging"
            | "Shell_InputSwitchTopLevelWindow"
            | "XamlExplorerHostIslandWindow"
            | "Windows.UI.Core.CoreWindow"
            | "TaskListThumbnailWnd"
            | "MultitaskingViewFrame"
            | "#32768"
            | "tooltips_class32"
            | "IME"
            | "MSCTFIME UI"
    )
}

fn visible_window_rect(hwnd: HWND) -> Option<[i32; 4]> {
    unsafe {
        if hwnd.0.is_null() || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let mut cloaked: u32 = 0;
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0
        {
            return None;
        }
        let mut r = RECT::default();
        let dwm_ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
        .is_ok();
        if !dwm_ok && GetWindowRect(hwnd, &mut r).is_err() {
            return None;
        }
        if r.right > r.left && r.bottom > r.top {
            Some([r.left, r.top, r.right, r.bottom])
        } else {
            None
        }
    }
}

fn classify_file_surface(root_class: &str, child_class: &str, ibeam_cursor: bool) -> bool {
    if ibeam_cursor {
        return false;
    }
    if matches!(
        child_class,
        "Edit" | "RichEditD2DPT" | "RICHEDIT50W" | "RICHEDIT60W"
    ) {
        return false;
    }
    matches!(
        root_class,
        "Progman" | "WorkerW" | "CabinetWClass" | "ExploreWClass"
    ) || matches!(
        child_class,
        "SHELLDLL_DefView" | "SysListView32" | "UIItemsView"
    )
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

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "Popurrs";

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn get_autostart() -> bool {
    let subkey = to_wide_nul(RUN_SUBKEY);
    let value = to_wide_nul(RUN_VALUE_NAME);
    let mut size: u32 = 0;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok()
            && size > 2
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let subkey = to_wide_nul(RUN_SUBKEY);
    let value = to_wide_nul(RUN_VALUE_NAME);
    let mut hkey = HKEY::default();
    unsafe {
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        );
        if status.is_err() {
            return Err(format!("open Run key failed: {:?}", status));
        }
        let result = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("resolve current exe failed: {e}"))?;
            let cmd = format!("\"{}\"", exe.display());
            let data = to_wide_nul(&cmd);
            let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
            let st = RegSetValueExW(hkey, PCWSTR(value.as_ptr()), None, REG_SZ, Some(bytes));
            if st.is_err() {
                Err(format!("write Run value failed: {:?}", st))
            } else {
                Ok(())
            }
        } else {
            let st = RegDeleteValueW(hkey, PCWSTR(value.as_ptr()));
            if st.is_err() && st != ERROR_FILE_NOT_FOUND {
                Err(format!("delete Run value failed: {:?}", st))
            } else {
                Ok(())
            }
        };
        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{
        classify_file_surface, is_ignored_perch_class, is_rect_covering_monitor_fullscreen,
        scale_px_for_dpi,
    };

    #[test]
    fn ignored_perch_class_filters_shell_and_transient_windows() {
        assert!(is_ignored_perch_class("Progman"));
        assert!(is_ignored_perch_class("WorkerW"));
        assert!(is_ignored_perch_class("Shell_TrayWnd"));
        assert!(is_ignored_perch_class("#32768"));
        assert!(is_ignored_perch_class("tooltips_class32"));
        assert!(is_ignored_perch_class("Windows.UI.Core.CoreWindow"));
        assert!(!is_ignored_perch_class("Chrome_WidgetWin_1"));
        assert!(!is_ignored_perch_class("Tauri Window"));
        assert!(!is_ignored_perch_class("CabinetWClass"));
    }

    #[test]
    fn classify_file_surface_distinguishes_files_and_text_inputs() {
        assert!(classify_file_surface("CabinetWClass", "DirectUIHWND", false));
        assert!(classify_file_surface("WorkerW", "SysListView32", false));
        assert!(classify_file_surface("Progman", "SHELLDLL_DefView", false));
        assert!(!classify_file_surface("CabinetWClass", "Edit", false));
        assert!(!classify_file_surface("CabinetWClass", "RichEditD2DPT", false));
        assert!(!classify_file_surface("CabinetWClass", "DirectUIHWND", true));
        assert!(!classify_file_surface("Chrome_WidgetWin_1", "Chrome_RenderWidgetHostHWND", false));
        assert!(!classify_file_surface("Chrome_WidgetWin_1", "Chrome_RenderWidgetHostHWND", true));
    }

    #[test]
    fn fullscreen_rect_distinguishes_maximized_and_borderless() {
        let mon = [0, 0, 1920, 1080];
        let work = [0, 0, 1920, 1032];
        assert!(is_rect_covering_monitor_fullscreen(mon, mon, work, true));
        assert!(!is_rect_covering_monitor_fullscreen(work, mon, work, true));
        assert!(is_rect_covering_monitor_fullscreen(mon, mon, mon, false));
        assert!(!is_rect_covering_monitor_fullscreen(mon, mon, mon, true));
    }

    #[test]
    fn scale_px_for_dpi_clamps_and_rounds() {
        assert_eq!(scale_px_for_dpi(128, 1.0), 128);
        assert_eq!(scale_px_for_dpi(128, 1.25), 160);
        assert_eq!(scale_px_for_dpi(128, 1.5), 192);
        assert_eq!(scale_px_for_dpi(128, 2.0), 256);
        assert_eq!(scale_px_for_dpi(84, f64::NAN), 84);
    }
}
