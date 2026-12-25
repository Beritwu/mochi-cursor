use super::{InputEvent, PointerContext, SystemStatus};
use std::collections::VecDeque;
use std::ffi::{c_char, c_double, c_int, c_uchar, c_uint, c_ulong, c_void, CString};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_QUEUED_EVENTS: usize = 256;
const GENERIC_EVENT: c_int = 35;
const XI_RAW_BUTTON_PRESS: c_int = 15;
const XI_RAW_BUTTON_RELEASE: c_int = 16;
const XI_ALL_MASTER_DEVICES: c_int = 1;

#[repr(C)]
struct XGenericEventCookie {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    extension: c_int,
    evtype: c_int,
    cookie: c_uint,
    data: *mut c_void,
}

#[repr(C)]
struct XIValuatorState {
    mask_len: c_int,
    mask: *mut c_uchar,
    values: *mut c_double,
}

#[repr(C)]
struct XIRawEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    extension: c_int,
    evtype: c_int,
    time: c_ulong,
    deviceid: c_int,
    sourceid: c_int,
    detail: c_int,
    flags: c_int,
    valuators: XIValuatorState,
    raw_values: *mut c_double,
}

#[repr(C)]
struct XIEventMask {
    deviceid: c_int,
    mask_len: c_int,
    mask: *mut c_uchar,
}

#[repr(C)]
struct XWindowAttributes {
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    border_width: c_int,
    depth: c_int,
    visual: *mut c_void,
    root: c_ulong,
    class: c_int,
    bit_gravity: c_int,
    win_gravity: c_int,
    backing_store: c_int,
    backing_planes: c_ulong,
    backing_pixel: c_ulong,
    save_under: c_int,
    colormap: c_ulong,
    map_installed: c_int,
    map_state: c_int,
    all_event_masks: isize,
    your_event_mask: isize,
    do_not_propagate_mask: isize,
    override_redirect: c_int,
    screen: *mut c_void,
}

#[repr(C)]
struct XEventPad {
    pad: [isize; 24],
}

#[link(name = "X11")]
extern "C" {
    fn XInitThreads() -> c_int;
    fn XOpenDisplay(display_name: *const c_char) -> *mut c_void;
    fn XCloseDisplay(display: *mut c_void) -> c_int;
    fn XDefaultRootWindow(display: *mut c_void) -> c_ulong;
    fn XDefaultScreen(display: *mut c_void) -> c_int;
    fn XDisplayWidth(display: *mut c_void, screen_number: c_int) -> c_int;
    fn XDisplayHeight(display: *mut c_void, screen_number: c_int) -> c_int;
    fn XQueryPointer(
        display: *mut c_void,
        w: c_ulong,
        root_return: *mut c_ulong,
        child_return: *mut c_ulong,
        root_x_return: *mut c_int,
        root_y_return: *mut c_int,
        win_x_return: *mut c_int,
        win_y_return: *mut c_int,
        mask_return: *mut c_uint,
    ) -> c_int;
    fn XQueryExtension(
        display: *mut c_void,
        name: *const c_char,
        major_opcode_return: *mut c_int,
        first_event_return: *mut c_int,
        first_error_return: *mut c_int,
    ) -> c_int;
    fn XPending(display: *mut c_void) -> c_int;
    fn XNextEvent(display: *mut c_void, event_return: *mut XEventPad) -> c_int;
    fn XGetEventData(display: *mut c_void, cookie: *mut XGenericEventCookie) -> c_int;
    fn XFreeEventData(display: *mut c_void, cookie: *mut XGenericEventCookie);
    fn XFlush(display: *mut c_void) -> c_int;
    fn XInternAtom(display: *mut c_void, atom_name: *const c_char, only_if_exists: c_int) -> c_ulong;
    fn XGetWindowProperty(
        display: *mut c_void,
        w: c_ulong,
        property: c_ulong,
        long_offset: isize,
        long_length: isize,
        delete: c_int,
        req_type: c_ulong,
        actual_type_return: *mut c_ulong,
        actual_format_return: *mut c_int,
        nitems_return: *mut c_ulong,
        bytes_after_return: *mut c_ulong,
        prop_return: *mut *mut c_uchar,
    ) -> c_int;
    fn XFree(data: *mut c_void) -> c_int;
    fn XGetWindowAttributes(
        display: *mut c_void,
        w: c_ulong,
        window_attributes_return: *mut XWindowAttributes,
    ) -> c_int;
    fn XTranslateCoordinates(
        display: *mut c_void,
        src_w: c_ulong,
        dest_w: c_ulong,
        src_x: c_int,
        src_y: c_int,
        dest_x_return: *mut c_int,
        dest_y_return: *mut c_int,
        child_return: *mut c_ulong,
    ) -> c_int;
}

