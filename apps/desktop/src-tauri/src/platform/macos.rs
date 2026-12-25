use super::{InputEvent, PointerContext, SystemStatus};
use std::collections::VecDeque;
use std::ffi::{c_char, c_double, c_int, c_void, CString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_QUEUED_EVENTS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGPoint {
    x: c_double,
    y: c_double,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGSize {
    width: c_double,
    height: c_double,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

type CFTypeRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFStringRef = *const c_void;
type CFNumberRef = *const c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type CGDisplayModeRef = *const c_void;
type CGDirectDisplayID = u32;
type CGEventMask = u64;
type CGEventType = u32;

type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: CGEventType,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

const K_CG_SESSION_EVENT_TAP: u32 = 1;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;

const K_CG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
const K_CG_EVENT_LEFT_MOUSE_UP: u32 = 2;
const K_CG_EVENT_RIGHT_MOUSE_DOWN: u32 = 3;
const K_CG_EVENT_RIGHT_MOUSE_UP: u32 = 4;
const K_CG_EVENT_MOUSE_MOVED: u32 = 5;
const K_CG_EVENT_LEFT_MOUSE_DRAGGED: u32 = 6;
const K_CG_EVENT_RIGHT_MOUSE_DRAGGED: u32 = 7;
const K_CG_EVENT_SCROLL_WHEEL: u32 = 22;
const K_CG_EVENT_OTHER_MOUSE_DOWN: u32 = 25;
const K_CG_EVENT_OTHER_MOUSE_UP: u32 = 26;
const K_CG_EVENT_OTHER_MOUSE_DRAGGED: u32 = 27;
const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const K_CG_SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS1: u32 = 96;

const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1;
const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 16;

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_CF_NUMBER_SINT32_TYPE: isize = 3;
const K_CF_NUMBER_FLOAT64_TYPE: isize = 6;

const K_AUDIO_OBJECT_SYSTEM_OBJECT: u32 = 1;
const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT: u32 = u32::from_be_bytes(*b"outp");
const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;
const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE: u32 = u32::from_be_bytes(*b"dOut");
const K_AUDIO_DEVICE_PROPERTY_MUTE: u32 = u32::from_be_bytes(*b"mute");
const K_AUDIO_VIRTUAL_MAIN_VOLUME: u32 = u32::from_be_bytes(*b"vmvc");

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: CGEventMask,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventCreate(source: *const c_void) -> CGEventRef;
    fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut CGDirectDisplayID,
        display_count: *mut u32,
    ) -> c_int;
    fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    fn CGDisplayCopyDisplayMode(display: CGDirectDisplayID) -> CGDisplayModeRef;
    fn CGDisplayModeGetPixelWidth(mode: CGDisplayModeRef) -> usize;
    fn CGDisplayModeGetWidth(mode: CGDisplayModeRef) -> usize;
    fn CGDisplayModeRelease(mode: CGDisplayModeRef);
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> CFArrayRef;
    fn CGRectMakeWithDictionaryRepresentation(dict: CFDictionaryRef, rect: *mut CGRect) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: CFRunLoopRef);
    fn CFRelease(cf: CFTypeRef);
    fn CFArrayGetCount(array: CFArrayRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: isize) -> *const c_void;
    fn CFDictionaryGetValue(dict: CFDictionaryRef, key: *const c_void) -> *const c_void;
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFNumberGetValue(number: CFNumberRef, the_type: isize, value_ptr: *mut c_void) -> bool;
}

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(
        object_id: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_data_size: u32,
        qualifier_data: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> c_int;
}

struct SharedState {
    events: Mutex<VecDeque<InputEvent>>,
    cursor: AtomicU64,
    tap_active: AtomicBool,
    tap_ptr: AtomicI64,
    runloop_ptr: AtomicI64,
}

impl SharedState {
    fn new() -> Self {
        Self {
            events: Mutex::new(VecDeque::with_capacity(32)),
            cursor: AtomicU64::new(0),
            tap_active: AtomicBool::new(false),
            tap_ptr: AtomicI64::new(0),
            runloop_ptr: AtomicI64::new(0),
        }
    }

    fn push_event(&self, ev: InputEvent) {
        if let Ok(mut q) = self.events.try_lock() {
            if q.len() >= MAX_QUEUED_EVENTS {
                q.pop_front();
            }
            q.push_back(ev);
        }
    }

