use super::{InputEvent, PointerContext, SystemStatus};
use device_query::{DeviceQuery, DeviceState};

pub struct PlatformMonitor {
    device: Option<DeviceState>,
    buttons: [bool; 3],
}

impl PlatformMonitor {
    pub fn start(enabled: bool, _self_hwnd: isize) -> Self {
        let supported = !cfg!(target_os = "linux")
            || (std::env::var_os("DISPLAY").is_some()
                && std::env::var("XDG_SESSION_TYPE").unwrap_or_default() != "wayland");
        let device = if enabled && supported {
            DeviceState::checked_new()
        } else {
            None
        };
        Self {
            device,
            buttons: [false; 3],
        }
    }

    pub fn is_supported(&self) -> bool {
        self.device.is_some()
    }

    pub fn window_size(&self) -> Option<(i32, i32)> {
        None
    }

    pub fn monitor_bounds(&self, _x: i32, _y: i32) -> Option<([i32; 4], [i32; 4])> {
        None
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
        let m = self.device.as_ref()?.get_mouse();
        Some(m.coords)
    }

    pub fn drain_events(&mut self) -> Vec<InputEvent> {
        let Some(device) = self.device.as_ref() else {
            return Vec::new();
        };
        let m = device.get_mouse();
        let mut out = Vec::new();
        // Index 0 is unused by device_query; map left/right/middle by OS convention.
        for (idx, slot) in self.buttons.iter_mut().enumerate() {
            let index = if cfg!(target_os = "linux") {
                [1, 3, 2][idx]
            } else {
                idx + 1
            };
            let pressed = m.button_pressed.get(index).copied().unwrap_or(false);
            if pressed != *slot {
                out.push(if pressed {
                    InputEvent::ButtonDown(idx as u8)
                } else {
                    InputEvent::ButtonUp(idx as u8)
                });
                *slot = pressed;
            }
        }
        out
    }

    pub fn poll_status(&mut self, _cursor_x: i32, _cursor_y: i32) -> SystemStatus {
        SystemStatus::default()
    }

    pub fn inspect_pointer_context(&self, _x: i32, _y: i32) -> PointerContext {
        PointerContext {
            ibeam_cursor: false,
            file_surface: true,
            shell_drag_active: false,
        }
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