#[link(name = "Xi")]
extern "C" {
    fn XIQueryVersion(
        display: *mut c_void,
        major_version_inout: *mut c_int,
        minor_version_inout: *mut c_int,
    ) -> c_int;
    fn XISelectEvents(
        display: *mut c_void,
        win: c_ulong,
        masks: *mut XIEventMask,
        num_masks: c_int,
    ) -> c_int;
}

fn push_event(events: &Mutex<VecDeque<InputEvent>>, ev: InputEvent) {
    if let Ok(mut q) = events.try_lock() {
        if q.len() >= MAX_QUEUED_EVENTS {
            q.pop_front();
        }
        q.push_back(ev);
    }
}

fn read_x11_active_window(display: *mut c_void, root: c_ulong) -> Option<c_ulong> {
    let name = CString::new("_NET_ACTIVE_WINDOW").ok()?;
    let atom = unsafe { XInternAtom(display, name.as_ptr(), 1) };
    if atom == 0 {
        return None;
    }
    let mut actual_type = 0;
    let mut actual_format = 0;
    let mut nitems = 0;
    let mut bytes_after = 0;
    let mut prop: *mut c_uchar = std::ptr::null_mut();
    let ok = unsafe {
        XGetWindowProperty(
            display,
            root,
            atom,
            0,
            1,
            0,
            0,
            &mut actual_type,
            &mut actual_format,
            &mut nitems,
            &mut bytes_after,
            &mut prop,
        )
    };
    let win = if ok == 0 && !prop.is_null() && nitems >= 1 && actual_format == 32 {
        unsafe { *(prop as *const c_ulong) }
    } else {
        0
    };
    if !prop.is_null() {
        unsafe { XFree(prop as *mut c_void) };
    }
    if win != 0 && win != root {
        Some(win)
    } else {
        None
    }
}

fn read_x11_workarea(display: *mut c_void, root: c_ulong) -> Option<[i32; 4]> {
    let name = CString::new("_NET_WORKAREA").ok()?;
    let atom = unsafe { XInternAtom(display, name.as_ptr(), 1) };
    if atom == 0 {
        return None;
    }
    let mut actual_type = 0;
    let mut actual_format = 0;
    let mut nitems = 0;
    let mut bytes_after = 0;
    let mut prop: *mut c_uchar = std::ptr::null_mut();
    let ok = unsafe {
        XGetWindowProperty(
            display,
            root,
            atom,
            0,
            4,
            0,
            0,
            &mut actual_type,
            &mut actual_format,
            &mut nitems,
            &mut bytes_after,
            &mut prop,
        )
    };
    let res = if ok == 0 && !prop.is_null() && nitems >= 4 && actual_format == 32 {
        let vals = unsafe { std::slice::from_raw_parts(prop as *const isize, 4) };
        let x = vals[0] as i32;
        let y = vals[1] as i32;
        let w = vals[2] as i32;
        let h = vals[3] as i32;
        if w > 0 && h > 0 {
            Some([x, y, x + w, y + h])
        } else {
            None
        }
    } else {
        None
    };
    if !prop.is_null() {
        unsafe { XFree(prop as *mut c_void) };
    }
    res
}

