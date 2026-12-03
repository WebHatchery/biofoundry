//! Public library surface for Biofoundry's deterministic game logic.
//!
//! The executable is a thin Macroquad runtime shell. Keeping the game modules
//! here gives integration tests a stable seam while the implementation keeps
//! ownership of its internal helpers and rendering details.

use macroquad::prelude::*;
use macroquad_toolkit::{capture, menu};

mod audio;
pub mod data;
pub mod game;
pub mod simulation;
pub mod state;
pub mod tutorial;
pub mod ui;

/// Window configuration shared by the desktop and capture runtime.
pub fn window_conf() -> Conf {
    capture::capture_window_conf("BIOFOUNDRY", "Biofoundry", 1920, 1080)
}

/// Run the game loop and the optional screenshot/capture harness.
/// Shared Escape menu and settings page; effects default to the game's
/// quieter 60% mix.
fn install_menu() {
    let defaults = macroquad_toolkit::settings::GameSettings {
        sfx_volume: 0.6,
        ..Default::default()
    };
    menu::install_with_defaults(
        "biofoundry",
        macroquad_toolkit::settings::SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
        defaults,
    );
}

pub async fn run() {
    install_menu();
    let mut game = game::Game::new().await;

    // Screenshot harness: when BIOFOUNDRY_CAPTURE_PATH is set, seed the named
    // scene ("menu", "warren", or a named verification scene), render
    // deterministic frames, write a PNG, and exit. Stubbed out on wasm32.
    if let Some(configs) = capture::CaptureConfig::all_from_env("BIOFOUNDRY") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                if menu::begin_frame() {
                    game.update(dt);
                    game.draw();
                    menu::end_frame();
                }
            })
            .await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    let mut tutorial_complete = game.analytics_tutorial_complete();
    loop {
        let dt = get_frame_time().min(0.1);
        if menu::begin_frame() {
            game.update(dt);
            game.draw();
            menu::end_frame();
        }
        while let Some(event) = menu::take_event() {
            game.handle_menu(event);
        }
        let complete = game.analytics_tutorial_complete();
        if complete && !tutorial_complete {
            analytics.milestone_once("tutorial_completed");
        }
        tutorial_complete = complete;
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}