    fn store_cursor(&self, x: i32, y: i32) {
        let packed = ((x as u32 as u64) << 32) | (y as u32 as u64);
        self.cursor.store(packed, Ordering::Relaxed);
    }

    fn load_cursor(&self) -> (i32, i32) {
        let packed = self.cursor.load(Ordering::Relaxed);
        ((packed >> 32) as u32 as i32, packed as u32 as i32)
    }
}

extern "C" fn event_tap_cb(
    _proxy: CGEventTapProxy,
    event_type: CGEventType,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    if user_info.is_null() {
        return event;
    }
    let state = unsafe { &*(user_info as *const SharedState) };
    if event_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT {
        let tap = state.tap_ptr.load(Ordering::Relaxed) as CFMachPortRef;
        if !tap.is_null() {
            unsafe { CGEventTapEnable(tap, true) };
        }
        return event;
    }
    if !event.is_null() {
        let loc = unsafe { CGEventGetLocation(event) };
        state.store_cursor(loc.x.round() as i32, loc.y.round() as i32);
    }
    match event_type {
        K_CG_EVENT_LEFT_MOUSE_DOWN => state.push_event(InputEvent::ButtonDown(0)),
        K_CG_EVENT_LEFT_MOUSE_UP => state.push_event(InputEvent::ButtonUp(0)),
        K_CG_EVENT_RIGHT_MOUSE_DOWN => state.push_event(InputEvent::ButtonDown(1)),
        K_CG_EVENT_RIGHT_MOUSE_UP => state.push_event(InputEvent::ButtonUp(1)),
        K_CG_EVENT_OTHER_MOUSE_DOWN => state.push_event(InputEvent::ButtonDown(2)),
        K_CG_EVENT_OTHER_MOUSE_UP => state.push_event(InputEvent::ButtonUp(2)),
        K_CG_EVENT_SCROLL_WHEEL if !event.is_null() => {
            let delta = unsafe {
                CGEventGetIntegerValueField(event, K_CG_SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS1)
            };
            if delta != 0 {
                state.push_event(InputEvent::Wheel((delta * 12).clamp(-480, 480) as i32));
            }
        }
        _ => {}
    }
    event
}

fn read_macos_volume() -> Option<f32> {
    unsafe {
        let dev_addr = AudioObjectPropertyAddress {
            selector: K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE,
            scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
            element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        };
        let mut device_id: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = AudioObjectGetPropertyData(
            K_AUDIO_OBJECT_SYSTEM_OBJECT,
            &dev_addr,
            0,
            std::ptr::null(),
            &mut size,
            &mut device_id as *mut u32 as *mut c_void,
        );
        if status != 0 || device_id == 0 {
            return None;
        }
        let mute_addr = AudioObjectPropertyAddress {
            selector: K_AUDIO_DEVICE_PROPERTY_MUTE,
            scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
            element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        };
        let mut muted: u32 = 0;
        let mut msize = std::mem::size_of::<u32>() as u32;
        if AudioObjectGetPropertyData(
            device_id,
            &mute_addr,
            0,
            std::ptr::null(),
            &mut msize,
            &mut muted as *mut u32 as *mut c_void,
        ) == 0
            && muted != 0
        {
            return Some(0.0);
        }
        let vol_addr = AudioObjectPropertyAddress {
            selector: K_AUDIO_VIRTUAL_MAIN_VOLUME,
            scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
            element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        };
        let mut vol: f32 = 0.0;
        let mut vsize = std::mem::size_of::<f32>() as u32;
        let vstatus = AudioObjectGetPropertyData(
            device_id,
            &vol_addr,
            0,
            std::ptr::null(),
            &mut vsize,
            &mut vol as *mut f32 as *mut c_void,
        );
        if vstatus == 0 && vol.is_finite() {
            Some(vol.clamp(0.0, 1.0))
        } else {
            None
        }
    }
}

fn display_for_point(x: i32, y: i32) -> Option<(CGDirectDisplayID, CGRect)> {
    unsafe {
        let mut ids = [0u32; 16];
        let mut count: u32 = 0;
        if CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) != 0 || count == 0 {
            return None;
        }
        let fx = x as f64;
        let fy = y as f64;
        for &id in &ids[..count as usize] {
            let b = CGDisplayBounds(id);
            if fx >= b.origin.x
                && fx <= b.origin.x + b.size.width
                && fy >= b.origin.y
                && fy <= b.origin.y + b.size.height
            {
                return Some((id, b));
            }
        }
        let id = ids[0];
        Some((id, CGDisplayBounds(id)))
    }
}

