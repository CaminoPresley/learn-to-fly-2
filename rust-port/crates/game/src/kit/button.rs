//! Things to click.
use bevy::prelude::*;
use game_core::meta::options::KeyCode as FlashKey;

use super::{
    art::{Picture, info},
    input::{Focus, Keys, Pointer, ReadInput, read_keys},
    route::Curtain,
    sound::SoundCommands,
    stage::{STAGE, rel},
};

/// The mouse button went down and up again on it, or its key went down: `onRelease`.
#[derive(EntityEvent, Debug)]
pub struct Clicked {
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
/// Observe [`Clicked`], [`Entered`] and [`Left`] on the entity, or read `over` and `down`. Hidden entities don't react, and neither does what the curtain still covers.
#[derive(Component, Clone, Debug)]
#[require(Transform, Visibility)]
pub struct Hotspot {
    /// In stage pixels relative to the entity, y down.
    pub rect: Rect,
    pub enabled: bool,
    /// Pressing this key counts as a click, and nobody else gets to see the key. Of several
    /// hotspots with the same key the one with the highest z gets it.
    pub key: Option<FlashKey>,
    /// Played on release.
    pub sound: Option<&'static str>,
    pub over: bool,
    pub down: bool,
}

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
    app.add_systems(PreUpdate, react.in_set(ReadInput).after(read_keys))
        .add_systems(PostUpdate, show_state.before(TransformSystems::Propagate));
}

