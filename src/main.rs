// Release builds on Windows are a GUI app (no console window behind the game).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod render;
mod sound;

use macroquad::prelude::*;

#[cfg(target_os = "android")]
use bounce_tales::app::Screen;
use bounce_tales::app::{App, Hotkey, MenuKeys, UiEvent};
use bounce_tales::audio::sfx::Sfx;
use bounce_tales::cli::{self, CliError, Options};
use bounce_tales::replay::Replay;
use bounce_tales::save::{self, SaveData};
use bounce_tales::sim::{DEFAULT_LEVEL, FixedStep, InputFrame};
use render::{Renderer, SCREEN_H, SCREEN_W};
use sound::Sounds;

/// How long a volume message stays up, frames.
const TOAST_FRAMES: u32 = 75;

fn options() -> Options {
    match Options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(CliError::Help) => {
            println!("{}", cli::USAGE);
            std::process::exit(0);
        }
        Err(CliError::Message(m)) => {
            eprintln!("error: {m}\n\n{}", cli::USAGE);
            std::process::exit(2);
        }
    }
}

/// The red ball as the window icon (16, 32 and 64 px, from packaging/icon).
fn window_icon() -> Option<miniquad::conf::Icon> {
    fn rgba<const N: usize>(png: &[u8]) -> Option<[u8; N]> {
        let img = Image::from_file_with_format(png, Some(ImageFormat::Png)).ok()?;
        img.bytes.try_into().ok()
    }
    Some(miniquad::conf::Icon {
        small: rgba(include_bytes!("../packaging/icon/icon_16.png"))?,
        medium: rgba(include_bytes!("../packaging/icon/icon_32.png"))?,
        big: rgba(include_bytes!("../packaging/icon/icon_64.png"))?,
    })
}

fn window_conf() -> Conf {
    let opts = options();
    Conf {
        icon: window_icon(),
        window_title: "Bounce Tales".to_owned(),
        window_width: (SCREEN_W * opts.scale) as i32,
        window_height: (SCREEN_H * opts.scale) as i32,
        // Android uses the full device surface; the 240x320 game viewport is
        // scaled edge-to-edge by the renderer.
        window_resizable: !cfg!(target_os = "android"),
        high_dpi: cfg!(target_os = "android"),
        fullscreen: cfg!(target_os = "android"),
        ..Default::default()
    }
}

#[cfg(target_os = "android")]
fn android_touch_points() -> Vec<(f32, f32, TouchPhase)> {
    touches_local()
        .into_iter()
        .map(|touch| {
            let x = (touch.position.x + 1.0) * 0.5 * SCREEN_W as f32;
            let y = (touch.position.y + 1.0) * 0.5 * SCREEN_H as f32;
            (x, y, touch.phase)
        })
        .collect()
}

#[cfg(target_os = "android")]
fn android_apply_tap(app: &App, x: f32, y: f32, keys: &mut MenuKeys) {
    let select_row = |start: f32, count: usize, line: f32, keys: &mut MenuKeys| {
        let index = ((y - start + line * 0.5) / line).floor() as isize;
        if (24.0..=216.0).contains(&x)
            && y >= start - 10.0
            && y < start + count as f32 * line
            && index >= 0
            && (index as usize) < count
        {
            keys.menu_select = Some(index as usize);
            keys.confirm = true;
        }
    };

    match app.screen {
        Screen::Menu { .. } => select_row(150.0, 4, 22.0, keys),
        Screen::Paused { .. } => select_row(160.0, 4, 22.0, keys),
        Screen::GameOver { .. } => select_row(196.0, 2, 22.0, keys),
        Screen::ConfirmReset { .. } => select_row(178.0, 2, 22.0, keys),
        Screen::Options { from_pause, .. } => {
            let items = App::option_items(from_pause);
            let index = ((y - 112.0 + 13.0) / 26.0).floor() as isize;
            if (20.0..=220.0).contains(&x)
                && y >= 102.0
                && y < 112.0 + items.len() as f32 * 26.0
                && index >= 0
                && (index as usize) < items.len()
            {
                let index = index as usize;
                keys.menu_select = Some(index);
                match items[index] {
                    bounce_tales::app::OptionItem::Music | bounce_tales::app::OptionItem::Sound => {
                        if x < 120.0 {
                            keys.left = true;
                        } else {
                            keys.right = true;
                        }
                    }
                    _ => keys.confirm = true,
                }
            }
        }
        Screen::Map { sel } => {
            if (40.0..=252.0).contains(&y) {
                let rows = app.levels.len().div_ceil(3).max(1);
                let max_scroll = ((rows - 1) as f32 * 76.0 + 60.0 - 212.0).max(0.0);
                let sel_row = (sel / 3) as f32;
                let scroll = (sel_row * 76.0 - 106.0 + 40.0).clamp(0.0, max_scroll);
                let mut nearest = None;
                let mut distance = f32::MAX;
                for i in 0..app.levels.len() {
                    let p = bounce_tales::app::map_node(i);
                    let node_y = p.y + 252.0 - 28.0 + scroll;
                    let d = (p.x - x).hypot(node_y - y);
                    if d < distance {
                        distance = d;
                        nearest = Some(i);
                    }
                }
                if distance <= 34.0 {
                    if let Some(index) = nearest {
                        keys.map_select = Some(index);
                        keys.confirm = true;
                    }
                } else if x < 80.0 {
                    keys.left = true;
                } else if x > 160.0 {
                    keys.right = true;
                }
            } else if y > 252.0 && x < 160.0 {
                keys.confirm = true;
            }
        }
        Screen::Title | Screen::Help | Screen::Cutscene => keys.confirm = true,
        Screen::Playing => {
            // The II pause control is drawn at (220, 28) on the game HUD.
            if (x - 220.0).hypot(y - 28.0) <= 26.0 {
                keys.back = true;
            }
        }
    }
}