fn is_x11_fullscreen(display: *mut c_void, root: c_ulong) -> bool {
    let Some(win) = read_x11_active_window(display, root) else {
        return false;
    };
    let (Some(state_c), Some(fs_c)) = (
        CString::new("_NET_WM_STATE").ok(),
        CString::new("_NET_WM_STATE_FULLSCREEN").ok(),
    ) else {
        return false;
    };
    let state_atom = unsafe { XInternAtom(display, state_c.as_ptr(), 1) };
    let fs_atom = unsafe { XInternAtom(display, fs_c.as_ptr(), 1) };
    if state_atom == 0 || fs_atom == 0 {
        return false;
    }
    let mut actual_type = 0;
    let mut actual_format = 0;
    let mut nitems = 0;
    let mut bytes_after = 0;
    let mut prop: *mut c_uchar = std::ptr::null_mut();
    let ok = unsafe {
        XGetWindowProperty(
            display,
            win,
            state_atom,
            0,
            32,
            0,
            0,
            &mut actual_type,
            &mut actual_format,
            &mut nitems,
            &mut bytes_after,
            &mut prop,
        )
    };
    let mut full = false;
    if ok == 0 && !prop.is_null() && actual_format == 32 && nitems > 0 {
        let atoms = unsafe { std::slice::from_raw_parts(prop as *const c_ulong, nitems as usize) };
        full = atoms.contains(&fs_atom);
    }
    if !prop.is_null() {
        unsafe { XFree(prop as *mut c_void) };
    }
    full
}

fn parse_wpctl_volume(output: &str) -> Option<f32> {
    if output.contains("[MUTED]") {
        return Some(0.0);
    }
    let after = output.split("Volume:").nth(1)?;
    let token = after.split_whitespace().next()?;
    let val = token.parse::<f32>().ok()?;
    if val.is_finite() {
        Some(val.clamp(0.0, 1.0))
    } else {
        None
    }
}

fn parse_pactl_volume(output: &str) -> Option<f32> {
    let pct_str = output
        .split('%')
        .next()?
        .split_whitespace()
        .last()?;
    let pct = pct_str.parse::<f32>().ok()?;
    if pct.is_finite() {
        Some((pct / 100.0).clamp(0.0, 1.0))
    } else {
        None
    }
}

fn parse_amixer_volume(output: &str) -> Option<f32> {
    if output.contains("[off]") {
        return Some(0.0);
    }
    let start = output.find('[')? + 1;
    let end = output[start..].find("%]")? + start;
    let pct = output[start..end].parse::<f32>().ok()?;
    if pct.is_finite() {
        Some((pct / 100.0).clamp(0.0, 1.0))
    } else {
        None
    }
}

fn read_linux_volume() -> Option<f32> {
    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        if out.status.success() {
            if let Some(v) = parse_wpctl_volume(&String::from_utf8_lossy(&out.stdout)) {
                return Some(v);
            }
        }
    }
    if let Ok(out) = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
    {
        if out.status.success() {
            if let Some(v) = parse_pactl_volume(&String::from_utf8_lossy(&out.stdout)) {
                return Some(v);
            }
        }
    }
    if let Ok(out) = Command::new("amixer").args(["sget", "Master"]).output() {
        if out.status.success() {
            if let Some(v) = parse_amixer_volume(&String::from_utf8_lossy(&out.stdout)) {
                return Some(v);
            }
        }
    }
    None
}

pub struct PlatformMonitor {
    supported: bool,
    enabled: bool,
    display_ptr: isize,
    root: c_ulong,
    events: Arc<Mutex<VecDeque<InputEvent>>>,
    stop: Arc<AtomicBool>,
    input_thread: Option<JoinHandle<()>>,
    status_shared: Arc<Mutex<SystemStatus>>,
    status_stop: Arc<(Mutex<bool>, Condvar)>,
    status_thread: Option<JoinHandle<()>>,
    cached_status: SystemStatus,
}

