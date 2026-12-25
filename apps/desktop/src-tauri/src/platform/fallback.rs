use super::{InputEvent, PointerContext, SystemStatus};

pub struct PlatformMonitor;

impl PlatformMonitor {
    pub fn start(_enabled: bool, _self_hwnd: isize) -> Self {
        Self
    }

    pub fn is_supported(&self) -> bool {
        false
    }

    pub fn window_size(&self) -> Option<(i32, i32)> {
        None
    }

    pub fn monitor_bounds(&self, _x: i32, _y: i32) -> Option<([i32; 4], [i32; 4])> {
        None
    }

    pub fn monitor_dpi_scale(&self, _x: i32, _y: i32) -> f64 {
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
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }

    pub fn take_cursor(&self) -> Option<(i32, i32)> {
        None
    }

    pub fn drain_events(&mut self) -> Vec<InputEvent> {
        Vec::new()
    }

    pub fn poll_status(&mut self, _cursor_x: i32, _cursor_y: i32) -> SystemStatus {
        SystemStatus::default()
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

pub fn get_autostart() -> bool {
    false
}

pub fn set_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}
