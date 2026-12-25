#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod platform;
mod settings;

use audio::SoundPlayer;
use popurrs_core::{Action, InteractiveToy, PointerInput, SmoothFollower};
use platform::{InputEvent, PlatformMonitor};
use serde::Serialize;
use settings::Settings;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    Emitter, Listener, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder,
};

const VOLUME_CHANGE_THRESHOLD: f32 = 0.004;
const FRAME_INTERVAL_MS: u64 = 12;
const PARK_MARGIN_PX: i32 = 12;
const PREVIEW_GRACE_MS: u64 = 2200;
const IN_APP_HOLD_GHOST_MS: u64 = 220;
const SELECT_DRAG_PX: f64 = 8.0;
const SELECTION_GHOST_GRACE_MS: u64 = 180;
const RIGHT_HOLD_MENU_MS: u64 = 320;
const TOY_WIN_PX: i32 = 84;

fn toy_toast_label(toy: InteractiveToy) -> &'static str {
    match toy {
        InteractiveToy::Laser => "已切：激光",
        InteractiveToy::Fish => "已切：鱼干",
        InteractiveToy::None => "已切：跟随",
    }
}

#[derive(Clone)]
struct AppState {
    settings: Arc<Mutex<Settings>>,
    pending_action: Arc<Mutex<Option<(Action, bool)>>>,
    config_path: PathBuf,
}

fn parse_action_name(name: &str) -> Option<Action> {
    Some(match name {
        "idle" => Action::Idle,
        "walk" => Action::Walk,
        "run" => Action::Run,
        "sit" => Action::Sit,
        "load" => Action::Load,
        "lie" => Action::Lie,
        "sleep" => Action::Sleep,
        "wake" => Action::Wake,
        "left" => Action::Left,
        "right" => Action::Right,
        "both" => Action::Both,
        "fall" => Action::Fall,
        "purr" => Action::Purr,
        "stretch" => Action::Stretch,
        "meow" => Action::Meow,
        "roll" => Action::Roll,
        "peek" => Action::Peek,
        "feed" => Action::Feed,
        "groom" => Action::Groom,
        "pounce" => Action::Pounce,
        "sniff" => Action::Sniff,
        "drool" => Action::Drool,
        _ => return None,
    })
}

fn open_or_focus_panel(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("panel") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(
        app,
        "panel",
        WebviewUrl::App("index.html?view=panel".into()),
    )
    .title("Popurrs 控制面板")
    .inner_size(880.0, 620.0)
    .min_inner_size(760.0, 540.0)
    .resizable(true)
    .center()
    .visible(true)
    .build();
}

fn apply_settings(
    app: &tauri::AppHandle,
    state: &AppState,
    mut next: Settings,
) -> Result<Settings, String> {
    next.sanitize();
    let prev = state
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();

    if next.autostart != prev.autostart {
        platform::set_autostart(next.autostart)?;
    }
    if next.size != prev.size {
        if let Some(w) = app.get_webview_window("pet") {
            let sz = next.size as f64;
            let _ = w.set_size(LogicalSize::new(sz, sz));
        }
    }

    if let Ok(mut guard) = state.settings.lock() {
        *guard = next.clone();
    }
    if !state.config_path.as_os_str().is_empty() {
        let _ = next.save(&state.config_path);
    }
    if let Some(panel) = app.get_webview_window("panel") {
        let _ = panel.emit("settings-updated", next.clone());
    }
    Ok(next)
}

#[tauri::command]
fn get_settings(state: tauri::State<'_, AppState>) -> Result<Settings, String> {
    let mut s = state
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    s.autostart = platform::get_autostart();
    Ok(s)
}

#[tauri::command]
fn update_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    apply_settings(&app, &state, settings)
}