impl PlatformMonitor {
    pub fn start(enabled: bool, _self_hwnd: isize) -> Self {
        let has_display = std::env::var_os("DISPLAY").is_some();
        let events = Arc::new(Mutex::new(VecDeque::with_capacity(32)));
        let stop = Arc::new(AtomicBool::new(false));
        let status_shared = Arc::new(Mutex::new(SystemStatus::default()));
        let status_stop = Arc::new((Mutex::new(false), Condvar::new()));
        let mut display_ptr = 0isize;
        let mut root = 0;
        let mut supported = false;
        let mut input_thread = None;
        let mut status_thread = None;

        if enabled && has_display {
            unsafe {
                XInitThreads();
                let dpy = XOpenDisplay(std::ptr::null());
                if !dpy.is_null() {
                    display_ptr = dpy as isize;
                    root = XDefaultRootWindow(dpy);
                    supported = true;
                }
            }
        }

        if supported {
            let ev_bg = events.clone();
            let stop_bg = stop.clone();
            input_thread = Some(thread::spawn(move || unsafe {
                let dpy = XOpenDisplay(std::ptr::null());
                if dpy.is_null() {
                    return;
                }
                let r = XDefaultRootWindow(dpy);
                let xi_name = CString::new("XInputExtension").unwrap();
                let mut xi_opcode: c_int = 0;
                let mut first_event: c_int = 0;
                let mut first_error: c_int = 0;
                let mut has_xi2 = false;
                if XQueryExtension(
                    dpy,
                    xi_name.as_ptr(),
                    &mut xi_opcode,
                    &mut first_event,
                    &mut first_error,
                ) != 0
                {
                    let mut maj = 2;
                    let mut min = 0;
                    if XIQueryVersion(dpy, &mut maj, &mut min) == 0 && maj >= 2 {
                        let mut mask_bits = [0u8; 4];
                        mask_bits[(XI_RAW_BUTTON_PRESS / 8) as usize] |=
                            1u8 << (XI_RAW_BUTTON_PRESS % 8);
                        mask_bits[(XI_RAW_BUTTON_RELEASE / 8) as usize] |=
                            1u8 << (XI_RAW_BUTTON_RELEASE % 8);
                        let mut em = XIEventMask {
                            deviceid: XI_ALL_MASTER_DEVICES,
                            mask_len: mask_bits.len() as c_int,
                            mask: mask_bits.as_mut_ptr(),
                        };
                        if XISelectEvents(dpy, r, &mut em, 1) == 0 {
                            XFlush(dpy);
                            has_xi2 = true;
                        }
                    }
                }

                let mut prev_btns = [false; 3];
                while !stop_bg.load(Ordering::Relaxed) {
                    if has_xi2 {
                        while XPending(dpy) > 0 {
                            let mut raw = XEventPad { pad: [0; 24] };
                            XNextEvent(dpy, &mut raw);
                            let cookie = &mut raw as *mut XEventPad as *mut XGenericEventCookie;
                            if (*cookie).type_ == GENERIC_EVENT
                                && (*cookie).extension == xi_opcode
                                && XGetEventData(dpy, cookie) != 0
                            {
                                let re = &*((*cookie).data as *const XIRawEvent);
                                let down = re.evtype == XI_RAW_BUTTON_PRESS;
                                match re.detail {
                                    1 => push_event(
                                        &ev_bg,
                                        if down { InputEvent::ButtonDown(0) } else { InputEvent::ButtonUp(0) },
                                    ),
                                    2 => push_event(
                                        &ev_bg,
                                        if down { InputEvent::ButtonDown(2) } else { InputEvent::ButtonUp(2) },
                                    ),
                                    3 => push_event(
                                        &ev_bg,
                                        if down { InputEvent::ButtonDown(1) } else { InputEvent::ButtonUp(1) },
                                    ),
                                    4 if down => push_event(&ev_bg, InputEvent::Wheel(120)),
                                    5 if down => push_event(&ev_bg, InputEvent::Wheel(-120)),
                                    6 if down => push_event(&ev_bg, InputEvent::Wheel(120)),
                                    7 if down => push_event(&ev_bg, InputEvent::Wheel(-120)),
                                    _ => {}
                                }
                                XFreeEventData(dpy, cookie);
                            }
                        }
                    } else {
                        let (mut rr, mut cr) = (0, 0);
                        let (mut rx, mut ry, mut wx, mut wy) = (0, 0, 0, 0);
                        let mut mask: c_uint = 0;
                        if XQueryPointer(
                            dpy, r, &mut rr, &mut cr, &mut rx, &mut ry, &mut wx, &mut wy, &mut mask,
                        ) != 0
                        {
                            let bits = [1u32 << 8, 1u32 << 10, 1u32 << 9]; // Button1, Button3, Button2
                            for (idx, bit) in bits.into_iter().enumerate() {
                                let pressed = (mask & bit) != 0;
                                if pressed != prev_btns[idx] {
                                    prev_btns[idx] = pressed;
                                    push_event(
                                        &ev_bg,
                                        if pressed {
                                            InputEvent::ButtonDown(idx as u8)
                                        } else {
                                            InputEvent::ButtonUp(idx as u8)
                                        },
                                    );
                                }
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(8));
                }
                XCloseDisplay(dpy);
            }));

            let st_shared = status_shared.clone();
            let st_stop = status_stop.clone();
            status_thread = Some(thread::spawn(move || {
                let dpy = unsafe { XOpenDisplay(std::ptr::null()) };
                let r = if !dpy.is_null() {
                    unsafe { XDefaultRootWindow(dpy) }
                } else {
                    0
                };
                let mut cached = SystemStatus::default();
                loop {
                    cached.volume = read_linux_volume();
                    if !dpy.is_null() {
                        cached.fullscreen = is_x11_fullscreen(dpy, r);
                    }
                    if let Ok(mut guard) = st_shared.lock() {
                        *guard = cached;
                    }
                    let (lock, cvar) = &*st_stop;
                    if let Ok(stop) = lock.lock() {
                        if *stop {
                            break;
                        }
                        if let Ok((g, _)) = cvar.wait_timeout(stop, Duration::from_millis(320)) {
                            if *g {
                                break;
                            }
                        }
                    } else {
                        break;
                    }
                }
                if !dpy.is_null() {
                    unsafe { XCloseDisplay(dpy) };
                }
            }));
        }

        Self {
            supported,
            enabled,
            display_ptr,
            root,
            events,
            stop,
            input_thread,
            status_shared,
            status_stop,
            status_thread,
            cached_status: SystemStatus::default(),
        }
    }

    pub fn is_supported(&self) -> bool {
        self.supported
    }

    pub fn window_size(&self) -> Option<(i32, i32)> {
        None
    }

    pub fn monitor_bounds(&self, _x: i32, _y: i32) -> Option<([i32; 4], [i32; 4])> {
        if !self.supported || self.display_ptr == 0 {
            return None;
        }
        unsafe {
            let dpy = self.display_ptr as *mut c_void;
            let scr = XDefaultScreen(dpy);
            let mon = [0, 0, XDisplayWidth(dpy, scr), XDisplayHeight(dpy, scr)];
            let work = read_x11_workarea(dpy, self.root).unwrap_or(mon);
            Some((mon, work))
        }
    }

    pub fn monitor_dpi_scale(&self, _x: i32, _y: i32) -> f64 {
        if let Ok(s) = std::env::var("GDK_SCALE") {
            if let Ok(v) = s.parse::<f64>() {
                if v.is_finite() {
                    return v.clamp(1.0, 4.0);
                }
            }
        }
        1.0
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
        if !self.enabled || !self.supported || self.display_ptr == 0 {
            return None;
        }
        unsafe {
            let dpy = self.display_ptr as *mut c_void;
            let (mut rr, mut cr) = (0, 0);
            let (mut rx, mut ry, mut wx, mut wy) = (0, 0, 0, 0);
            let mut mask: c_uint = 0;
            if XQueryPointer(
                dpy, self.root, &mut rr, &mut cr, &mut rx, &mut ry, &mut wx, &mut wy, &mut mask,
            ) != 0
            {
                Some((rx, ry))
            } else {
                None
            }
        }
    }

    pub fn drain_events(&mut self) -> Vec<InputEvent> {
        if !self.enabled || !self.supported {
            return Vec::new();
        }
        match self.events.lock() {
            Ok(mut q) => q.drain(..).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn poll_status(&mut self, _cursor_x: i32, _cursor_y: i32) -> SystemStatus {
        if !self.enabled || !self.supported {
            return SystemStatus::default();
        }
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
        if !self.supported || self.display_ptr == 0 {
            return None;
        }
        unsafe {
            let dpy = self.display_ptr as *mut c_void;
            let win = read_x11_active_window(dpy, self.root)?;
            let mut attrs = std::mem::zeroed::<XWindowAttributes>();
            if XGetWindowAttributes(dpy, win, &mut attrs) == 0 || attrs.width < 320 || attrs.height < 200 {
                return None;
            }
            let (mut tx, mut ty) = (0, 0);
            let mut child = 0;
            XTranslateCoordinates(dpy, win, self.root, 0, 0, &mut tx, &mut ty, &mut child);
            Some((win as isize, [tx, ty, tx + attrs.width, ty + attrs.height], false))
        }
    }
}

impl Drop for PlatformMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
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
        if let Some(h) = self.input_thread.take() {
            let _ = h.join();
        }
        if self.display_ptr != 0 {
            unsafe { XCloseDisplay(self.display_ptr as *mut c_void) };
            self.display_ptr = 0;
        }
    }
}

fn autostart_desktop_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("popurrs.desktop"))
}