fn is_rect_fullscreen(win: [f64; 4], mon: [f64; 4]) -> bool {
    win[0] <= mon[0] + 1.0
        && win[1] <= mon[1] + 1.0
        && win[2] >= mon[2] - 1.0
        && win[3] >= mon[3] - 1.0
}

fn detect_fullscreen(cursor_x: i32, cursor_y: i32) -> bool {
    let Some((_id, mb)) = display_for_point(cursor_x, cursor_y) else {
        return false;
    };
    let mon = [
        mb.origin.x,
        mb.origin.y,
        mb.origin.x + mb.size.width,
        mb.origin.y + mb.size.height,
    ];
    unsafe {
        let list = CGWindowListCopyWindowInfo(
            K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS,
            0,
        );
        if list.is_null() {
            return false;
        }
        let k_layer_c = CString::new("kCGWindowLayer").unwrap();
        let k_bounds_c = CString::new("kCGWindowBounds").unwrap();
        let k_layer = CFStringCreateWithCString(std::ptr::null(), k_layer_c.as_ptr(), K_CF_STRING_ENCODING_UTF8);
        let k_bounds = CFStringCreateWithCString(std::ptr::null(), k_bounds_c.as_ptr(), K_CF_STRING_ENCODING_UTF8);
        let mut full = false;
        let count = CFArrayGetCount(list);
        let own_pid = std::process::id() as i32;
        let k_pid_c = CString::new("kCGWindowOwnerPID").unwrap();
        let k_pid = CFStringCreateWithCString(std::ptr::null(), k_pid_c.as_ptr(), K_CF_STRING_ENCODING_UTF8);
        for i in 0..count {
            let dict = CFArrayGetValueAtIndex(list, i);
            if dict.is_null() {
                continue;
            }
            let pid_num = CFDictionaryGetValue(dict, k_pid);
            let mut pid_val: i32 = 0;
            if !pid_num.is_null()
                && CFNumberGetValue(pid_num, K_CF_NUMBER_SINT32_TYPE, &mut pid_val as *mut i32 as *mut c_void)
                && pid_val == own_pid
            {
                continue;
            }
            let layer_num = CFDictionaryGetValue(dict, k_layer);
            let mut layer: i32 = -1;
            if layer_num.is_null()
                || !CFNumberGetValue(layer_num, K_CF_NUMBER_SINT32_TYPE, &mut layer as *mut i32 as *mut c_void)
                || layer != 0
            {
                continue;
            }
            let b_dict = CFDictionaryGetValue(dict, k_bounds);
            if b_dict.is_null() {
                continue;
            }
            let mut r = CGRect::default();
            if CGRectMakeWithDictionaryRepresentation(b_dict, &mut r) {
                let wr = [r.origin.x, r.origin.y, r.origin.x + r.size.width, r.origin.y + r.size.height];
                if is_rect_fullscreen(wr, mon) {
                    full = true;
                }
                break;
            }
        }
        let _ = K_CF_NUMBER_FLOAT64_TYPE;
        if !k_pid.is_null() { CFRelease(k_pid); }
        if !k_bounds.is_null() { CFRelease(k_bounds); }
        if !k_layer.is_null() { CFRelease(k_layer); }
        CFRelease(list);
        full
    }
}

pub struct PlatformMonitor {
    enabled: bool,
    state: Arc<SharedState>,
    tap_thread: Option<JoinHandle<()>>,
    status_shared: Arc<Mutex<SystemStatus>>,
    status_cursor: Arc<AtomicU64>,
    status_stop: Arc<(Mutex<bool>, Condvar)>,
    status_thread: Option<JoinHandle<()>>,
    cached_status: SystemStatus,
}

