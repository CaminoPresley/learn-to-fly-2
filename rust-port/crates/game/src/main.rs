// Windows release builds must not open a console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod crash;
mod dev;
mod embedded;
mod flight;
mod kit;
mod menus;
mod story;
mod window;

use bevy::{prelude::*, render::error_handler::RenderErrorHandler, winit::WinitPlugin};
use std::{num::NonZero, time::Duration};

use dev::Switches;
use kit::{
    save::{Claimed, Unwritten},
    stage::TICKS_PER_SECOND,
};

fn main() -> AppExit {
    if updater::answers_for_its_version(env!("CARGO_PKG_VERSION")) {
        return AppExit::Success;
    }
    let quiet = std::env::var_os("LTF_SHOT").is_some();
    let refuse = |problem: String| {
        crash::refuse(&problem, quiet);
        AppExit::Error(const { NonZero::new(2).unwrap() })
    };
    let switches = match Switches::from_env() {
        Ok(switches) => switches,
        Err(problem) => return refuse(problem),
    };
    let storage = switches.storage();
    crash::install(storage.0.clone(), quiet);

    let mut app = App::new();
    match kit::save::claim(&storage) {
        Claimed::Free(Some(claim)) => {
            app.insert_resource(claim);
        }
        Claimed::Free(None) => {}
        Claimed::AlreadyRunning => {
            app.add_plugins(window::plugins(640, 480));
            kit::save::already_running(&mut app);
            app.add_plugins(kit::KitPlugin);
            return app.run();
        }
    }
    if switches.is_headless() {
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .set(window::graphics())
                .disable::<WinitPlugin>()
                .disable::<bevy::audio::AudioPlugin>(),
        );
    } else {
        app.add_plugins(window::plugins(960, 720));
    }
    let scene = switches.scene_name();
    app.insert_resource(storage)
        .insert_resource(RenderErrorHandler(|error, world, _| {
            // Dropping it writes it.
            world.remove_resource::<Unwritten>();
            panic!("wgpu can't go on, {:?}: {}", error.ty, error.description)
        }))
        .add_plugins(dev::DevPlugin(switches))
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
        .add_plugins((
            kit::KitPlugin,
            menus::MenusPlugin,
            story::StoryPlugin,
            flight::FlightPlugin,
        ));
    if let Some(Err(problem)) = scene.map(|scene| dev::check_scene(&app, &scene)) {
        return refuse(problem);
    }
    // After a stall the game goes on where it was instead of catching up.
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_millis(100));
    app.run()
}
