//! Things to click.
use bevy::prelude::*;
use game_core::meta::options::KeyCode as FlashKey;

use super::{
    art::{Picture, info},
    input::{Keys, Pointer, ReadInput},
    route::Curtain,
    sound::SoundCommands,
    stage::{STAGE, rel},
};

/// The mouse button (or the hotspot's key) went down and up again on it: `onRelease`.
#[derive(EntityEvent, Debug)]
pub struct Clicked {
    pub entity: Entity,
}

/// `onPress`
#[derive(EntityEvent, Debug)]
pub struct Pressed {
    pub entity: Entity,
}

/// `onRollOver`
#[derive(EntityEvent, Debug)]
pub struct Entered {
    pub entity: Entity,
}

/// `onRollOut`
#[derive(EntityEvent, Debug)]
pub struct Left {
    pub entity: Entity,
}

/// An area that reacts to the mouse. The one with the highest z under the mouse gets it.
///
/// Observe [`Clicked`], [`Pressed`], [`Entered`] and [`Left`] on the entity, or read `over` and
/// `down`. Hidden entities don't react.
#[derive(Component, Clone, Debug)]
#[require(Transform, Visibility)]
pub struct Hotspot {
    /// In stage pixels relative to the entity, y down.
    pub rect: Rect,
    pub enabled: bool,
    /// Pressing this key counts as a click.
    pub key: Option<FlashKey>,
    /// Played on release.
    pub sound: Option<&'static str>,
    pub over: bool,
    pub down: bool,
}

#[allow(dead_code)]
impl Hotspot {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            rect: Rect::new(x, y, x + width, y + height),
            enabled: true,
            key: None,
            sound: None,
            over: false,
            down: false,
        }
    }

    /// The area of a picture around its anchor.
    pub fn of(name: &str) -> Self {
        let info = info(name);
        Self::new(-info.anchor.x, -info.anchor.y, info.size.x, info.size.y)
    }

    pub fn key(mut self, key: FlashKey) -> Self {
        self.key = Some(key);
        self
    }

    pub fn sound(mut self, cue: &'static str) -> Self {
        self.sound = Some(cue);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Shows the state of the entity's [`Hotspot`] as a frame of its [`Picture`]: idle, over, down and,
/// if there is a fourth, disabled.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct ButtonFrames;

/// A button made of a strip of frames, such as `button("ui/button-done.png")`. Add a `Transform`;
/// set `Hotspot::enabled` to grey it out.
pub fn button(name: &str) -> (Picture, Hotspot, ButtonFrames) {
    (Picture::new(name), Hotspot::of(name), ButtonFrames)
}

/// On the root of a window: everything at a lower z stops reacting, and the flight stands still.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(Transform, Visibility)]
pub struct Modal;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, react.after(ReadInput))
        .add_systems(PostUpdate, show_state.before(TransformSystems::Propagate));
}

fn react(
    mut commands: Commands,
    pointer: Res<Pointer>,
    keys: Res<Keys>,
    curtain: Res<Curtain>,
    modals: Query<&GlobalTransform, With<Modal>>,
    mut hotspots: Query<(Entity, &mut Hotspot, &GlobalTransform, &InheritedVisibility)>,
) {
    let floor = modals
        .iter()
        .map(|modal| modal.translation().z)
        .fold(f32::NEG_INFINITY, f32::max);
    let mouse = rel(
        pointer.at.x - STAGE.x / 2.0,
        pointer.at.y - STAGE.y / 2.0,
        0.0,
    )
    .translation;
    let live = |hotspot: &Hotspot, transform: &GlobalTransform, visible: &InheritedVisibility| {
        hotspot.enabled && visible.get() && transform.translation().z >= floor && curtain.is_open()
    };

    let mut target: Option<(f32, Entity)> = None;
    for (entity, hotspot, transform, visible) in &hotspots {
        let z = transform.translation().z;
        if !live(hotspot, transform, visible)
            || !pointer.inside
            || target.is_some_and(|(best, _)| best > z)
            || transform.affine().matrix3.determinant().abs() < 1e-9
        {
            continue;
        }
        let local = transform
            .affine()
            .inverse()
            .transform_point3(mouse.with_z(z));
        if hotspot.rect.contains(Vec2::new(local.x, -local.y)) {
            target = Some((z, entity));
        }
    }

    for (entity, mut hotspot, transform, visible) in &mut hotspots {
        let live = live(&hotspot, transform, visible);
        let over = target.is_some_and(|(_, hit)| hit == entity);
        if hotspot.over != over {
            hotspot.over = over;
            if over {
                commands.trigger(Entered { entity });
            } else {
                commands.trigger(Left { entity });
            }
        }
        let struck = live
            && hotspot
                .key
                .is_some_and(|key| keys.just_pressed().any(|pressed| pressed == key));
        if over && pointer.pressed {
            hotspot.down = true;
            commands.trigger(Pressed { entity });
        }
        let released = hotspot.down && pointer.released;
        if released || (hotspot.down && !live) {
            hotspot.down = false;
        }
        if (released && over) || struck {
            if let Some(cue) = hotspot.sound {
                commands.play_sfx(cue);
            }
            commands.trigger(Clicked { entity });
        }
    }
}

fn show_state(
    mut buttons: Query<(&Hotspot, &mut Picture), (With<ButtonFrames>, Changed<Hotspot>)>,
) {
    for (hotspot, mut picture) in &mut buttons {
        let frame = if !hotspot.enabled && picture.info.frames > 3 {
            3
        } else if hotspot.over && hotspot.down {
            2
        } else {
            usize::from(hotspot.over)
        };
        if picture.frame != frame {
            picture.frame = frame;
        }
    }
}
