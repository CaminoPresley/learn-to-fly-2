//! The 640x480 stage: camera, letterbox and coordinates.
use bevy::{
    camera::{RenderTarget, ScalingMode, Viewport},
    prelude::*,
    window::PrimaryWindow,
};
use game_core::meta::options::Quality;

use super::Session;

/// The original's Flash stage.
pub const STAGE: Vec2 = Vec2::new(640.0, 480.0);
/// The original's frame rate, and the rate of `FixedUpdate`.
pub const TICKS_PER_SECOND: f64 = 30.0;

/// z of the things that share the screen. Everything within a screen stays below [`POPUP`](layer::POPUP).
pub mod layer {
    /// The world of the flight, up to 100.
    pub const WORLD: f32 = 0.0;
    /// The instruments of the flight, and windows of a menu.
    pub const HUD: f32 = 100.0;
    /// Results over the frozen flight.
    pub const RESULTS: f32 = 200.0;
    /// Medal, challenge and Bonus Point banners.
    pub const POPUP: f32 = 300.0;
    pub const TUTORIAL: f32 = 400.0;
    /// The menu and mute buttons in the top right corner.
    pub const SYSTEM: f32 = 500.0;
    pub const OPTIONS: f32 = 600.0;
    pub const CURTAIN: f32 = 900.0;
}

/// Transform of a root entity at a stage position.
pub fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x - STAGE.x / 2.0, STAGE.y / 2.0 - y, z)
}

/// Transform of a child at a position relative to its parent, y down.
pub fn rel(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, -y, z)
}

/// A clockwise rotation in degrees, as `_rotation`.
pub fn turned(degrees: f32) -> Quat {
    Quat::from_rotation_z(-degrees.to_radians())
}

/// How the stage currently fits into the window.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    /// Physical pixels per stage pixel.
    pub scale: f32,
    /// Physical pixels per logical pixel, from the system.
    pub scale_factor: f32,
    /// Top left corner of the stage in physical pixels.
    pub origin: Vec2,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            scale: 1.0,
            scale_factor: 1.0,
            origin: Vec2::ZERO,
        }
    }
}

impl Canvas {
    fn fit(target: UVec2, scale_factor: f32) -> Self {
        let target = target.as_vec2();
        let scale = (target / STAGE).min_element().max(0.05);
        Self {
            scale,
            scale_factor,
            origin: ((target - STAGE * scale) / 2.0).floor().max(Vec2::ZERO),
        }
    }

    /// Logical window coordinates to stage coordinates.
    pub fn to_stage(self, logical: Vec2) -> Vec2 {
        (logical * self.scale_factor - self.origin) / self.scale
    }
}

/// Where the stage is drawn when there is no window, for screenshots.
#[derive(Resource, Clone)]
pub struct Offscreen {
    pub target: RenderTarget,
    pub size: UVec2,
}

#[derive(Component)]
pub struct StageCamera;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, spawn_camera)
        .add_systems(First, fit)
        .add_systems(Update, (apply_quality, toggle_fullscreen));
}

fn spawn_camera(mut commands: Commands, offscreen: Option<Res<Offscreen>>) {
    let mut camera = commands.spawn((
        StageCamera,
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: STAGE.x,
                height: STAGE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    if let Some(offscreen) = offscreen {
        camera.insert(offscreen.target.clone());
    }
}

fn fit(
    mut canvas: ResMut<Canvas>,
    windows: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    mut cameras: Query<&mut Camera, With<StageCamera>>,
) {
    let (size, scale_factor) = if let Some(offscreen) = offscreen {
        (offscreen.size, 1.0)
    } else if let Ok(window) = windows.single() {
        (window.physical_size(), window.scale_factor())
    } else {
        return;
    };
    // Minimized windows are 0x0 on some systems.
    if size.x == 0 || size.y == 0 {
        return;
    }
    let fitted = Canvas::fit(size, scale_factor);
    canvas.set_if_neq(fitted);
    let physical_position = fitted.origin.as_uvec2();
    let physical_size = (STAGE * fitted.scale)
        .round()
        .as_uvec2()
        .max(UVec2::ONE)
        .min(size - physical_position);
    for mut camera in &mut cameras {
        let current = camera.viewport.as_ref();
        if current.is_none_or(|viewport| {
            viewport.physical_position != physical_position
                || viewport.physical_size != physical_size
        }) {
            camera.viewport = Some(Viewport {
                physical_position,
                physical_size,
                ..default()
            });
        }
    }
}

/// Flash's quality setting smoothed edges; so does multisampling. Not every GPU can do 2 samples,
/// which leaves nothing in between for
/// medium. Low also leaves out some of the scenery.
fn apply_quality(session: Res<Session>, mut cameras: Query<&mut Msaa, With<StageCamera>>) {
    let msaa = match session.options().quality {
        Quality::Low | Quality::Medium => Msaa::Off,
        Quality::High => Msaa::Sample4,
    };
    for mut current in &mut cameras {
        current.set_if_neq(msaa);
    }
}

/// F11, or Enter together with Alt.
pub(super) fn is_fullscreen_key(key: KeyCode, alt: bool) -> bool {
    key == KeyCode::F11 || (alt && key == KeyCode::Enter)
}

fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    use bevy::window::{MonitorSelection, WindowMode};
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if !keys
        .get_just_pressed()
        .any(|&key| is_fullscreen_key(key, alt))
    {
        return;
    }
    for mut window in &mut windows {
        window.mode = if window.mode == WindowMode::Windowed {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_is_centred_in_any_window() {
        let wide = Canvas::fit(UVec2::new(1920, 960), 2.0);
        assert_eq!(wide.scale, 2.0);
        assert_eq!(wide.origin, Vec2::new(320.0, 0.0));
        // Logical (160, 0) is physical (320, 0): the left edge of the stage.
        assert_eq!(wide.to_stage(Vec2::new(160.0, 0.0)), Vec2::ZERO);
        assert_eq!(wide.to_stage(Vec2::new(800.0, 480.0)), STAGE);

        let tall = Canvas::fit(UVec2::new(640, 960), 1.0);
        assert_eq!(tall.scale, 1.0);
        assert_eq!(tall.origin, Vec2::new(0.0, 240.0));
    }
}
