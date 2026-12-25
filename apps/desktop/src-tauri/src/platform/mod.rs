#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    ButtonDown(u8),
    ButtonUp(u8),
    Wheel(i32),
    WindowDrag(bool),
    OleDrag(bool),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PointerContext {
    pub ibeam_cursor: bool,
    pub file_surface: bool,
    pub shell_drag_active: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemStatus {
    pub volume: Option<f32>,
    pub loading_cursor: bool,
    pub fullscreen: bool,
    pub typing_ghost: bool,
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{get_autostart, set_autostart, PlatformMonitor};

#[cfg(not(windows))]
mod fallback;
#[cfg(not(windows))]
pub use fallback::{get_autostart, set_autostart, PlatformMonitor};