fn format_desktop_entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Popurrs\nExec=\"{exe}\"\nX-GNOME-Autostart-enabled=true\n"
    )
}

pub fn get_autostart() -> bool {
    autostart_desktop_path().is_some_and(|p| p.exists())
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let Some(path) = autostart_desktop_path() else {
        return Err("HOME / XDG_CONFIG_HOME not set".into());
    };
    if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("resolve current exe failed: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create autostart dir failed: {e}"))?;
        }
        std::fs::write(&path, format_desktop_entry(&exe.display().to_string()))
            .map_err(|e| format!("write desktop entry failed: {e}"))
    } else if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("remove desktop entry failed: {e}"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{format_desktop_entry, parse_amixer_volume, parse_pactl_volume, parse_wpctl_volume};

    #[test]
    fn parses_linux_volume_outputs() {
        assert_eq!(parse_wpctl_volume("Volume: 0.65\n"), Some(0.65));
        assert_eq!(parse_wpctl_volume("Volume: 0.80 [MUTED]\n"), Some(0.0));
        assert_eq!(parse_pactl_volume("Volume: front-left: 42598 /  65% / -11.20 dB"), Some(0.65));
        assert_eq!(parse_amixer_volume("  Mono: Playback 52 [65%] [on]"), Some(0.65));
        assert_eq!(parse_amixer_volume("  Mono: Playback 0 [0%] [off]"), Some(0.0));
        assert_eq!(parse_wpctl_volume("invalid"), None);
    }

    #[test]
    fn formats_xdg_autostart_entry() {
        let entry = format_desktop_entry("/usr/bin/popurrs-desktop");
        assert!(entry.contains("Name=Popurrs"));
        assert!(entry.contains("Exec=\"/usr/bin/popurrs-desktop\""));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }
}
