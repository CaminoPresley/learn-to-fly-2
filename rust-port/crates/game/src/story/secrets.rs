//! What the player sees of the two secrets during a flight: the voice from above
//! (`!Secrets/!riseFromYourGrave.as`) and the robot (`!Secrets/!rob64_com.as`). Their sounds, the
//! flash and the supply box come from the flight.

use game_core::meta::text::{RISE_SPEECH, ROB_SPEECH};

use super::{Overlay, overshoot, progress};
use crate::kit::prelude::*;

/// Both timelines rest on frame 1 and start on the one after it.
const FIRST_FRAME: f32 = 2.0;

/// A secret is on. The original turns the music down to a tenth of its volume meanwhile.
#[derive(Component)]
pub struct Secret {
    kind: Kind,
    /// Frame of the original's timeline.
    frame: f32,
    /// How much of the next tick has passed. Stays as it is while the flight waits.
    part: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Rise,
    Rob,
}

impl Kind {
    fn end(self) -> f32 {
        match self {
            Kind::Rise => 200.0,
            Kind::Rob => 156.0,
        }
    }
}

#[derive(Component)]
struct Speech;

#[derive(Component)]
struct Face;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(start)
        .add_systems(FixedUpdate, advance.run_if(free_to_play))
        .add_systems(Update, (interpolate.run_if(free_to_play), show).chain());
}

fn start(overlay: On<Overlay>, mut commands: Commands) {
    let (kind, art) = match *overlay {
        Overlay::Rise => (Kind::Rise, "secrets/rise.png"),
        Overlay::Rob => (Kind::Rob, "secrets/rob-panel.png"),
        Overlay::PlanetCrusher => return,
    };
    let info = art::info(art);
    let root = commands
        .spawn((
            Secret {
                kind,
                frame: FIRST_FRAME,
                part: 0.0,
            },
            Picture::new(art).alpha(0.0),
            at(0.0, 0.0, layer::RESULTS),
            DespawnOnExit(Route::Flight),
        ))
        .id();
    if let Some(field) = info.text_box("/text") {
        commands.spawn((Speech, Label::in_box(&field, ""), ChildOf(root)));
    }
    if let Some(place) = info.point("/face/at") {
        let scale = info
            .value("/face/scale")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(1.0) as f32;
        commands.spawn((
            Face,
            Picture::new("secrets/rob.png").alpha(0.0),
            rel(place.x, place.y, 1.0).with_scale(Vec3::splat(scale)),
            ChildOf(root),
        ));
    }
}

fn advance(mut commands: Commands, mut secrets: Query<(Entity, &mut Secret)>) {
    for (entity, mut secret) in &mut secrets {
        secret.frame += 1.0;
        if secret.frame >= secret.kind.end() {
            commands.entity(entity).despawn();
        }
    }
}

fn interpolate(clock: Res<Time<Fixed>>, mut secrets: Query<&mut Secret>) {
    for mut secret in &mut secrets {
        secret.part = clock.overstep_fraction();
    }
}

fn show(
    mut secrets: Query<(&Secret, &mut Picture, &mut Transform, &Children)>,
    mut speeches: Query<&mut Label, With<Speech>>,
    mut faces: Query<&mut Picture, (With<Face>, Without<Secret>)>,
) {
    for (secret, mut picture, mut transform, children) in &mut secrets {
        let time = secret.frame + secret.part;
        let leaving = progress(time, secret.kind.end() - 12.0, 12.0);
        let (alpha, letters) = match secret.kind {
            // One letter every two ticks from the start.
            Kind::Rise => (
                progress(time, FIRST_FRAME, 16.0) * (1.0 - leaving),
                (time - FIRST_FRAME) / 2.0,
            ),
            Kind::Rob => (1.0, rob_letters(time)),
        };
        if picture.tint.alpha() != alpha {
            picture.set_alpha(alpha);
        }
        if secret.kind == Kind::Rob {
            let place = picture.info.point("/stage").unwrap_or_default();
            let hidden = place.y + picture.info.size.y;
            let there = overshoot(progress(time, FIRST_FRAME, 12.0)) - leaving * leaving;
            *transform = at(place.x, place.y - hidden * (1.0 - there), layer::RESULTS);
        }
        let speech = match secret.kind {
            Kind::Rise => RISE_SPEECH,
            Kind::Rob => ROB_SPEECH,
        };
        for &child in children {
            if let Ok(mut label) = speeches.get_mut(child) {
                let text: String = speech.chars().take(letters.max(0.0) as usize).collect();
                Label::set(&mut label, text);
                if label.color.alpha() != alpha {
                    label.set_alpha(alpha);
                }
            }
            if let Ok(mut face) = faces.get_mut(child) {
                // The connection flickers before it stands.
                let lost = time < 11.0 || (time < 20.0 && (time as u32 / 2) % 2 == 1);
                let alpha = if lost { 0.15 } else { 1.0 };
                let frame = usize::from(rob_talks(time) && (time as u32 / 3).is_multiple_of(2));
                if face.frame != frame || face.tint.alpha() != alpha {
                    face.frame = frame;
                    face.set_alpha(alpha);
                }
            }
        }
    }
}

/// The spans of the label "talk": "Location confirmed..." and "sending supplies".
const ROB_TALKS: [(f32, f32); 2] = [(43.0, 77.0), (91.0, 122.0)];

fn rob_talks(time: f32) -> bool {
    ROB_TALKS
        .iter()
        .any(|&(from, until)| (from..until).contains(&time))
}

/// His words appear while he says them.
fn rob_letters(time: f32) -> f32 {
    let first = ROB_SPEECH.find("sending").unwrap_or(0) as f32;
    let rest = ROB_SPEECH.chars().count() as f32 - first;
    let [(a, b), (c, d)] = ROB_TALKS;
    first * progress(time, a, b - a) + rest * progress(time, c, d - c)
}

#[cfg(test)]
pub(super) mod tests {
    use super::{super::tests::*, *};
    use crate::kit::input::Focus;

    pub fn secret() -> Secret {
        Secret {
            kind: Kind::Rise,
            frame: FIRST_FRAME,
            part: 0.0,
        }
    }

    /// The flight behind a secret stops in the same cases, and both count on their own.
    #[test]
    fn a_secret_waits_for_the_player() {
        let mut app = app(shop());
        app.add_systems(FixedUpdate, advance.run_if(free_to_play));
        let entity = app.world_mut().spawn(secret()).id();
        let passes = |app: &mut App| {
            let frame = |app: &App| app.world().get::<Secret>(entity).unwrap().frame;
            let before = frame(app);
            for _ in 0..10 {
                app.update();
            }
            frame(app) - before
        };
        passes(&mut app);
        assert!(passes(&mut app) >= 9.0);

        app.insert_resource(Focus(false));
        assert_eq!(passes(&mut app), 0.0);
        app.insert_resource(Focus(true));
        assert!(passes(&mut app) >= 9.0);

        let window = app
            .world_mut()
            .spawn((Modal, at(0.0, 0.0, layer::OPTIONS)))
            .id();
        assert_eq!(passes(&mut app), 0.0);
        app.world_mut().despawn(window);
        app.world_mut().resource_mut::<Curtain>().close_early();
        assert_eq!(passes(&mut app), 0.0);
    }

    #[test]
    fn rob_types_while_he_talks() {
        assert_eq!(rob_letters(42.0), 0.0);
        let sentence = |time| ROB_SPEECH.get(..rob_letters(time) as usize);
        assert_eq!(sentence(80.0), Some("Location confirmed... "));
        assert_eq!(sentence(122.0), Some(ROB_SPEECH));
    }
}
