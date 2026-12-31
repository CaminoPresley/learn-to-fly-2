//! Developer switches, read from the environment:
//! `LTF_SHOT=out.png` saves a screenshot after `LTF_SHOT_FRAMES` frames (default 60) and quits.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};

pub struct DevPlugin;

#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        if let Ok(path) = std::env::var("LTF_SHOT") {
            let frames = std::env::var("LTF_SHOT_FRAMES")
                .ok()
                .and_then(|n| n.parse().ok())
                .unwrap_or(60);
            app.insert_resource(Shot { path, frames })
                .add_systems(Update, shoot);
        }
    }
}

fn shoot(mut commands: Commands, mut shot: ResMut<Shot>) {
    if shot.frames == 0 {
        return;
    }
    shot.frames -= 1;
    if shot.frames == 0 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
