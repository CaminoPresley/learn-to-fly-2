// Windows release builds must not open a console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod dev;
mod embedded;

use bevy::{prelude::*, window::WindowResolution};

/// The original ran on a 640x480 Flash stage at 30 frames per second.
pub const STAGE: Vec2 = Vec2::new(640.0, 480.0);
pub const TICKS_PER_SECOND: f64 = 30.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Learn to Fly 2".into(),
                resolution: WindowResolution::new(1280, 960),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((embedded::EmbeddedAssetsPlugin, dev::DevPlugin))
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .run();
}