#[cfg(any(target_os = "android", test))]
fn is_android_back_swipe(start_x: f32, start_y: f32, x: f32, y: f32) -> bool {
    let dx = x - start_x;
    let dy = y - start_y;
    let from_left_edge = start_x <= 22.0 && dx >= 42.0;
    let from_right_edge = start_x >= 218.0 && dx <= -42.0;
    (from_left_edge || from_right_edge) && dx.abs() >= dy.abs() * 1.25
}

#[cfg(target_os = "android")]
fn android_touch_input(app: &App, back_swipe: &mut Option<(f32, f32)>) -> (InputFrame, MenuKeys) {
    let mut input = InputFrame::NONE;
    let mut keys = MenuKeys::NONE;
    let mut started_touch = false;

    for touch in touches_local() {
        let x = (touch.position.x + 1.0) * 0.5 * SCREEN_W as f32;
        let y = (touch.position.y + 1.0) * 0.5 * SCREEN_H as f32;
        if touch.phase == TouchPhase::Started {
            started_touch = true;
            *back_swipe = Some((x, y));
            android_apply_tap(app, x, y, &mut keys);
        } else if touch.phase == TouchPhase::Moved {
            if let Some((start_x, start_y)) = *back_swipe {
                if is_android_back_swipe(start_x, start_y, x, y) {
                    keys.back = true;
                    *back_swipe = None;
                }
            }
        } else if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            *back_swipe = None;
        }

        // Movement/jump remain held while the finger stays on each control.
        input.left |= (12.0..=64.0).contains(&x) && (254.0..=310.0).contains(&y);
        input.right |= (70.0..=122.0).contains(&x) && (254.0..=310.0).contains(&y);
        input.jump |= (172.0..=228.0).contains(&x) && (254.0..=310.0).contains(&y);
    }

    // Macroquad also synthesizes mouse clicks from Android touches. Use this
    // as a fallback for devices/builds where touch phases are not surfaced.
    if !started_touch && is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        let x = mx * SCREEN_W as f32 / screen_width().max(1.0);
        let y = my * SCREEN_H as f32 / screen_height().max(1.0);
        android_apply_tap(app, x, y, &mut keys);
    }

    (input, keys)
}