impl PlatformMonitor {
    pub fn start(enabled: bool, _self_hwnd: isize) -> Self {
        let state = Arc::new(SharedState::new());
        let mut tap_thread = None;
        let status_shared = Arc::new(Mutex::new(SystemStatus::default()));
        let status_cursor = Arc::new(AtomicU64::new(0));
        let status_stop = Arc::new((Mutex::new(false), Condvar::new()));
        let mut status_thread = None;

        if enabled {
            let st_tap = state.clone();
            tap_thread = Some(thread::spawn(move || {
                let mask: CGEventMask = (1u64 << K_CG_EVENT_LEFT_MOUSE_DOWN)
                    | (1u64 << K_CG_EVENT_LEFT_MOUSE_UP)
                    | (1u64 << K_CG_EVENT_RIGHT_MOUSE_DOWN)
                    | (1u64 << K_CG_EVENT_RIGHT_MOUSE_UP)
                    | (1u64 << K_CG_EVENT_MOUSE_MOVED)
                    | (1u64 << K_CG_EVENT_LEFT_MOUSE_DRAGGED)
                    | (1u64 << K_CG_EVENT_RIGHT_MOUSE_DRAGGED)
                    | (1u64 << K_CG_EVENT_SCROLL_WHEEL)
                    | (1u64 << K_CG_EVENT_OTHER_MOUSE_DOWN)
                    | (1u64 << K_CG_EVENT_OTHER_MOUSE_UP)
                    | (1u64 << K_CG_EVENT_OTHER_MOUSE_DRAGGED);
                let user_ptr = Arc::as_ptr(&st_tap) as *mut c_void;
                let tap = unsafe {
                    CGEventTapCreate(
                        K_CG_SESSION_EVENT_TAP,
                        K_CG_HEAD_INSERT_EVENT_TAP,
                        K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
                        mask,
                        event_tap_cb,
                        user_ptr,
                    )
                };
                if tap.is_null() {
                    // Accessibility permission missing: degrade cleanly to read-only cursor polling.
                    st_tap.tap_active.store(false, Ordering::Relaxed);
                    return;
                }
                unsafe {
                    let src = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
                    let rl = CFRunLoopGetCurrent();
                    st_tap.tap_ptr.store(tap as i64, Ordering::Relaxed);
                    st_tap.runloop_ptr.store(rl as i64, Ordering::Release);
                    st_tap.tap_active.store(true, Ordering::Relaxed);
                    if !src.is_null() {
                        CFRunLoopAddSource(rl, src, kCFRunLoopCommonModes);
                        CGEventTapEnable(tap, true);
                        CFRunLoopRun();
                        CFRelease(src);
                    }
                    st_tap.tap_ptr.store(0, Ordering::Relaxed);
                    st_tap.runloop_ptr.store(0, Ordering::Release);
                    CFRelease(tap);
                }
            }));

            let st_shared = status_shared.clone();
            let st_cursor = status_cursor.clone();
            let st_stop = status_stop.clone();
            status_thread = Some(thread::spawn(move || {
                let mut cached = SystemStatus::default();
                loop {
                    let packed = st_cursor.load(Ordering::Relaxed);
                    let cx = (packed >> 32) as u32 as i32;
                    let cy = packed as u32 as i32;
                    cached.volume = read_macos_volume();
                    cached.fullscreen = detect_fullscreen(cx, cy);
                    if let Ok(mut guard) = st_shared.lock() {
                        *guard = cached;
                    }
                    let (lock, cvar) = &*st_stop;
                    if let Ok(stop) = lock.lock() {
                        if *stop {
                            break;
                        }
                        if let Ok((g, _)) = cvar.wait_timeout(stop, Duration::from_millis(260)) {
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

        Self {
            enabled,
            state,
            tap_thread,
            status_shared,
            status_cursor,
            status_stop,
            status_thread,
            cached_status: SystemStatus::default(),
        }
    }

    pub fn is_supported(&self) -> bool {
        true
    }

    pub fn window_size(&self) -> Option<(i32, i32)> {
        None
    }

    pub fn monitor_bounds(&self, x: i32, y: i32) -> Option<([i32; 4], [i32; 4])> {
        let (_id, b) = display_for_point(x, y)?;
        let mon = [
            b.origin.x.round() as i32,
            b.origin.y.round() as i32,
            (b.origin.x + b.size.width).round() as i32,
            (b.origin.y + b.size.height).round() as i32,
        ];
        Some((mon, [mon[0], mon[1] + 25, mon[2], mon[3]]))
    }

    pub fn monitor_dpi_scale(&self, x: i32, y: i32) -> f64 {
        let Some((id, _)) = display_for_point(x, y) else {
            return 1.0;
        };
        unsafe {
            let mode = CGDisplayCopyDisplayMode(id);
            if mode.is_null() {
                return 1.0;
            }
            let pw = CGDisplayModeGetPixelWidth(mode) as f64;
            let lw = CGDisplayModeGetWidth(mode) as f64;
            CGDisplayModeRelease(mode);
            if lw > 1.0 {
                (pw / lw).clamp(1.0, 4.0)
            } else {
                1.0
            }
        }
    }

    pub fn resize_hwnd_physical(&self, _raw: isize, _w: i32, _h: i32) -> bool {
        false
    }

    pub fn take_display_changed(&self) -> bool {
        false
    }

    pub fn move_window_fast(&self, _x: i32, _y: i32) -> bool {
        false
    }

    pub fn set_toy_hwnd(&self, _hwnd: isize) {}

    pub fn move_hwnd_fast(&self, _raw: isize, _x: i32, _y: i32) -> bool {
        false
    }

    pub fn ensure_hwnd_topmost(&self, _raw: isize) {}

    pub fn ensure_overlay_visible(&self, _force: bool) {}

    pub fn sleep_frame(&self, ms: u32) {
        thread::sleep(Duration::from_millis(ms as u64));
    }

    pub fn take_cursor(&self) -> Option<(i32, i32)> {
        if !self.enabled {
            return None;
        }
        if self.state.tap_active.load(Ordering::Relaxed) {
            return Some(self.state.load_cursor());
        }
        unsafe {
            let ev = CGEventCreate(std::ptr::null());
            if ev.is_null() {
                return None;
            }
            let pt = CGEventGetLocation(ev);
            CFRelease(ev);
            Some((pt.x.round() as i32, pt.y.round() as i32))
        }
    }

    pub fn drain_events(&mut self) -> Vec<InputEvent> {
        if !self.enabled {
            return Vec::new();
        }
        match self.state.events.lock() {
            Ok(mut q) => q.drain(..).collect(),
            Err(_) => Vec::new(),
        }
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

    pub fn inspect_pointer_context(&self, _x: i32, _y: i32) -> PointerContext {
        PointerContext::default()
    }

    pub fn window_rect_by_hwnd(&self, _raw_hwnd: isize) -> Option<[i32; 4]> {
        None
    }

    pub fn is_hwnd_at_point(&self, _target_hwnd: isize, _x: i32, _y: i32) -> bool {
        true
    }

    pub fn foreground_perch_target(&self) -> Option<(isize, [i32; 4], bool)> {
        None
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
        if let Some(h) = self.status_thread.take() {
            let _ = h.join();
        }
        let rl = self.state.runloop_ptr.load(Ordering::Acquire) as CFRunLoopRef;
        if !rl.is_null() {
            unsafe { CFRunLoopStop(rl) };
        }
        if let Some(h) = self.tap_thread.take() {
            let _ = h.join();
        }
    }
}

fn launch_agent_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join("dev.beritwu.popurrs.plist"),
    )
}

fn format_launch_agent_plist(exe: &str) -> String {
    let escaped = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>dev.beritwu.popurrs</string>
  <key>ProgramArguments</key><array><string>{escaped}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    )
}

pub fn get_autostart() -> bool {
    launch_agent_path().is_some_and(|p| p.exists())
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let Some(path) = launch_agent_path() else {
        return Err("HOME environment variable not set".into());
    };
    if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("resolve current exe failed: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create LaunchAgents dir failed: {e}"))?;
        }
        std::fs::write(&path, format_launch_agent_plist(&exe.display().to_string()))
            .map_err(|e| format!("write LaunchAgent plist failed: {e}"))
    } else if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("remove LaunchAgent plist failed: {e}"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{format_launch_agent_plist, is_rect_fullscreen};

    #[test]
    fn launch_agent_plist_escapes_xml() {
        let xml = format_launch_agent_plist("/Applications/Popurrs & Friends.app/Contents/MacOS/popurrs");
        assert!(xml.contains("dev.beritwu.popurrs"));
        assert!(xml.contains("Popurrs &amp; Friends"));
        assert!(xml.contains("<true/>"));
    }

    #[test]
    fn macos_fullscreen_rect_check() {
        assert!(is_rect_fullscreen([0.0, 0.0, 1440.0, 900.0], [0.0, 0.0, 1440.0, 900.0]));
        assert!(!is_rect_fullscreen([0.0, 25.0, 1440.0, 900.0], [0.0, 0.0, 1440.0, 900.0]));
    }
}
