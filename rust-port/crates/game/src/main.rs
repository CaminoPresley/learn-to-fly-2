// Windows release builds must not open a console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod dev;
mod embedded;
mod flight;
mod kit;
mod menus;
mod story;
mod window;

use bevy::{prelude::*, winit::WinitPlugin};
use std::time::Duration;

use kit::{
    save::{Claimed, Storage},
    stage::TICKS_PER_SECOND,
};

fn main() -> AppExit {
    let mut app = App::new();
    let shot = dev::Shot::from_env();
    if shot.as_ref().is_some_and(|shot| !shot.in_window) {
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>()
                .disable::<bevy::audio::AudioPlugin>(),
        );
    } else if dev::is_demo() {
        app.add_plugins(window::plugins(960, 720));
    } else {
        let storage = Storage::for_player();
        match kit::save::claim(&storage) {
            Claimed::Free(claim) => {
                app.add_plugins(window::plugins(960, 720))
                    .insert_resource(storage);
                if let Some(claim) = claim {
                    app.insert_resource(claim);
                }
            }
            Claimed::AlreadyRunning => {
                app.add_plugins(window::plugins(640, 480));
                kit::save::already_running(&mut app);
                app.add_plugins(kit::KitPlugin);
                return app.run();
            }
        }
    }
    app.add_plugins(dev::DevPlugin(shot))
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
        .add_plugins((
            kit::KitPlugin,
            menus::MenusPlugin,
            story::StoryPlugin,
            flight::FlightPlugin,
        ));
    // After a stall the game goes on where it was instead of catching up.
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_millis(100));
    app.run()
}
