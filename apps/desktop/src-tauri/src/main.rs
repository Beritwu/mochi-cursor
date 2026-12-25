#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod platform;

use audio::SoundPlayer;
use mochi_core::{mirror, frame_key, Action, PointerInput, SmoothFollower};
use platform::{InputEvent, PlatformMonitor};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Listener, LogicalSize, Manager, PhysicalPosition};

const VOLUME_CHANGE_THRESHOLD: f32 = 0.008;
const FRAME_INTERVAL_MS: u64 = 12;
const PARK_MARGIN_PX: i32 = 12;

#[derive(Clone, PartialEq)]
struct Settings {
    visible: bool,
    quiet: bool,
    park: bool,
    typing_ghost_enabled: bool,
    mode: String,
    coat: String,
    hat: String,
    neck: String,
    volume: u8,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PetFrame {
    action: String,
    direction: u8,
    heading: f32,
    frame: String,
    mirror: bool,
    phase: f64,
    gait: f32,
    roll_dir: f32,
    loudness: f32,
    mode: String,
    coat: String,
    visible: bool,
    opacity: f32,
    hat: String,
    neck: String,
    drag: bool,
    park: bool,
}

fn main() {
    let settings = Arc::new(Mutex::new(Settings {
        visible: true,
        quiet: false,
        park: false,
        typing_ghost_enabled: true,
        mode: "sdf".into(),
        coat: "black".into(),
        hat: "none".into(),
        neck: "none".into(),
        volume: 85,
    }));
    let pending_action: Arc<Mutex<Option<(Action, bool)>>> = Arc::new(Mutex::new(None));

    tauri::Builder::default()
        .setup(move |app| {
            let win = app.get_webview_window("pet").ok_or("missing pet window")?;
            let can_click_through = win.set_ignore_cursor_events(true).is_ok();
            let _ = win.set_focusable(false);
            #[cfg(windows)]
            let self_hwnd = win.hwnd().map(|h| h.0 as isize).unwrap_or(0);
            #[cfg(not(windows))]
            let self_hwnd = 0isize;

            let toggle = MenuItem::with_id(app, "toggle", "Show / Hide", true, None::<&str>)?;
            let park = MenuItem::with_id(
                app,
                "park",
                "Follow cursor / Pin to corner",
                true,
                None::<&str>,
            )?;
            let quiet =
                MenuItem::with_id(app, "quiet", "Do Not Disturb (on/off)", true, None::<&str>)?;
            let ghost =
                MenuItem::with_id(app, "ghost", "Typing ghost (on/off)", true, None::<&str>)?;

            let mode_sdf = MenuItem::with_id(
                app,
                "mode-sdf",
                "3D SDF Smooth (Default)",
                true,
                None::<&str>,
            )?;
            let mode_rig = MenuItem::with_id(
                app,
                "mode-rig2d",
                "Layered 2D (OpenBone)",
                true,
                None::<&str>,
            )?;
            let mode_sprite = MenuItem::with_id(
                app,
                "mode-2d",
                "Original Sprites (2D)",
                true,
                None::<&str>,
            )?;
            let mode_menu = Submenu::with_items(
                app,
                "Renderer",
                true,
                &[&mode_sdf, &mode_rig, &mode_sprite],
            )?;

            let coat_black = MenuItem::with_id(app, "coat-black", "Black cat", true, None::<&str>)?;
            let coat_orange =
                MenuItem::with_id(app, "coat-orange", "Orange tabby", true, None::<&str>)?;
            let coat_tux = MenuItem::with_id(app, "coat-tuxedo", "Tuxedo", true, None::<&str>)?;
            let coat_white = MenuItem::with_id(app, "coat-white", "Snow white", true, None::<&str>)?;
            let coat_calico = MenuItem::with_id(app, "coat-calico", "Calico", true, None::<&str>)?;
            let coat_menu = Submenu::with_items(
                app,
                "Coat",
                true,
                &[&coat_black, &coat_orange, &coat_tux, &coat_white, &coat_calico],
            )?;

            let outfit_a =
                MenuItem::with_id(app, "outfit-a", "Outfit A (Beret + Bowtie)", true, None::<&str>)?;
            let outfit_b = MenuItem::with_id(
                app,
                "outfit-b",
                "Outfit B (Glasses + Scarf)",
                true,
                None::<&str>,
            )?;
            let outfit_none =
                MenuItem::with_id(app, "outfit-none", "No accessories", true, None::<&str>)?;
            let hat = MenuItem::with_id(app, "hat", "Cycle headwear", true, None::<&str>)?;
            let neck = MenuItem::with_id(app, "neck", "Cycle neckwear", true, None::<&str>)?;
            let outfits_menu = Submenu::with_items(
                app,
                "Outfits",
                true,
                &[&outfit_a, &outfit_b, &outfit_none, &hat, &neck],
            )?;

            let size96 = MenuItem::with_id(app, "size96", "96 px", true, None::<&str>)?;
            let size128 = MenuItem::with_id(app, "size128", "128 px", true, None::<&str>)?;
            let size160 = MenuItem::with_id(app, "size160", "160 px", true, None::<&str>)?;
            let size_menu =
                Submenu::with_items(app, "Pet size", true, &[&size96, &size128, &size160])?;

            let vol0 = MenuItem::with_id(app, "vol0", "Mute (0%)", true, None::<&str>)?;
            let vol25 = MenuItem::with_id(app, "vol25", "25%", true, None::<&str>)?;
            let vol50 = MenuItem::with_id(app, "vol50", "50%", true, None::<&str>)?;
            let vol85 = MenuItem::with_id(app, "vol85", "85%", true, None::<&str>)?;
            let vol100 = MenuItem::with_id(app, "vol100", "100%", true, None::<&str>)?;
            let vol_menu = Submenu::with_items(
                app,
                "Sound volume",
                true,
                &[&vol0, &vol25, &vol50, &vol85, &vol100],
            )?;

            let preview_meow = MenuItem::with_id(app, "preview-meow", "Meow", true, None::<&str>)?;
            let preview_roll =
                MenuItem::with_id(app, "preview-roll", "Roll (Scroll)", true, None::<&str>)?;
            let preview_fall =
                MenuItem::with_id(app, "preview-fall", "Fall (Dizzy)", true, None::<&str>)?;
            let preview_purr =
                MenuItem::with_id(app, "preview-purr", "Purr (Hearts)", true, None::<&str>)?;
            let preview_load =
                MenuItem::with_id(app, "preview-load", "Load (Spinner)", true, None::<&str>)?;
            let preview_sleep =
                MenuItem::with_id(app, "preview-sleep", "Sleep", true, None::<&str>)?;
            let preview_menu = Submenu::with_items(
                app,
                "Preview action",
                true,
                &[
                    &preview_meow,
                    &preview_roll,
                    &preview_fall,
                    &preview_purr,
                    &preview_load,
                    &preview_sleep,
                ],
            )?;

            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &toggle,
                    &park,
                    &quiet,
                    &ghost,
                    &sep1,
                    &mode_menu,
                    &coat_menu,
                    &outfits_menu,
                    &size_menu,
                    &vol_menu,
                    &preview_menu,
                    &sep2,
                    &quit,
                ],
            )?;

            let state = settings.clone();
            let cmd = pending_action.clone();
            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Mochi Cursor")
                .on_menu_event(move |app, e| {
                    let id = e.id().as_ref();
                    if id == "quit" {
                        app.exit(0);
                        return;
                    }
                    if let Some(size) = match id {
                        "size96" => Some(96.0),
                        "size128" => Some(128.0),
                        "size160" => Some(160.0),
                        _ => None,
                    } {
                        if let Some(w) = app.get_webview_window("pet") {
                            let _ = w.set_size(LogicalSize::new(size, size));
                        }
                        return;
                    }
                    if let Some(action) = match id {
                        "preview-meow" => Some((Action::Meow, false)),
                        "preview-roll" => Some((Action::Roll, false)),
                        "preview-fall" => Some((Action::Fall, false)),
                        "preview-purr" => Some((Action::Purr, false)),
                        "preview-load" => Some((Action::Load, false)),
                        "preview-sleep" => Some((Action::Sleep, true)),
                        _ => None,
                    } {
                        if let Ok(mut slot) = cmd.lock() {
                            *slot = Some(action);
                        }
                        return;
                    }
                    if let Ok(mut s) = state.lock() {
                        match id {
                            "toggle" => s.visible = !s.visible,
                            "park" => s.park = !s.park,
                            "quiet" => s.quiet = !s.quiet,
                            "ghost" => s.typing_ghost_enabled = !s.typing_ghost_enabled,
                            "mode-sdf" => s.mode = "sdf".into(),
                            "mode-rig2d" => {
                                s.mode = "rig2d".into();
                                s.coat = "black".into();
                            }
                            "mode-2d" => {
                                s.mode = "2d".into();
                                if !matches!(s.coat.as_str(), "black" | "orange") {
                                    s.coat = "black".into();
                                }
                            }
                            "coat-black" => s.coat = "black".into(),
                            "coat-orange" => {
                                s.coat = "orange".into();
                                if s.mode == "rig2d" {
                                    s.mode = "sdf".into();
                                }
                            }
                            "coat-tuxedo" => {
                                s.coat = "tuxedo".into();
                                s.mode = "sdf".into();
                            }
                            "coat-white" => {
                                s.coat = "white".into();
                                s.mode = "sdf".into();
                            }
                            "coat-calico" => {
                                s.coat = "calico".into();
                                s.mode = "sdf".into();
                            }
                            "outfit-a" => {
                                if s.mode == "2d" {
                                    s.mode = "sdf".into();
                                }
                                s.hat = "a".into();
                                s.neck = "a".into();
                            }
                            "outfit-b" => {
                                if s.mode == "2d" {
                                    s.mode = "sdf".into();
                                }
                                s.hat = "b".into();
                                s.neck = "b".into();
                            }
                            "outfit-none" => {
                                s.hat = "none".into();
                                s.neck = "none".into();
                            }
                            "hat" => {
                                if s.mode == "2d" {
                                    s.mode = "sdf".into();
                                }
                                s.hat = match s.hat.as_str() {
                                    "none" => "a",
                                    "a" => "b",
                                    _ => "none",
                                }
                                .into();
                            }
                            "neck" => {
                                if s.mode == "2d" {
                                    s.mode = "sdf".into();
                                }
                                s.neck = match s.neck.as_str() {
                                    "none" => "a",
                                    "a" => "b",
                                    _ => "none",
                                }
                                .into();
                            }
                            "vol0" => s.volume = 0,
                            "vol25" => s.volume = 25,
                            "vol50" => s.volume = 50,
                            "vol85" => s.volume = 85,
                            "vol100" => s.volume = 100,
                            _ => {}
                        }
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            let app_handle = app.handle().clone();
            let state = settings.clone();
            let cmd = pending_action.clone();
            let smoke = std::env::args().any(|a| a == "--smoke");
            let receipt = Arc::new(AtomicBool::new(false));
            let mark = receipt.clone();
            app_handle.listen("pet-ready", move |e| {
                let painted = serde_json::from_str::<serde_json::Value>(e.payload())
                    .ok()
                    .and_then(|v| {
                        let r = v.get("renderer").and_then(|s| s.as_str());
                        if matches!(r, Some("sdf") | Some("openbone")) {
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
                let mut sound = SoundPlayer::new();
                let start = Instant::now();
                let mut prev_instant = start;
                let init_cursor = monitor.take_cursor().unwrap_or((400, 400));
                let mut follower = SmoothFollower::new(init_cursor.0 as f64, init_cursor.1 as f64);
                let mut last_cursor = init_cursor;
                let mut last_win_pos: Option<(i32, i32)> = None;
                let mut shown = false;
                let mut left_held = false;
                let mut right_held = false;
                let mut mid_held = false;
                let mut window_dragging = false;
                let mut last_volume: Option<f32> = None;
                let mut prev_settings: Option<Settings> = None;
                let mut prev_phase: f64 = -1.0;
                let mut prev_gait: f32 = 1.0;
                let mut prev_action = Action::Idle;
                let mut prev_heading: f32 = 99.0;
                let mut prev_dir: u8 = 99;
                let mut prev_opacity: f32 = 1.0;
                let mut prev_visible = false;
                let mut last_z_guard = Instant::now();
                let mut last_emit = Instant::now();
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

                    let Ok(s) = state.lock().map(|v| v.clone()) else {
                        break;
                    };

                    let mut forced_sound = false;
                    if let Ok(mut slot) = cmd.lock() {
                        if let Some((action, persistent)) = slot.take() {
                            follower.force_play(action, persistent);
                            preview_until = t.saturating_add(1600);
                            forced_sound = true;
                        }
                    }

                    let in_preview = t < preview_until;
                    let mut left_clicks = 0u8;
                    let mut right_clicks = 0u8;
                    let mut mid_clicks = 0u8;
                    let mut scroll_delta = 0.0f64;
                    let mut volume_changed: Option<f32> = None;
                    let mut busy = false;
                    let mut fullscreen = false;
                    let mut typing_ghost = false;

                    if !smoke && monitor.is_supported() {
                        let events = monitor.drain_events();
                        if !s.quiet && !in_preview {
                            for ev in events {
                                match ev {
                                    InputEvent::ButtonDown(0) => {
                                        left_held = true;
                                        left_clicks = left_clicks.saturating_add(1);
                                    }
                                    InputEvent::ButtonUp(0) => left_held = false,
                                    InputEvent::ButtonDown(1) => {
                                        right_held = true;
                                        right_clicks = right_clicks.saturating_add(1);
                                    }
                                    InputEvent::ButtonUp(1) => right_held = false,
                                    InputEvent::ButtonDown(2) => {
                                        mid_held = true;
                                        mid_clicks = mid_clicks.saturating_add(1);
                                    }
                                    InputEvent::ButtonUp(2) => mid_held = false,
                                    InputEvent::ButtonDown(_) | InputEvent::ButtonUp(_) => {}
                                    InputEvent::Wheel(delta) => {
                                        scroll_delta += if delta == 0 {
                                            1.0
                                        } else {
                                            (delta as f64 / 120.0).clamp(-4.0, 4.0)
                                        };
                                    }
                                    InputEvent::WindowDrag(dragging) => {
                                        window_dragging = dragging;
                                    }
                                }
                            }
                        }

                        if let Some((cx, cy)) = monitor.take_cursor() {
                            let status = monitor.poll_status(cx, cy);
                            fullscreen = status.fullscreen;
                            busy = status.loading_cursor;
                            typing_ghost = status.typing_ghost;
                            if let Some(vol) = status.volume {
                                if !s.quiet && !in_preview {
                                    if let Some(prev) = last_volume {
                                        if (vol - prev).abs() >= VOLUME_CHANGE_THRESHOLD
                                            && !window_dragging
                                        {
                                            volume_changed = Some(vol);
                                        }
                                    }
                                }
                                last_volume = Some(vol);
                            }
                            if !s.park && !s.quiet {
                                last_cursor = (cx, cy);
                            }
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
                    let out = follower.step(
                        dt,
                        PointerInput {
                            x: last_cursor.0 as f64,
                            y: last_cursor.1 as f64,
                            left_held: if in_preview { false } else { left_held },
                            right_held: if in_preview { false } else { right_held },
                            mid_held: if in_preview { false } else { mid_held },
                            left_clicks: if in_preview { 0 } else { left_clicks },
                            right_clicks: if in_preview { 0 } else { right_clicks },
                            mid_clicks: if in_preview { 0 } else { mid_clicks },
                            scroll_delta: if in_preview { 0.0 } else { scroll_delta },
                            volume_changed,
                            busy: if in_preview { false } else { busy },
                            window_dragging: if in_preview { false } else { window_dragging },
                            canvas_px,
                        },
                    );

                    let should_show = !smoke
                        && s.visible
                        && !s.quiet
                        && !fullscreen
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
                    if !smoke && should_show {
                        if let Some(cue) = out.sound_cue {
                            let force = forced_sound || cue == Action::Meow;
                            sound.play(cue.name(), t, s.volume, s.quiet, force);
                        }
                    }

                    if should_show {
                        let mut px = out.x.round() as i32 - w / 2;
                        let mut py = out.y.round() as i32 - h / 2;

                        if let Some((mon_r, work_r)) =
                            monitor.monitor_bounds(last_cursor.0, last_cursor.1)
                        {
                            if s.park {
                                px = work_r[2] - w - PARK_MARGIN_PX;
                                py = work_r[3] - h - PARK_MARGIN_PX;
                            } else {
                                px = px.clamp(mon_r[0], (mon_r[2] - w).max(mon_r[0]));
                                py = py.clamp(mon_r[1], (mon_r[3] - h).max(mon_r[1]));
                            }
                        } else if let Ok(Some(mon)) =
                            win.monitor_from_point(last_cursor.0 as f64, last_cursor.1 as f64)
                        {
                            if s.park {
                                let wa = mon.work_area();
                                px = wa.position.x + wa.size.width as i32 - w - PARK_MARGIN_PX;
                                py = wa.position.y + wa.size.height as i32 - h - PARK_MARGIN_PX;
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

                    let opacity = if s.typing_ghost_enabled && typing_ghost && !in_preview {
                        0.25f32
                    } else {
                        1.0f32
                    };
                    let visible_now = s.visible && !s.quiet && !fullscreen;
                    let stationary = matches!(out.action, Action::Idle | Action::Sit);
                    let settings_changed = prev_settings.as_ref() != Some(&s);
                    let state_changed = settings_changed
                        || visible_now != prev_visible
                        || out.action != prev_action
                        || out.direction != prev_dir
                        || (opacity - prev_opacity).abs() > 0.01
                        || (out.gait - prev_gait).abs() >= 0.05
                        || (out.heading - prev_heading).abs() >= 0.012
                        || (out.phase - prev_phase).abs() >= if stationary { 0.02 } else { 0.004 }
                        || out.phase < prev_phase;

                    let urgent_emit = settings_changed || visible_now != prev_visible || out.action != prev_action;
                    let emit_due = urgent_emit || now.duration_since(last_emit) >= Duration::from_millis(15);
                    if (state_changed && emit_due) || smoke {
                        last_emit = now;
                        prev_settings = Some(s.clone());
                        prev_action = out.action;
                        prev_heading = out.heading;
                        prev_dir = out.direction;
                        prev_opacity = opacity;
                        prev_visible = visible_now;
                        prev_phase = out.phase;
                        prev_gait = out.gait;

                        let frame = frame_key(out.action, out.direction, out.phase);
                        let flipped = mirror(out.action, out.direction);
                        let _ = app_handle.emit(
                            "pet-frame",
                            PetFrame {
                                action: out.action.name().into(),
                                direction: out.direction,
                                heading: out.heading,
                                frame,
                                mirror: flipped,
                                phase: out.phase,
                                gait: out.gait,
                                roll_dir: out.roll_dir,
                                loudness: out.loudness,
                                mode: s.mode,
                                coat: s.coat,
                                visible: visible_now,
                                opacity,
                                hat: s.hat,
                                neck: s.neck,
                                drag: out.drag,
                                park: s.park,
                            },
                        );
                    }

                    monitor.sleep_frame(FRAME_INTERVAL_MS as u32);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("desktop runtime failed");
}