fn react(
    mut commands: Commands,
    pointer: Res<Pointer>,
    mut keys: ResMut<Keys>,
    curtain: Res<Curtain>,
    focus: Res<Focus>,
    modals: Query<&Transform, With<Modal>>,
    mut hotspots: Query<(Entity, &mut Hotspot, &GlobalTransform, &InheritedVisibility)>,
) {
    let floor = modals
        .iter()
        .map(|modal| modal.translation.z)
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
    let on_top = |best: Option<(f32, Entity)>, z: f32| best.is_none_or(|(best, _)| z >= best);

    let mut target: Option<(f32, Entity)> = None;
    let mut struck: Vec<Entity> = Vec::new();
    if pointer.inside && !curtain.covers(pointer.at.x) {
        for (entity, hotspot, transform, visible) in &hotspots {
            let z = transform.translation().z;
            if !live(hotspot, transform, visible)
                || !on_top(target, z)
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
    }
    let pressed: Vec<_> = keys.just_pressed().collect();
    for key in pressed {
        let mut best = None;
        for (entity, hotspot, transform, visible) in &hotspots {
            let z = transform.translation().z;
            let middle = hotspot.rect.center();
            let middle = transform.transform_point(Vec3::new(middle.x, -middle.y, 0.0));
            if hotspot.key == Some(key)
                && live(hotspot, transform, visible)
                && !curtain.covers(middle.x + STAGE.x / 2.0)
                && on_top(best, z)
            {
                best = Some((z, entity));
            }
        }
        if let Some((_, entity)) = best {
            keys.use_up(key);
            struck.push(entity);
        }
    }

    // First of all, as what is entered next may show something in the same place.
    for (entity, mut hotspot, ..) in &mut hotspots {
        if hotspot.over && target.is_none_or(|(_, hit)| hit != entity) {
            hotspot.over = false;
            commands.trigger(Left { entity });
        }
    }
    for (entity, mut hotspot, transform, visible) in &mut hotspots {
        let live = live(&hotspot, transform, visible);
        let over = target.is_some_and(|(_, hit)| hit == entity);
        if over && !hotspot.over {
            hotspot.over = true;
            commands.trigger(Entered { entity });
        }
        if over && pointer.pressed {
            hotspot.down = true;
        }
        // Who lets go in another window has not clicked here.
        if hotspot.down && !focus.0 && focus.is_changed() {
            hotspot.down = false;
        }
        let released = hotspot.down && pointer.released;
        if released || (hotspot.down && !live) {
            hotspot.down = false;
        }
        if (released && over) || struck.contains(&entity) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::stage::at;

    const KEY: FlashKey = FlashKey(13);

    #[derive(Resource, Default)]
    struct Seen(Vec<(&'static str, Entity)>);

    /// Two hotspots side by side, and what happened to them.
    fn world() -> (App, [Entity; 2]) {
        let mut app = App::new();
        app.init_resource::<Pointer>()
            .init_resource::<Keys>()
            .init_resource::<Curtain>()
            .init_resource::<Seen>()
            .insert_resource(Focus(true))
            .add_systems(Update, react)
            .add_observer(|event: On<Entered>, mut seen: ResMut<Seen>| {
                seen.0.push(("entered", event.entity));
            })
            .add_observer(|event: On<Left>, mut seen: ResMut<Seen>| {
                seen.0.push(("left", event.entity));
            })
            .add_observer(|event: On<Clicked>, mut seen: ResMut<Seen>| {
                seen.0.push(("clicked", event.entity));
            });
        let both = [100.0, 200.0].map(|x| {
            let place = at(x, 50.0, 1.0);
            app.world_mut()
                .spawn((
                    Hotspot::new(0.0, 0.0, 100.0, 100.0).key(KEY),
                    place,
                    GlobalTransform::from(place),
                    InheritedVisibility::VISIBLE,
                ))
                .id()
        });
        (app, both)
    }

    fn mouse_at(app: &mut App, x: f32) {
        *app.world_mut().resource_mut::<Pointer>() = Pointer {
            at: Vec2::new(x, 80.0),
            inside: true,
            ..default()
        };
        app.update();
    }

    /// A hint shown by the next button must not be hidden by the one before.
    #[test]
    fn one_is_left_before_the_next_is_entered() {
        let (mut app, [first, second]) = world();
        mouse_at(&mut app, 150.0);
        mouse_at(&mut app, 250.0);
        mouse_at(&mut app, 150.0);
        assert_eq!(
            app.world().resource::<Seen>().0,
            [
                ("entered", first),
                ("left", first),
                ("entered", second),
                ("left", second),
                ("entered", first),
            ]
        );
    }

    #[test]
    fn a_key_goes_to_the_hotspot_on_top_and_no_further() {
        let (mut app, [first, second]) = world();
        let above = at(100.0, 50.0, 2.0);
        app.world_mut()
            .entity_mut(first)
            .insert(GlobalTransform::from(above));
        app.world_mut().resource_mut::<Keys>().press(KEY);
        app.update();
        assert_eq!(app.world().resource::<Seen>().0, [("clicked", first)]);
        assert_eq!(app.world().resource::<Keys>().struck().count(), 0);
        // Not under a window.
        app.world_mut().spawn((Modal, at(0.0, 0.0, 1.5)));
        app.world_mut().entity_mut(first).despawn();
        app.world_mut().resource_mut::<Keys>().press(KEY);
        app.update();
        assert_eq!(app.world().resource::<Seen>().0.len(), 1);
        assert!(app.world().get_entity(second).is_ok());
    }

    #[test]
    fn nothing_reacts_under_the_curtain() {
        let (mut app, [_, second]) = world();
        app.insert_resource(Curtain::at(27.0));
        // It has gone past the right half only.
        mouse_at(&mut app, 250.0);
        app.world_mut().resource_mut::<Keys>().press(KEY);
        app.update();
        assert!(app.world().resource::<Seen>().0.is_empty());
        app.insert_resource(Keys::default())
            .insert_resource(Curtain::at(32.5));
        mouse_at(&mut app, 250.0);
        mouse_at(&mut app, 110.0);
        assert_eq!(
            app.world().resource::<Seen>().0,
            [("entered", second), ("left", second)]
        );
    }

    #[test]
    fn a_press_ends_with_the_focus() {
        for focused in [true, false] {
            let (mut app, [first, _]) = world();
            let pointer = Pointer {
                at: Vec2::new(150.0, 80.0),
                inside: true,
                ..default()
            };
            app.insert_resource(Pointer {
                pressed: true,
                down: true,
                ..pointer
            });
            app.update();
            app.insert_resource(Pointer {
                down: true,
                ..pointer
            });
            app.world_mut()
                .resource_mut::<Focus>()
                .set_if_neq(Focus(focused));
            app.update();
            app.insert_resource(Pointer {
                released: true,
                ..pointer
            });
            app.update();
            let seen = &app.world().resource::<Seen>().0;
            assert_eq!(seen.contains(&("clicked", first)), focused);
        }
    }
}
