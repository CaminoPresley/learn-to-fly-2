//! The window and its icon.
use bevy::{
    app::PluginGroupBuilder,
    ecs::system::NonSendMarker,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{MemoryHints, WgpuSettings},
    },
    window::WindowResolution,
    winit::WINIT_WINDOWS,
};
use winit::window::Icon;

/// Also the name of the installed program, and `StartupWMClass` in the Linux launcher, which is how
/// a desktop finds the launcher that belongs to a window.
const NAME: &str = "learn-to-fly-2";

/// Everything a game with a window of this size needs.
pub fn plugins(width: u32, height: u32) -> PluginGroupBuilder {
    DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "Learn to Fly 2".into(),
                name: Some(NAME.into()),
                resolution: WindowResolution::new(width, height),
                resize_constraints: WindowResizeConstraints {
                    min_width: 320.0,
                    min_height: 240.0,
                    ..default()
                },
                ..default()
            }),
            ..default()
        })
        .set(graphics())
        .add(|app: &mut App| {
            // macOS takes the icon from the app bundle and Wayland from the launcher.
            if !cfg!(target_os = "macos") {
                app.add_systems(Update, set_icon);
            }
        })
}

/// Without this, memory on Windows and Linux is claimed in blocks of 128 MB.
pub fn graphics() -> RenderPlugin {
    RenderPlugin {
        render_creation: WgpuSettings {
            memory_hints: MemoryHints::MemoryUsage,
            ..default()
        }
        .into(),
        ..default()
    }
}

fn set_icon(mut done: Local<bool>, _main_thread: NonSendMarker) {
    if *done {
        return;
    }
    WINIT_WINDOWS.with_borrow(|windows| {
        for window in windows.windows.values() {
            *done = true;
            window.set_window_icon(icon());
        }
    });
}

fn icon() -> Option<Icon> {
    // X11 has to send the icon in one request, so keep it small.
    const SIZE: u32 = 128;
    let file = include_bytes!("../../../packaging/icons/icon.png");
    let image = image::load_from_memory(file).ok()?;
    let small = image.thumbnail(SIZE, SIZE).into_rgba8();
    Icon::from_rgba(small.into_raw(), SIZE, SIZE).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_can_be_read() {
        assert!(super::icon().is_some());
    }
}
