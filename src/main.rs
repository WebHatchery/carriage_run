//! Carriage Run built with macroquad and macroquad-toolkit.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

mod audio;
mod build_info;
mod crash;
mod data;
mod game;
mod lifecycle;
mod localization;
mod performance;
mod release_mode;
mod settings;
mod state;
mod ui;

use game::Game;

const UI_FONT_BASE_SIZES: &[u16] = &[12, 14, 17, 18, 24, 62];

fn window_conf() -> Conf {
    capture::capture_window_conf("CARRIAGE", "Carriage Run", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    // Install early so even the startup data-load panic leaves a crash log.
    crash::install_panic_hook(release_mode::app_id());
    eprintln!("Carriage Run build: {}", build_info::diagnostic_line());

    let mut game = Game::new().await;
    let text_scale = macroquad_toolkit::ui::ui_text_scale();
    let ui_font_sizes = UI_FONT_BASE_SIZES
        .iter()
        .map(|size| (f32::from(*size) * text_scale).round() as u16)
        .collect::<Vec<_>>();
    macroquad_toolkit::ui::prewarm_default_ui_font(&ui_font_sizes)
        .expect("Carriage Run UI font should prewarm");
    clear_background(Color::new(0.018, 0.034, 0.030, 1.0));
    macroquad_toolkit::ui::draw_default_ui_font_atlas_warmup(&ui_font_sizes);
    next_frame().await;

    #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
    if game::recording() {
        capture::prepare_capture_surface("CARRIAGE")
            .await
            .expect("playback framebuffer must match the requested dimensions");
        game::playback::run(&mut game)
            .await
            .expect("movie playback failed");
        return;
    }

    // Screenshot harness: when CARRIAGE_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("CARRIAGE") {
        let performance_output = performance::output_path();
        let mut performance_scenes = Vec::new();
        let baseline = game.capture_baseline();
        for config in configs {
            game.begin_capture_scene(&config.scene, &baseline);
            let mut profiler = performance_output.as_ref().map(|_| {
                performance::SceneProfiler::new(
                    &config.scene,
                    config.frames,
                    screen_width() as u32,
                    screen_height() as u32,
                )
            });
            capture::run_capture_once(&config, |dt| {
                let show_game = macroquad_toolkit::menu::begin_frame();
                if let Some(profiler) = profiler.as_mut() {
                    let update_elapsed = if show_game {
                        let update_start = std::time::Instant::now();
                        game.update(dt);
                        update_start.elapsed()
                    } else {
                        std::time::Duration::ZERO
                    };
                    let draw_start = std::time::Instant::now();
                    if show_game {
                        game.draw();
                        macroquad_toolkit::menu::end_frame();
                    }
                    profiler.record(
                        update_elapsed,
                        draw_start.elapsed(),
                        screen_width() as u32,
                        screen_height() as u32,
                    );
                } else {
                    if show_game {
                        game.update(dt);
                        game.draw();
                        macroquad_toolkit::menu::end_frame();
                    }
                }
                while let Some(event) = macroquad_toolkit::menu::take_event() {
                    game.handle_menu(event);
                }
            })
            .await;
            if let Some(profiler) = profiler {
                performance_scenes.push(profiler.finish());
            }
        }
        if let Some(path) = performance_output {
            performance::write_report(&path, performance_scenes)
                .unwrap_or_else(|error| panic!("performance report failed: {error}"));
        }
        return;
    }

    // Route both the window close button and in-game EXIT GAME controls through
    // the same final-save path.
    prevent_quit();
    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start_with_preference(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
        true,
    )
    .await;

    loop {
        if is_quit_requested() {
            game.request_exit();
        }
        let dt = get_frame_time().min(0.1);
        if macroquad_toolkit::menu::begin_frame() {
            game.update(dt);
            game.draw();
            macroquad_toolkit::menu::end_frame();
        }
        while let Some(event) = macroquad_toolkit::menu::take_event() {
            game.handle_menu(event);
        }
        let run = game.analytics_run_state();
        analytics.observe_run(run);
        analytics.update(matches!(
            run,
            macroquad_toolkit::analytics::RunState::Playing { .. }
        ));
        if game.exit_requested() {
            if let Err(error) = game.shutdown() {
                eprintln!("Carriage Run final save failed during shutdown: {error}");
            }
            break;
        }
        next_frame().await;
    }
}