fn keyboard_input() -> InputFrame {
    let any = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k));
    InputFrame {
        left: any(&[KeyCode::Left, KeyCode::A]),
        right: any(&[KeyCode::Right, KeyCode::D]),
        jump: any(&[KeyCode::Up, KeyCode::W, KeyCode::Space]),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let opts = options();
    let replay = opts.replay.as_ref().map(|p| {
        Replay::load(p).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(2);
        })
    });

    // A scripted run steps the sim exactly once per rendered frame, so the
    // result never depends on machine speed. A replay alone runs to its end.
    let frame_limit = opts.frames.or_else(|| {
        replay.as_ref().map(|r| {
            let last_check = r.checks.iter().map(|c| c.after).max().unwrap_or(0);
            (r.inputs.len() as u64).max(last_check)
        })
    });

    prevent_quit();
    #[cfg(target_os = "android")]
    simulate_mouse_with_touch(true);
    let mut renderer = Renderer::new();
    // A replay's own `level` line wins over --level. No level at all: the
    // title screen.
    let level = replay
        .as_ref()
        .and_then(|r| r.level.clone())
        .or(opts.level.clone())
        .or_else(|| replay.as_ref().map(|_| DEFAULT_LEVEL.to_owned()));
    let mut app = match &level {
        Some(level) => App::playing(level, replay.is_some()).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(2);
        }),
        None => App::new(),
    };
    // Scripted runs neither read nor write the save, so they never depend
    // on (or change) the player's progress.
    let save_path = if frame_limit.is_some() || opts.no_save {
        None
    } else {
        opts.save.clone().or_else(save::default_path)
    };
    if let Some(path) = &save_path {
        match SaveData::load(path) {
            Ok(data) => {
                app.progress = data.progress;
                app.settings = data.settings;
            }
            Err(e) => {
                // Keep the broken file for inspection; start afresh.
                let bad = path.with_extension("ron.bad");
                eprintln!("warning: {e}; moved it to {}", bad.display());
                let _ = std::fs::rename(path, &bad);
            }
        }
    }
    // Every Android debug build exposes the full campaign and bonus maps for testing.
    // `unlock_all` is skipped by serialization, so this never unlocks the release save.
    app.progress.unlock_all = opts.unlock_all || cfg!(all(target_os = "android", debug_assertions));
    if opts.mute {
        app.settings.volume.muted = true;
    }
    let mut sounds = if frame_limit.is_some() {
        Sounds::silent()
    } else {
        Sounds::load(app.settings.volume).await
    };
    let mut fullscreen = false;
    // Menu keys pressed since the last app step (a frame may run no step).
    let mut pending = MenuKeys::NONE;
    // App steps taken.
    let mut step_count: u64 = 0;
    #[cfg(target_os = "android")]
    let mut back_swipe: Option<(f32, f32)> = None;
    let mut clock = FixedStep::default();
    let mut recorded = Replay::default();
    let mut failures = Vec::new();
    let mut debug = opts.debug;
    // A short message (volume changes), frames left to show it.
    let mut toast: Option<(String, u32)> = None;
    if let (Some(r), Some(g)) = (&replay, &app.game) {
        failures.extend(r.failures_now(&g.sim));
    }

    loop {
        if app.quit {
            break;
        }
        if is_quit_requested() {
            break;
        }
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
        pending.up |= pressed(&[KeyCode::Up, KeyCode::W]);
        pending.down |= pressed(&[KeyCode::Down, KeyCode::S]);
        pending.left |= pressed(&[KeyCode::Left, KeyCode::A]);
        pending.right |= pressed(&[KeyCode::Right, KeyCode::D]);
        pending.confirm |= pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]);
        pending.back |= pressed(&[KeyCode::Escape, KeyCode::P]);
        if is_key_pressed(KeyCode::F1) {
            debug = !debug;
        }
        let hotkeys = [
            (KeyCode::M, Hotkey::Mute),
            (KeyCode::Minus, Hotkey::MusicDown),
            (KeyCode::Equal, Hotkey::MusicUp),
            (KeyCode::LeftBracket, Hotkey::SfxDown),
            (KeyCode::RightBracket, Hotkey::SfxUp),
            (KeyCode::F11, Hotkey::Fullscreen),
        ];
        if frame_limit.is_none() {
            for (code, key) in hotkeys {
                if is_key_pressed(code) {
                    toast = Some((app.hotkey(key), TOAST_FRAMES));
                    sounds.set_volume(app.settings.volume);
                    if matches!(key, Hotkey::SfxDown | Hotkey::SfxUp) {
                        sounds.play(Sfx::Gem, 1.0); // a sample at the new level
                    }
                }
            }
        }

        let steps = match frame_limit {
            Some(limit) if step_count >= limit => {
                // The previous frame's drawing has been flushed by now.
                if let Some(path) = &opts.screenshot {
                    renderer.save_screenshot(&path.to_string_lossy());
                    println!("screenshot saved to {}", path.display());
                }
                break;
            }
            Some(_) => 1,
            None => clock.advance(get_frame_time()),
        };
        let live = {
            #[cfg(target_os = "android")]
            {
                let mut live = keyboard_input();
                let (touch, touch_keys) = android_touch_input(&app, &mut back_swipe);
                live.left |= touch.left;
                live.right |= touch.right;
                live.jump |= touch.jump;
                pending.up |= touch_keys.up;
                pending.down |= touch_keys.down;
                pending.left |= touch_keys.left;
                pending.right |= touch_keys.right;
                pending.confirm |= touch_keys.confirm;
                pending.back |= touch_keys.back;
                if touch_keys.menu_select.is_some() {
                    pending.menu_select = touch_keys.menu_select;
                }
                if touch_keys.map_select.is_some() {
                    pending.map_select = touch_keys.map_select;
                }
                live
            }
            #[cfg(not(target_os = "android"))]
            {
                keyboard_input()
            }
        };
        for _ in 0..steps {
            let input = match &replay {
                Some(r) => r.input_at(step_count),
                None => live,
            };
            app.step(input, std::mem::replace(&mut pending, MenuKeys::NONE));
            step_count += 1;
            for e in &app.ui_events {
                let (sfx, volume) = match e {
                    // A soft typewriter tick.
                    UiEvent::Type => (Sfx::MenuMove, 0.25),
                    UiEvent::Move => (Sfx::MenuMove, 1.0),
                    UiEvent::Select => (Sfx::MenuSelect, 1.0),
                    UiEvent::Back => (Sfx::MenuBack, 1.0),
                };
                sounds.play(sfx, volume);
            }
            let Some(game) = app.game.as_ref().filter(|_| app.stepped) else {
                continue;
            };
            renderer.on_step(&game.sim);
            sounds.on_step(&game.sim);
            if opts.record.is_some() {
                recorded.inputs.push(input);
            }
            if let Some(r) = &replay {
                failures.extend(r.failures_now(&game.sim));
            }
        }

        sounds.set_volume(app.settings.volume);
        sounds.update_music(app.music()).await;
        if app.settings.fullscreen != fullscreen {
            fullscreen = app.settings.fullscreen;
            set_fullscreen(fullscreen);
        }
        if app.dirty {
            app.dirty = false;
            if let Some(path) = &save_path {
                let data = SaveData {
                    settings: app.settings,
                    progress: app.progress.clone(),
                    ..SaveData::default()
                };
                if let Err(e) = data.store(path) {
                    eprintln!("warning: {e}");
                }
            }
        }

        let alpha = if frame_limit.is_some() {
            1.0
        } else {
            clock.alpha()
        };
        match &app.game {
            Some(game) if app.shows_game() => {
                renderer.draw_game(&game.sim, alpha);
                renderer.draw_hud(&game.sim);
                renderer.draw_flow(game);
            }
            _ => {}
        }
        renderer.draw_screens(&app);
        #[cfg(target_os = "android")]
        if app.screen == bounce_tales::app::Screen::Playing {
            renderer.draw_touch_controls(live);
        }
        if let Some((msg, frames)) = &mut toast {
            renderer.draw_toast(msg);
            *frames -= 1;
            if *frames == 0 {
                toast = None;
            }
        }
        if let Some(game) = app.game.as_ref().filter(|_| debug) {
            renderer.draw_debug(&game.sim, get_fps());
        }
        renderer.present();
        next_frame().await;
    }

    if let Some(path) = &opts.record {
        match std::fs::write(path, recorded.to_text()) {
            Ok(()) => println!("recorded {step_count} steps to {}", path.display()),
            Err(e) => eprintln!("error: could not write {}: {e}", path.display()),
        }
    }
    if replay.is_some() {
        if failures.is_empty() {
            println!("replay: all checks passed");
        } else {
            for f in &failures {
                eprintln!("replay check failed: {f}");
            }
            std::process::exit(1);
        }
    }

    // Finish the Android Activity explicitly before stopping Miniquad.
    // order_quit() alone only shuts down Miniquad's native window loop and can
    // leave the Java Activity/task visible as a black card in Android Recents.
    // Do not call process::exit here: it bypasses Activity.onDestroy.
    #[cfg(target_os = "android")]
    if app.quit {
        unsafe {
            let env = miniquad::native::android::attach_jni_env();
            miniquad::native::android::ndk_utils::call_void_method!(
                env,
                miniquad::native::android::ACTIVITY,
                "finishGame",
                "()V"
            );
        }
        macroquad::window::miniquad::window::order_quit();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn android_back_swipe_from_left_edge_is_recognized() {
        assert!(super::is_android_back_swipe(4.0, 150.0, 58.0, 154.0));
    }

    #[test]
    fn android_back_swipe_from_right_edge_is_recognized() {
        assert!(super::is_android_back_swipe(236.0, 150.0, 180.0, 154.0));
    }

    #[test]
    fn vertical_map_swipe_is_not_treated_as_back() {
        assert!(!super::is_android_back_swipe(4.0, 150.0, 8.0, 210.0));
    }

    #[test]
    fn window_icon_decodes_at_the_right_sizes() {
        assert!(super::window_icon().is_some());
    }
}