#[tauri::command]
fn preview_action(state: tauri::State<'_, AppState>, action: String) -> Result<(), String> {
    let act = parse_action_name(&action).ok_or_else(|| format!("unknown action: {action}"))?;
    if let Ok(mut slot) = state.pending_action.lock() {
        *slot = Some((act, false));
    }
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PetFrame {
    action: String,
    direction: u8,
    heading: f32,
    head_yaw: f32,
    eye_look_x: f32,
    eye_look_y: f32,
    cursor_dx: f32,
    cursor_dy: f32,
    phase: f64,
    gait: f32,
    roll_dir: f32,
    loudness: f32,
    coat: String,
    expr: String,
    eye_color: String,
    glow_rim: bool,
    laser_dot: String,
    active_toy: String,
    toy_menu_open: bool,
    toy_toast: String,
    visible: bool,
    opacity: f32,
    hat: String,
    glasses: String,
    neck: String,
    clothes: String,
    socks: String,
    drag: bool,
    park: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ToyFrame {
    kind: String,
    color: String,
    eat_progress: f32,
    visible: bool,
}

fn main() {
    let shared_settings = Arc::new(Mutex::new(Settings::default()));
    let pending_action: Arc<Mutex<Option<(Action, bool)>>> = Arc::new(Mutex::new(None));

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            preview_action
        ])
        .setup(move |app| {
            let smoke = std::env::args().any(|a| a == "--smoke");
            let open_panel_on_start = std::env::args().any(|a| a == "--panel");

            let config_path = app
                .path()
                .app_config_dir()
                .map(|dir| dir.join("settings.json"))
                .unwrap_or_else(|_| PathBuf::from("settings.json"));
            let mut loaded = if smoke {
                Settings::default()
            } else {
                Settings::load(&config_path)
            };
            if !smoke {
                loaded.autostart = platform::get_autostart();
            }
            if let Ok(mut guard) = shared_settings.lock() {
                *guard = loaded.clone();
            }
            let app_state = AppState {
                settings: shared_settings.clone(),
                pending_action: pending_action.clone(),
                config_path: if smoke { PathBuf::new() } else { config_path },
            };
            app.manage(app_state.clone());

            let win = app.get_webview_window("pet").ok_or("missing pet window")?;
            let can_click_through = win.set_ignore_cursor_events(true).is_ok();
            let _ = win.set_focusable(false);
            let _ = win.set_size(LogicalSize::new(loaded.size as f64, loaded.size as f64));
            #[cfg(windows)]
            let self_hwnd = win.hwnd().map(|h| h.0 as isize).unwrap_or(0);
            #[cfg(not(windows))]
            let self_hwnd = 0isize;

            let toy_win_opt = if !smoke {
                WebviewWindowBuilder::new(
                    app,
                    "toy",
                    WebviewUrl::App("index.html?view=toy".into()),
                )
                .title("Popurrs Toy")
                .inner_size(TOY_WIN_PX as f64, TOY_WIN_PX as f64)
                .transparent(true)
                .decorations(false)
                .visible(false)
                .focused(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .shadow(false)
                .build()
                .ok()
                .inspect(|tw| {
                    let _ = tw.set_ignore_cursor_events(true);
                    let _ = tw.set_focusable(false);
                })
            } else {
                None
            };
            #[cfg(windows)]
            let toy_hwnd = toy_win_opt
                .as_ref()
                .and_then(|tw| tw.hwnd().ok())
                .map(|h| h.0 as isize)
                .unwrap_or(0);
            #[cfg(not(windows))]
            let toy_hwnd = 0isize;
            let _ = &toy_win_opt;

            let open_panel =
                MenuItem::with_id(app, "open-panel", "打开控制面板 / 游乐场", true, None::<&str>)?;
            let toggle = MenuItem::with_id(app, "toggle", "显示 / 隐藏桌宠", true, None::<&str>)?;
            let park = MenuItem::with_id(
                app,
                "park",
                "跟随鼠标 / 停靠右下角",
                true,
                None::<&str>,
            )?;
            let quiet =
                MenuItem::with_id(app, "quiet", "专注模式（开/关）", true, None::<&str>)?;
            let ghost =
                MenuItem::with_id(app, "ghost", "打字 / 选字半透明避让（开/关）", true, None::<&str>)?;
            let autostart_item =
                MenuItem::with_id(app, "autostart", "开机自动启动（开/关）", true, None::<&str>)?;

            let coat_black = MenuItem::with_id(app, "coat-black", "纯黑猫", true, None::<&str>)?;
            let coat_orange = MenuItem::with_id(app, "coat-orange", "橘猫", true, None::<&str>)?;
            let coat_tux = MenuItem::with_id(app, "coat-tuxedo", "奶牛猫", true, None::<&str>)?;
            let coat_white = MenuItem::with_id(app, "coat-white", "雪白猫", true, None::<&str>)?;
            let coat_calico = MenuItem::with_id(app, "coat-calico", "三花猫", true, None::<&str>)?;
            let coat_menu = Submenu::with_items(
                app,
                "毛色",
                true,
                &[&coat_black, &coat_orange, &coat_tux, &coat_white, &coat_calico],
            )?;

            let outfit_a =
                MenuItem::with_id(app, "outfit-a", "文艺贝雷套（贝雷帽+粉领结）", true, None::<&str>)?;
            let outfit_b = MenuItem::with_id(
                app,
                "outfit-b",
                "学院毛衣套（眼镜+围巾+毛衣+条纹袜）",
                true,
                None::<&str>,
            )?;
            let outfit_c = MenuItem::with_id(
                app,
                "outfit-c",
                "小国王披风套（皇冠+披风+小黄靴）",
                true,
                None::<&str>,
            )?;
            let outfit_none = MenuItem::with_id(app, "outfit-none", "清空配饰", true, None::<&str>)?;
            let hat = MenuItem::with_id(app, "hat", "切换帽子", true, None::<&str>)?;
            let glasses = MenuItem::with_id(app, "glasses", "切换眼镜", true, None::<&str>)?;
            let neck = MenuItem::with_id(app, "neck", "切换颈饰", true, None::<&str>)?;
            let clothes = MenuItem::with_id(app, "clothes", "切换衣服", true, None::<&str>)?;
            let socks = MenuItem::with_id(app, "socks", "切换袜靴", true, None::<&str>)?;
            let outfits_menu = Submenu::with_items(
                app,
                "装扮与配饰",
                true,
                &[
                    &outfit_a,
                    &outfit_b,
                    &outfit_c,
                    &outfit_none,
                    &hat,
                    &glasses,
                    &neck,
                    &clothes,
                    &socks,
                ],
            )?;

            let size96 = MenuItem::with_id(app, "size96", "小（96 px）", true, None::<&str>)?;
            let size128 = MenuItem::with_id(app, "size128", "中（128 px）", true, None::<&str>)?;
            let size160 = MenuItem::with_id(app, "size160", "大（160 px）", true, None::<&str>)?;
            let size_menu =
                Submenu::with_items(app, "桌宠尺寸", true, &[&size96, &size128, &size160])?;

            let vol0 = MenuItem::with_id(app, "vol0", "静音（0%）", true, None::<&str>)?;
            let vol25 = MenuItem::with_id(app, "vol25", "25%", true, None::<&str>)?;
            let vol50 = MenuItem::with_id(app, "vol50", "50%", true, None::<&str>)?;
            let vol85 = MenuItem::with_id(app, "vol85", "85%", true, None::<&str>)?;
            let vol100 = MenuItem::with_id(app, "vol100", "100%", true, None::<&str>)?;
            let vol_menu = Submenu::with_items(
                app,
                "提示音音量",
                true,
                &[&vol0, &vol25, &vol50, &vol85, &vol100],
            )?;

            let preview_meow = MenuItem::with_id(app, "preview-meow", "调音量喵叫", true, None::<&str>)?;
            let preview_feed = MenuItem::with_id(app, "preview-feed", "喂小鱼干", true, None::<&str>)?;
            let preview_groom = MenuItem::with_id(app, "preview-groom", "舔毛洗脸", true, None::<&str>)?;
            let preview_pounce = MenuItem::with_id(app, "preview-pounce", "激光扑抓", true, None::<&str>)?;
            let preview_sniff = MenuItem::with_id(app, "preview-sniff", "闻味寻鱼", true, None::<&str>)?;
            let preview_drool = MenuItem::with_id(app, "preview-drool", "星星眼流口水", true, None::<&str>)?;
            let preview_purr = MenuItem::with_id(app, "preview-purr", "轻晃呼噜冒爱心", true, None::<&str>)?;
            let preview_fall = MenuItem::with_id(app, "preview-fall", "猛晃晕倒", true, None::<&str>)?;
            let preview_roll = MenuItem::with_id(app, "preview-roll", "滚轮翻滚", true, None::<&str>)?;
            let preview_load = MenuItem::with_id(app, "preview-load", "加载转圈", true, None::<&str>)?;
            let preview_sleep = MenuItem::with_id(app, "preview-sleep", "打盹睡觉", true, None::<&str>)?;
            let preview_menu = Submenu::with_items(
                app,
                "预览动作",
                true,
                &[
                    &preview_feed,
                    &preview_groom,
                    &preview_pounce,
                    &preview_sniff,
                    &preview_drool,
                    &preview_meow,
                    &preview_purr,
                    &preview_fall,
                    &preview_roll,
                    &preview_load,
                    &preview_sleep,
                ],
            )?;

            let toy_none = MenuItem::with_id(app, "toy-none", "🐾 正常跟随", true, None::<&str>)?;
            let toy_laser = MenuItem::with_id(app, "toy-laser", "🔴 逗猫激光", true, None::<&str>)?;
            let toy_fish = MenuItem::with_id(app, "toy-fish", "🐟 投喂小鱼干", true, None::<&str>)?;
            let toy_menu = Submenu::with_items(
                app,
                "互动道具",
                true,
                &[&toy_none, &toy_laser, &toy_fish],
            )?;

            let sep0 = PredefinedMenuItem::separator(app)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &open_panel,
                    &sep0,
                    &toggle,
                    &park,
                    &quiet,
                    &ghost,
                    &autostart_item,
                    &sep1,
                    &coat_menu,
                    &outfits_menu,
                    &toy_menu,
                    &size_menu,
                    &vol_menu,
                    &preview_menu,
                    &sep2,
                    &quit,
                ],
            )?;

            let menu_state = app_state.clone();
            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Popurrs（左键打开控制面板）")
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = ev
                    {
                        open_or_focus_panel(tray.app_handle());
                    }
                })
                .on_menu_event(move |app, e| {
                    let id = e.id().as_ref();
                    if id == "quit" {
                        app.exit(0);
                        return;
                    }
                    if id == "open-panel" {
                        open_or_focus_panel(app);
                        return;
                    }
                    if let Some(action) = match id {
                        "preview-feed" => Some((Action::Feed, false)),
                        "preview-groom" => Some((Action::Groom, false)),
                        "preview-pounce" => Some((Action::Pounce, false)),
                        "preview-sniff" => Some((Action::Sniff, false)),
                        "preview-drool" => Some((Action::Drool, false)),
                        "preview-meow" => Some((Action::Meow, false)),
                        "preview-roll" => Some((Action::Roll, false)),
                        "preview-fall" => Some((Action::Fall, false)),
                        "preview-purr" => Some((Action::Purr, false)),
                        "preview-load" => Some((Action::Load, false)),
                        "preview-sleep" => Some((Action::Sleep, true)),
                        _ => None,
                    } {
                        if let Ok(mut slot) = menu_state.pending_action.lock() {
                            *slot = Some(action);
                        }
                        return;
                    }

                    let mut next = match menu_state.settings.lock() {
                        Ok(g) => g.clone(),
                        Err(_) => return,
                    };
                    let mut changed = true;
                    match id {
                        "toggle" => next.visible = !next.visible,
                        "park" => next.park = !next.park,
                        "quiet" => next.quiet = !next.quiet,
                        "ghost" => next.typing_ghost_enabled = !next.typing_ghost_enabled,
                        "autostart" => next.autostart = !next.autostart,
                        "coat-black" => next.coat = "black".into(),
                        "coat-orange" => next.coat = "orange".into(),
                        "coat-tuxedo" => next.coat = "tuxedo".into(),
                        "coat-white" => next.coat = "white".into(),
                        "coat-calico" => next.coat = "calico".into(),
                        "outfit-a" => {
                            next.hat = "a".into();
                            next.glasses = "none".into();
                            next.neck = "a".into();
                            next.clothes = "none".into();
                            next.socks = "none".into();
                        }
                        "outfit-b" => {
                            next.hat = "none".into();
                            next.glasses = "a".into();
                            next.neck = "b".into();
                            next.clothes = "a".into();
                            next.socks = "a".into();
                        }
                        "outfit-c" => {
                            next.hat = "b".into();
                            next.glasses = "none".into();
                            next.neck = "none".into();
                            next.clothes = "b".into();
                            next.socks = "b".into();
                        }
                        "outfit-none" => {
                            next.hat = "none".into();
                            next.glasses = "none".into();
                            next.neck = "none".into();
                            next.clothes = "none".into();
                            next.socks = "none".into();
                        }
                        "hat" => {
                            next.hat = match next.hat.as_str() {
                                "none" => "a",
                                "a" => "b",
                                _ => "none",
                            }
                            .into();
                        }
                        "glasses" => {
                            next.glasses = match next.glasses.as_str() {
                                "none" => "a",
                                "a" => "b",
                                _ => "none",
                            }
                            .into();
                        }
                        "neck" => {
                            next.neck = match next.neck.as_str() {
                                "none" => "a",
                                "a" => "b",
                                _ => "none",
                            }
                            .into();
                        }
                        "clothes" => {
                            next.clothes = match next.clothes.as_str() {
                                "none" => "a",
                                "a" => "b",
                                _ => "none",
                            }
                            .into();
                        }
                        "socks" => {
                            next.socks = match next.socks.as_str() {
                                "none" => "a",
                                "a" => "b",
                                _ => "none",
                            }
                            .into();
                        }
                        "size96" => next.size = 96,
                        "size128" => next.size = 128,
                        "size160" => next.size = 160,
                        "vol0" => next.volume = 0,
                        "vol25" => next.volume = 25,
                        "vol50" => next.volume = 50,
                        "vol85" => next.volume = 85,
                        "vol100" => next.volume = 100,
                        "toy-none" => next.active_toy = "none".into(),
                        "toy-laser" => next.active_toy = "laser".into(),
                        "toy-fish" => next.active_toy = "fish".into(),
                        _ => changed = false,
                    }
                    if changed {
                        let _ = apply_settings(app, &menu_state, next);
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            if !smoke && open_panel_on_start {
                open_or_focus_panel(app.handle());
            }

            let app_handle = app.handle().clone();
            let app_state_loop = app_state.clone();
            let state = shared_settings.clone();
            let cmd = pending_action.clone();
            let receipt = Arc::new(AtomicBool::new(false));
            let mark = receipt.clone();
            let toy_ready = Arc::new(AtomicBool::new(false));
            let toy_ready_mark = toy_ready.clone();
            app_handle.listen("toy-ready", move |_| {
                toy_ready_mark.store(true, Ordering::Relaxed);
            });
            app_handle.listen("pet-ready", move |e| {
                let painted = serde_json::from_str::<serde_json::Value>(e.payload())
                    .ok()
                    .and_then(|v| {
                        let r = v.get("renderer").and_then(|s| s.as_str());
                        if r == Some("sdf") {
                            v.get("paintedPixels").and_then(|v| v.as_u64())
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                if painted >= 16 {
                    mark.store(true, Ordering::Relaxed);
                }
            });

            std::thread::spawn(move || {
                let mut monitor = PlatformMonitor::start(!smoke, self_hwnd);
                if toy_hwnd != 0 {
                    monitor.set_toy_hwnd(toy_hwnd);
                }
                let mut sound = SoundPlayer::new();
                let start = Instant::now();
                let mut prev_instant = start;
                let init_cursor = monitor.take_cursor().unwrap_or((400, 400));
                let mut follower = SmoothFollower::new(init_cursor.0 as f64, init_cursor.1 as f64);
                let mut last_cursor = init_cursor;
                let mut live_cursor = init_cursor;
                let mut last_win_pos: Option<(i32, i32)> = None;
                let mut focus_active_hwnd: isize = 0;
                let mut focus_candidate_hwnd: isize = 0;
                let mut focus_candidate_since: Option<Instant> = None;
                let mut focus_last_pos: Option<(i32, i32)> = None;
                let mut shown = false;
                let mut left_held = false;
                let mut right_held = false;
                let mut mid_held = false;
                let mut window_dragging = false;
                let mut ole_dragging = false;
                let mut left_down_at: Option<Instant> = None;
                let mut right_down_at: Option<Instant> = None;
                let mut toy_menu_open = false;
                let mut wheel_accum: i32 = 0;
                let mut toy_toast = String::new();
                let mut toy_toast_until: u64 = 0;
                let mut toy_shown = false;
                let mut last_toy_pos: Option<(i32, i32)> = None;
                let mut prev_toy_kind = String::from("none");
                let mut prev_toy_color = String::from("red");
                let mut prev_toy_eat: f32 = -1.0;
                let mut prev_toy_visible = false;
                let mut fish_in_progress = false;
                let mut last_toy_emit = Instant::now();
                let mut prev_active_toy = String::from("none");
                let mut prev_toy_menu_open = false;
                let mut prev_toy_toast = String::new();
                let mut left_down_pos: (i32, i32) = init_cursor;
                let mut left_drag_moved = false;
                let mut file_drag_latched = false;
                let mut ibeam_latched = false;
                let mut selection_ghost_until: Option<Instant> = None;
                let mut last_volume: Option<f32> = None;
                let mut prev_settings: Option<Settings> = None;
                let mut prev_phase: f64 = -1.0;
                let mut prev_gait: f32 = 1.0;
                let mut prev_action = Action::Idle;
                let mut prev_heading: f32 = 99.0;
                let mut prev_head_yaw: f32 = 99.0;
                let mut prev_eye_x: f32 = 99.0;
                let mut prev_eye_y: f32 = 99.0;
                let mut prev_cursor_dx: f32 = 99.0;
                let mut prev_cursor_dy: f32 = 99.0;
                let mut prev_dir: u8 = 99;
                let mut prev_opacity: f32 = 1.0;
                let mut prev_visible = false;
                let mut last_z_guard = Instant::now();
                let mut last_emit = Instant::now();
                let mut last_dpi_scale: f64 = monitor.monitor_dpi_scale(init_cursor.0, init_cursor.1);
                let mut last_logical_size: u16 = 0;
                let mut preview_until: u64 = 0;

                loop {
                    let now = Instant::now();
                    let t = now.duration_since(start).as_millis() as u64;
                    let dt = now.duration_since(prev_instant).as_secs_f64();
                    prev_instant = now;

                    let Some(win) = app_handle.get_webview_window("pet") else {
                        break;
                    };
                    if smoke && t >= 8000 {
                        app_handle.exit(if receipt.load(Ordering::Relaxed) { 0 } else { 2 });
                        break;
                    }

                    let Ok(mut s) = state.lock().map(|v| v.clone()) else {
                        break;
                    };
                    let mut active_toy = InteractiveToy::from_name(&s.active_toy);

                    let mut forced_sound = false;
                    let mut forced_sound_action: Option<Action> = None;
                    if let Ok(mut slot) = cmd.lock() {
                        if let Some((action, persistent)) = slot.take() {
                            follower.force_play(action, persistent);
                            let grace_ms = PREVIEW_GRACE_MS.max(action.duration().saturating_add(250));
                            preview_until = t.saturating_add(grace_ms);
                            forced_sound = true;
                            forced_sound_action = Some(action);
                        }
                    }

                    let in_preview = t < preview_until;
                    let focus_mode = s.quiet;
                    let mut left_clicks = 0u8;
                    let mut right_clicks = 0u8;
                    let mut mid_clicks = 0u8;
                    let mut scroll_delta = 0.0f64;
                    let mut volume_changed: Option<f32> = None;
                    let mut busy = false;
                    let mut fullscreen = false;
                    let mut typing_ghost = false;

                    if !smoke && monitor.is_supported() {
                        if let Some((cx, cy)) = monitor.take_cursor() {
                            live_cursor = (cx, cy);
                            let status = monitor.poll_status(cx, cy);
                            fullscreen = status.fullscreen;
                            busy = status.loading_cursor;
                            typing_ghost = status.typing_ghost;
                            if let Some(vol) = status.volume {
                                if !s.quiet && !in_preview {
                                    if let Some(prev) = last_volume {
                                        if (vol - prev).abs() >= VOLUME_CHANGE_THRESHOLD {
                                            volume_changed = Some(vol);
                                        }
                                    }
                                }
                                last_volume = Some(vol);
                            }
                            if !s.park && !s.quiet && active_toy == InteractiveToy::None {
                                last_cursor = (cx, cy);
                            }
                        }

                        let events = monitor.drain_events();
                        if !s.quiet && !in_preview {
                            for ev in events {
                                match ev {
                                    InputEvent::ButtonDown(0) => {
                                        left_held = true;
                                        left_down_at = Some(now);
                                        left_down_pos = live_cursor;
                                        left_drag_moved = false;
                                        if active_toy == InteractiveToy::None && !toy_menu_open {
                                            let ctx = monitor
                                                .inspect_pointer_context(last_cursor.0, last_cursor.1);
                                            left_clicks = left_clicks.saturating_add(1);
                                            file_drag_latched = ctx.file_surface
                                                || ctx.shell_drag_active
                                                || ole_dragging;
                                            ibeam_latched = ctx.ibeam_cursor;
                                        }
                                    }
                                    InputEvent::ButtonUp(0) => {
                                        if active_toy == InteractiveToy::None && !toy_menu_open {
                                            let held_long = left_down_at.is_some_and(|t0| {
                                                now.duration_since(t0)
                                                    >= Duration::from_millis(IN_APP_HOLD_GHOST_MS)
                                            });
                                            if (ibeam_latched || left_drag_moved || held_long)
                                                && !(file_drag_latched
                                                    || window_dragging
                                                    || ole_dragging)
                                            {
                                                selection_ghost_until = Some(
                                                    now + Duration::from_millis(
                                                        SELECTION_GHOST_GRACE_MS,
                                                    ),
                                                );
                                            }
                                        }
                                        left_held = false;
                                        left_down_at = None;
                                        left_drag_moved = false;
                                        file_drag_latched = false;
                                        ibeam_latched = false;
                                        ole_dragging = false;
                                    }
                                    InputEvent::ButtonDown(1) => {
                                        right_held = true;
                                        right_down_at = Some(now);
                                    }
                                    InputEvent::ButtonUp(1) => {
                                        right_held = false;
                                        if toy_menu_open {
                                            toy_menu_open = false;
                                            wheel_accum = 0;
                                            toy_toast = toy_toast_label(active_toy).into();
                                            toy_toast_until = t.saturating_add(1000);
                                        } else if right_down_at.take().is_some() {
                                            right_clicks = right_clicks.saturating_add(1);
                                        }
                                        right_down_at = None;
                                    }
                                    InputEvent::ButtonDown(2) => {
                                        mid_held = true;
                                        mid_clicks = mid_clicks.saturating_add(1);
                                    }
                                    InputEvent::ButtonUp(2) => mid_held = false,
                                    InputEvent::ButtonDown(_) | InputEvent::ButtonUp(_) => {}
                                    InputEvent::Wheel(delta) => {
                                        if right_held {
                                            toy_menu_open = true;
                                            wheel_accum += if delta == 0 { 120 } else { delta };
                                            let mut cycled = false;
                                            while wheel_accum.abs() >= 120 {
                                                let dir = if wheel_accum > 0 { 1 } else { -1 };
                                                active_toy = active_toy.cycle(dir);
                                                wheel_accum -= dir * 120;
                                                cycled = true;
                                            }
                                            if cycled {
                                                s.active_toy = active_toy.as_str().into();
                                                let _ = apply_settings(
                                                    &app_handle,
                                                    &app_state_loop,
                                                    s.clone(),
                                                );
                                            }
                                        } else if active_toy == InteractiveToy::None {
                                            scroll_delta += if delta == 0 {
                                                1.0
                                            } else {
                                                (delta as f64 / 120.0).clamp(-4.0, 4.0)
                                            };
                                        }
                                    }
                                    InputEvent::WindowDrag(dragging) => {
                                        window_dragging = dragging;
                                    }
                                    InputEvent::OleDrag(dragging) => {
                                        ole_dragging = dragging;
                                    }
                                }
                            }
                        } else if toy_menu_open {
                            toy_menu_open = false;
                            wheel_accum = 0;
                        }

                        if right_held
                            && !toy_menu_open
                            && !s.quiet
                            && !in_preview
                            && right_down_at.is_some_and(|t0| {
                                now.duration_since(t0) >= Duration::from_millis(RIGHT_HOLD_MENU_MS)
                            })
                        {
                            toy_menu_open = true;
                            wheel_accum = 0;
                        }

                        if left_held && !s.quiet && !in_preview && active_toy == InteractiveToy::None && !toy_menu_open {
                            let moved_px = ((last_cursor.0 - left_down_pos.0) as f64)
                                .hypot((last_cursor.1 - left_down_pos.1) as f64);
                            if moved_px >= SELECT_DRAG_PX {
                                left_drag_moved = true;
                            }
                            if !file_drag_latched && !window_dragging {
                                let ctx = monitor
                                    .inspect_pointer_context(last_cursor.0, last_cursor.1);
                                if ole_dragging || ctx.shell_drag_active {
                                    file_drag_latched = true;
                                    ibeam_latched = false;
                                } else if ctx.ibeam_cursor {
                                    ibeam_latched = true;
                                }
                            }
                        }
                    }

                    let panel_info: Option<(isize, [i32; 4])> = if !smoke {
                        app_handle.get_webview_window("panel").and_then(|panel| {
                            if !panel.is_visible().unwrap_or(false) {
                                return None;
                            }
                            #[cfg(windows)]
                            {
                                let h = panel.hwnd().ok()?.0 as isize;
                                let r = monitor.window_rect_by_hwnd(h)?;
                                Some((h, r))
                            }
                            #[cfg(not(windows))]
                            {
                                let pos = panel.outer_position().ok()?;
                                let sz = panel.outer_size().ok()?;
                                Some((
                                    0,
                                    [
                                        pos.x,
                                        pos.y,
                                        pos.x + sz.width as i32,
                                        pos.y + sz.height as i32,
                                    ],
                                ))
                            }
                        })
                    } else {
                        None
                    };
                    let cursor_in_panel = !smoke
                        && !focus_mode
                        && !s.park
                        && !fish_in_progress
                        && !(active_toy != InteractiveToy::None && left_held)
                        && panel_info.is_some_and(|(phwnd, r)| {
                            let inside = live_cursor.0 >= r[0] - 2
                                && live_cursor.0 <= r[2] + 2
                                && live_cursor.1 >= r[1] - 2
                                && live_cursor.1 <= r[3] + 2;
                            inside && monitor.is_hwnd_at_point(phwnd, live_cursor.0, live_cursor.1)
                        });

                    if forced_sound && cursor_in_panel && !focus_mode && s.volume > 0 {
                        if let Some(act) = forced_sound_action {
                            sound.play(act.name(), t, s.volume, s.quiet, true);
                        }
                    }

                    let toy_active_now = active_toy != InteractiveToy::None || toy_menu_open;
                    let toy_hold_ms = 140;
                    let toy_left_held = !focus_mode
                        && !in_preview
                        && !cursor_in_panel
                        && !toy_menu_open
                        && active_toy != InteractiveToy::None
                        && left_held
                        && left_down_at.is_some_and(|t0| {
                            now.duration_since(t0) >= Duration::from_millis(toy_hold_ms)
                        });
                    if cursor_in_panel && toy_menu_open {
                        toy_menu_open = false;
                        wheel_accum = 0;
                    }
                    let toy_toast_now = if t < toy_toast_until {
                        toy_toast.clone()
                    } else {
                        String::new()
                    };

                    let is_real_drag = window_dragging || file_drag_latched || ole_dragging;
                    let held_long = left_down_at.is_some_and(|t0| {
                        now.duration_since(t0) >= Duration::from_millis(IN_APP_HOLD_GHOST_MS)
                    });
                    let in_app_select_or_hold =
                        left_held && !is_real_drag && (ibeam_latched || left_drag_moved || held_long);
                    let grace_ghost =
                        selection_ghost_until.is_some_and(|until| now < until) && !is_real_drag;
                    let selection_ghost =
                        !cursor_in_panel && !toy_active_now && (in_app_select_or_hold || grace_ghost);

                    let display_changed = monitor.take_display_changed();
                    let cur_dpi = monitor.monitor_dpi_scale(live_cursor.0, live_cursor.1);
                    if display_changed || (cur_dpi - last_dpi_scale).abs() > 0.01 || last_logical_size != s.size {
                        last_dpi_scale = cur_dpi;
                        last_logical_size = s.size;
                        last_win_pos = None;
                        focus_last_pos = None;
                        let phys_pet = ((s.size as f64) * cur_dpi).round().max(32.0) as i32;
                        if !monitor.resize_hwnd_physical(self_hwnd, phys_pet, phys_pet) {
                            let _ = win.set_size(LogicalSize::new(s.size as f64, s.size as f64));
                        }
                        if toy_hwnd != 0 {
                            let phys_toy = ((TOY_WIN_PX as f64) * cur_dpi).round().max(32.0) as i32;
                            let _ = monitor.resize_hwnd_physical(toy_hwnd, phys_toy, phys_toy);
                        }
                        if display_changed && shown {
                            monitor.ensure_overlay_visible(true);
                        }
                    }

                    let (w, h) = monitor
                        .window_size()
                        .unwrap_or_else(|| {
                            let sz = win
                                .outer_size()
                                .unwrap_or(tauri::PhysicalSize::new(128, 128));
                            (sz.width as i32, sz.height as i32)
                        });
                    let canvas_px = w.min(h).max(1) as f64;
                    let park_margin = ((PARK_MARGIN_PX as f64) * cur_dpi).round() as i32;
                    let out = follower.step(
                        dt,
                        PointerInput {
                            x: if focus_mode || cursor_in_panel || active_toy != InteractiveToy::None {
                                live_cursor.0 as f64
                            } else {
                                last_cursor.0 as f64
                            },
                            y: if focus_mode || cursor_in_panel || active_toy != InteractiveToy::None {
                                live_cursor.1 as f64
                            } else {
                                last_cursor.1 as f64
                            },
                            left_held: if in_preview || focus_mode || cursor_in_panel || toy_active_now { false } else { left_held },
                            right_held: if in_preview || focus_mode || cursor_in_panel || toy_active_now { false } else { right_held },
                            mid_held: if in_preview || focus_mode || cursor_in_panel || toy_active_now { false } else { mid_held },
                            left_clicks: if in_preview || focus_mode || cursor_in_panel || toy_active_now { 0 } else { left_clicks },
                            right_clicks: if in_preview || focus_mode || cursor_in_panel || toy_active_now { 0 } else { right_clicks },
                            mid_clicks: if in_preview || focus_mode || cursor_in_panel || toy_active_now { 0 } else { mid_clicks },
                            scroll_delta: if in_preview || focus_mode || cursor_in_panel || toy_active_now { 0.0 } else { scroll_delta },
                            volume_changed: if focus_mode || cursor_in_panel { None } else { volume_changed },
                            busy: if in_preview || focus_mode || cursor_in_panel { false } else { busy },
                            window_dragging: if in_preview || focus_mode || cursor_in_panel || toy_active_now { false } else { window_dragging },
                            canvas_px,
                            park: s.park,
                            suppress_drag: if in_preview || focus_mode || cursor_in_panel || toy_active_now {
                                false
                            } else {
                                s.typing_ghost_enabled && in_app_select_or_hold
                            },
                            focus_sleep: focus_mode,
                            panel_peek: !focus_mode && cursor_in_panel,
                            idle_scale: s.idle_scale(),
                            follow_scale: s.follow_scale(),
                            active_toy,
                            toy_left_held,
                            toy_menu_open: !focus_mode && !cursor_in_panel && toy_menu_open,
                        },
                    );

                    let should_show = !smoke
                        && s.visible
                        && (focus_mode || !fullscreen)
                        && can_click_through
                        && monitor.is_supported();
                    if should_show != shown {
                        if should_show {
                            let _ = win.show();
                            monitor.ensure_overlay_visible(true);
                            last_z_guard = now;
                        } else {
                            let _ = win.hide();
                            sound.stop();
                        }
                        shown = should_show;
                    } else if should_show && now.duration_since(last_z_guard) >= Duration::from_millis(500) {
                        monitor.ensure_overlay_visible(false);
                        last_z_guard = now;
                    }

                    if s.quiet || s.volume == 0 {
                        sound.stop();
                    }
                    if !smoke && should_show && !s.quiet {
                        if let Some(cue) = out.sound_cue {
                            if forced_sound || s.sound_enabled_for(cue) {
                                let force = forced_sound || cue == Action::Meow;
                                sound.play(cue.name(), t, s.volume, s.quiet, force);
                            }
                        }
                    }

                    if should_show {
                        let mut px = out.x.round() as i32 - w / 2;
                        let mut py = out.y.round() as i32 - h / 2;

                        if focus_mode {
                            let (desired_hwnd, desired_pos) =
                                if let Some((fh, r, zoomed)) = monitor.foreground_perch_target() {
                                    if let Some((mon_r, _work_r)) =
                                        monitor.monitor_bounds((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
                                    {
                                        let margin_side = (24.0 * cur_dpi).round() as i32;
                                        let margin_right = (150.0 * cur_dpi).round() as i32;
                                        let margin_top_fs = (180.0 * cur_dpi).round() as i32;
                                        let min_w = (80.0 * cur_dpi).round() as i32;
                                        let probe_y = (10.0 * cur_dpi).round() as i32;
                                        let anchor_x = (r[2] - w - margin_right)
                                            .clamp(r[0] + margin_side, (r[2] - w - margin_side).max(r[0] + margin_side))
                                            .clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0]));
                                        let has_headroom = !zoomed
                                            && !fullscreen
                                            && r[1] - mon_r[1] >= (h as f32 * 0.48) as i32
                                            && (r[2] - r[0]) >= w + min_w;
                                        let unobstructed = has_headroom
                                            && monitor.is_hwnd_at_point(
                                                fh,
                                                anchor_x + w / 2,
                                                r[1] + probe_y,
                                            );
                                        if unobstructed {
                                            (fh, (anchor_x, r[1] - (h as f32 * 0.76).round() as i32))
                                        } else {
                                            // Fullscreen, maximized, or flush with top: perch cleanly along the monitor top edge.
                                            (
                                                0,
                                                (
                                                    (mon_r[2] - w - margin_top_fs).clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0])),
                                                    mon_r[1] - (h as f32 * 0.24).round() as i32,
                                                ),
                                            )
                                        }
                                    } else {
                                        (0, (px, py))
                                    }
                                } else if let Some((mon_r, _work_r)) =
                                    monitor.monitor_bounds(live_cursor.0, live_cursor.1)
                                {
                                    let margin_top_fs = (180.0 * cur_dpi).round() as i32;
                                    (
                                        0,
                                        (
                                            (mon_r[2] - w - margin_top_fs).clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0])),
                                            mon_r[1] - (h as f32 * 0.24).round() as i32,
                                        ),
                                    )
                                } else {
                                    (0, (px, py))
                                };

                            let settled_pos = if focus_last_pos.is_none()
                                || desired_hwnd == focus_active_hwnd
                            {
                                focus_active_hwnd = desired_hwnd;
                                focus_candidate_since = None;
                                desired_pos
                            } else {
                                let wait_ms = if desired_hwnd == 0 { 450 } else { 180 };
                                if focus_candidate_hwnd != desired_hwnd {
                                    focus_candidate_hwnd = desired_hwnd;
                                    focus_candidate_since = Some(now);
                                }
                                let ready = focus_candidate_since.is_some_and(|t0| {
                                    now.duration_since(t0) >= Duration::from_millis(wait_ms)
                                });
                                if ready {
                                    focus_active_hwnd = desired_hwnd;
                                    focus_candidate_since = None;
                                    desired_pos
                                } else {
                                    focus_last_pos.unwrap_or(desired_pos)
                                }
                            };
                            px = settled_pos.0;
                            py = settled_pos.1;
                            focus_last_pos = Some((px, py));
                            follower.set_anchor_pos((px + w / 2) as f64, (py + h / 2) as f64);
                        } else if cursor_in_panel {
                            focus_last_pos = None;
                            focus_candidate_since = None;
                            if let Some((phwnd, pr)) = panel_info {
                                if let Some((mon_r, work_r)) =
                                    monitor.monitor_bounds((pr[0] + pr[2]) / 2, (pr[1] + pr[3]) / 2)
                                {
                                    let anchor_x =
                                        pr[0] + ((pr[2] - pr[0]) as f32 * 0.24) as i32;
                                    let clamped_x = (anchor_x - w / 2)
                                        .clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0]));
                                    let has_headroom =
                                        pr[1] - mon_r[1] >= (h as f32 * 0.45) as i32;
                                    let probe_y = (10.0 * cur_dpi).round() as i32;
                                    let top_clear = has_headroom
                                        && monitor.is_hwnd_at_point(phwnd, anchor_x, pr[1] + probe_y);
                                    if top_clear {
                                        px = clamped_x;
                                        py = pr[1] - (h as f32 * 0.74).round() as i32;
                                    } else {
                                        px = work_r[2] - w - park_margin;
                                        py = work_r[3] - (h as f32 * 0.76).round() as i32;
                                    }
                                    follower.set_anchor_pos((px + w / 2) as f64, (py + h / 2) as f64);
                                }
                            }
                        } else if let Some((mon_r, work_r)) = monitor.monitor_bounds(
                            if active_toy != InteractiveToy::None { live_cursor.0 } else { last_cursor.0 },
                            if active_toy != InteractiveToy::None { live_cursor.1 } else { last_cursor.1 },
                        ) {
                            focus_last_pos = None;
                            focus_candidate_since = None;
                            if s.park {
                                px = work_r[2] - w - park_margin;
                                py = work_r[3] - h - park_margin;
                            } else {
                                px = px.clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0]));
                                py = py.clamp(mon_r[1], (mon_r[3] - h).max(mon_r[1]));
                            }
                        } else if let Ok(Some(mon)) =
                            win.monitor_from_point(last_cursor.0 as f64, last_cursor.1 as f64)
                        {
                            focus_last_pos = None;
                            focus_candidate_since = None;
                            if s.park {
                                let wa = mon.work_area();
                                px = wa.position.x + wa.size.width as i32 - w - park_margin;
                                py = wa.position.y + wa.size.height as i32 - h - park_margin;
                            } else {
                                let top = mon.position();
                                let sz = mon.size();
                                let right = top.x + sz.width as i32;
                                let bottom = top.y + sz.height as i32;
                                px = px.clamp(top.x, (right - w).max(top.x));
                                py = py.clamp(top.y, (bottom - h).max(top.y));
                            }
                        }

                        if last_win_pos != Some((px, py)) {
                            if !monitor.move_window_fast(px, py) {
                                let _ = win.set_position(PhysicalPosition::new(px, py));
                            }
                            last_win_pos = Some((px, py));
                        }
                    }

                    let opacity = if !focus_mode
                        && !cursor_in_panel
                        && !toy_active_now
                        && s.typing_ghost_enabled
                        && !in_preview
                        && out.action != Action::Meow
                    {
                        if selection_ghost {
                            0.22f32
                        } else if typing_ghost {
                            0.25f32
                        } else {
                            1.0f32
                        }
                    } else {
                        1.0f32
                    };
                    // Update floating click-through toy overlay window (laser dot / dropped dried fish).
                    fish_in_progress = out.prop_kind == InteractiveToy::Fish
                        || (active_toy == InteractiveToy::Fish && out.action == Action::Feed);
                    if !smoke {
                        let toy_visible = should_show && out.prop_kind != InteractiveToy::None;
                        let toy_kind_str = out.prop_kind.as_str().to_string();
                        let toy_color_str = if s.laser_dot == "none" {
                            "red".to_string()
                        } else {
                            s.laser_dot.clone()
                        };
                        if let Some(tw) = app_handle.get_webview_window("toy") {
                            let tsz = tw
                                .outer_size()
                                .map(|sz| (sz.width as i32, sz.height as i32))
                                .unwrap_or((TOY_WIN_PX, TOY_WIN_PX));
                            let tx = out.prop_x.round() as i32 - tsz.0 / 2;
                            let ty = out.prop_y.round() as i32 - tsz.1 / 2;
                            if toy_visible && (toy_visible != toy_shown || last_toy_pos != Some((tx, ty))) {
                                if !monitor.move_hwnd_fast(toy_hwnd, tx, ty) {
                                    let _ = tw.set_position(PhysicalPosition::new(tx, ty));
                                }
                                last_toy_pos = Some((tx, ty));
                            } else if !toy_visible {
                                last_toy_pos = None;
                            }
                            if toy_visible != toy_shown {
                                if toy_visible {
                                    let _ = tw.show();
                                    if toy_hwnd != 0 {
                                        monitor.ensure_hwnd_topmost(toy_hwnd);
                                    }
                                    monitor.ensure_overlay_visible(true);
                                } else {
                                    let _ = tw.hide();
                                }
                                toy_shown = toy_visible;
                            }
                            let ready_just_fired = toy_ready.swap(false, Ordering::Relaxed);
                            let heartbeat_due =
                                toy_visible && now.duration_since(last_toy_emit) >= Duration::from_millis(100);
                            let toy_changed = toy_visible != prev_toy_visible
                                || toy_kind_str != prev_toy_kind
                                || toy_color_str != prev_toy_color
                                || (out.prop_eat_progress - prev_toy_eat).abs() >= 0.02
                                || ready_just_fired
                                || heartbeat_due;
                            if toy_changed {
                                last_toy_emit = now;
                                prev_toy_visible = toy_visible;
                                prev_toy_kind = toy_kind_str.clone();
                                prev_toy_color = toy_color_str.clone();
                                prev_toy_eat = out.prop_eat_progress;
                                let _ = tw.emit(
                                    "toy-frame",
                                    ToyFrame {
                                        kind: toy_kind_str,
                                        color: toy_color_str,
                                        eat_progress: out.prop_eat_progress,
                                        visible: toy_visible,
                                    },
                                );
                            }
                        }
                    }

                    let visible_now = s.visible && (focus_mode || !fullscreen);
                    let (cur_cx, cur_cy) = last_win_pos.map_or((out.x as f32, out.y as f32), |(lx, ly)| {
                        (lx as f32 + w as f32 * 0.5, ly as f32 + h as f32 * 0.5)
                    });
                    let cursor_dx = ((live_cursor.0 as f32 - cur_cx) / (w.max(1) as f32 * 0.5)).clamp(-1.4, 1.4);
                    let cursor_dy = ((live_cursor.1 as f32 - cur_cy) / (h.max(1) as f32 * 0.5)).clamp(-1.4, 1.4);
                    let laser_on = false;
                    let gaze_moving = (out.eye_look_x - prev_eye_x).abs() >= 0.012
                        || (out.eye_look_y - prev_eye_y).abs() >= 0.012
                        || (out.head_yaw - prev_head_yaw).abs() >= 0.012;
                    let stationary = matches!(
                        out.action,
                        Action::Idle | Action::Sit | Action::Lie | Action::Sleep
                    ) && !gaze_moving;
                    let active_toy_str = active_toy.as_str().to_string();
                    let settings_changed = prev_settings.as_ref() != Some(&s);
                    let state_changed = settings_changed
                        || visible_now != prev_visible
                        || out.action != prev_action
                        || out.direction != prev_dir
                        || active_toy_str != prev_active_toy
                        || toy_menu_open != prev_toy_menu_open
                        || toy_toast_now != prev_toy_toast
                        || (opacity - prev_opacity).abs() > 0.01
                        || (out.gait - prev_gait).abs() >= 0.05
                        || (out.heading - prev_heading).abs() >= 0.012
                        || gaze_moving
                        || (laser_on
                            && ((cursor_dx - prev_cursor_dx).abs() >= 0.03
                                || (cursor_dy - prev_cursor_dy).abs() >= 0.03))
                        || (out.phase - prev_phase).abs() >= if stationary { 0.025 } else { 0.004 }
                        || out.phase < prev_phase;

                    let urgent_emit = settings_changed
                        || visible_now != prev_visible
                        || out.action != prev_action
                        || active_toy_str != prev_active_toy
                        || toy_menu_open != prev_toy_menu_open
                        || toy_toast_now != prev_toy_toast
                        || (opacity - prev_opacity).abs() > 0.01;
                    let emit_due = urgent_emit || now.duration_since(last_emit) >= Duration::from_millis(12);
                    if (state_changed && emit_due) || smoke {
                        last_emit = now;
                        prev_settings = Some(s.clone());
                        prev_action = out.action;
                        prev_active_toy = active_toy_str.clone();
                        prev_toy_menu_open = toy_menu_open;
                        prev_toy_toast = toy_toast_now.clone();
                        prev_heading = out.heading;
                        prev_head_yaw = out.head_yaw;
                        prev_eye_x = out.eye_look_x;
                        prev_eye_y = out.eye_look_y;
                        prev_cursor_dx = cursor_dx;
                        prev_cursor_dy = cursor_dy;
                        prev_dir = out.direction;
                        prev_opacity = opacity;
                        prev_visible = visible_now;
                        prev_phase = out.phase;
                        prev_gait = out.gait;

                        let _ = app_handle.emit(
                            "pet-frame",
                            PetFrame {
                                action: out.action.name().into(),
                                direction: out.direction,
                                heading: out.heading,
                                head_yaw: out.head_yaw,
                                eye_look_x: out.eye_look_x,
                                eye_look_y: out.eye_look_y,
                                cursor_dx,
                                cursor_dy,
                                phase: out.phase,
                                gait: out.gait,
                                roll_dir: out.roll_dir,
                                loudness: out.loudness,
                                coat: s.coat,
                                expr: s.expr,
                                eye_color: s.eye_color,
                                glow_rim: s.glow_rim,
                                laser_dot: "none".into(),
                                active_toy: active_toy_str,
                                toy_menu_open,
                                toy_toast: toy_toast_now,
                                visible: visible_now,
                                opacity,
                                hat: s.hat,
                                glasses: s.glasses,
                                neck: s.neck,
                                clothes: s.clothes,
                                socks: s.socks,
                                drag: out.drag,
                                park: s.park,
                            },
                        );
                    }

                    let sleep_ms = if !should_show && !smoke {
                        120
                    } else if stationary
                        && !toy_active_now
                        && !in_preview
                        && !left_held
                        && !right_held
                        && !state_changed
                    {
                        32
                    } else {
                        FRAME_INTERVAL_MS as u32
                    };
                    monitor.sleep_frame(sleep_ms);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("desktop runtime failed");
}
