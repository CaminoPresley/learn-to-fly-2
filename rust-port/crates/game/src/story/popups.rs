//! Banners for medals and challenges, and the Bonus Points note
//! (`!System/!AchievementGet/achievement.as`, `BonusPointsNote.as`, `Main timeline.as` L922 and
//! L1522). They come up over any screen.

use game_core::meta::Popup;
use std::collections::VecDeque;

use super::{ForgetPopups, Secret, overshoot, player::Movie, progress};
use crate::kit::prelude::*;

/// Ticks a banner lives: the 136 frames of `achievement.as`.
const LIFE: f32 = 136.0;
const IN: f32 = 12.0;
const OUT: f32 = 12.0;
/// Distance of two banners (L1541).
const STEP: f32 = 65.0;
/// Ticks between banners that were earned in the same moment.
const APART: f32 = 8.0;

/// The note: ticks to come up, to count and to stay afterwards.
const NOTE_COUNT: f32 = 30.0;
const NOTE_STAY: f32 = 60.0;

/// Banners that wait for their turn.
#[derive(Resource, Default)]
pub(super) struct Waiting {
    pub(super) queue: VecDeque<Popup>,
    pause: f32,
}

#[derive(Component)]
struct Banner {
    age: f32,
    /// How many newer ones are above it, and the place on the way there.
    newer: usize,
    y: f32,
}

#[derive(Component)]
struct Halo;

#[derive(Component)]
struct Note {
    age: f32,
    /// Ticks since the total last changed.
    counted: f32,
    from: i64,
    to: i64,
    /// Total before the first gain of this note.
    start: i64,
}

#[derive(Component)]
enum NoteText {
    Total,
    Gain,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Waiting>()
        .add_observer(forget)
        .add_systems(
            Update,
            (
                in_view.pipe(collect),
                (move_banners, turn_halos, move_note)
                    .chain()
                    .run_if(in_view),
            )
                .chain(),
        );
}

/// The player would see a banner: no transition, tutorial or options window covers it.
fn in_view(attention: Attention) -> bool {
    attention.is_on(layer::POPUP)
}

fn forget(
    _: On<ForgetPopups>,
    mut commands: Commands,
    mut waiting: ResMut<Waiting>,
    shown: Query<Entity, Or<(With<Banner>, With<Note>)>>,
) {
    *waiting = Waiting::default();
    for entity in &shown {
        commands.entity(entity).despawn();
    }
}

fn collect(
    In(in_view): In<bool>,
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut session: ResMut<Session>,
    mut waiting: ResMut<Waiting>,
    mut banners: Query<&mut Banner>,
    mut notes: Query<&mut Note>,
    films: Query<(), Or<(With<Movie>, With<Secret>)>>,
) {
    waiting
        .queue
        .extend(session.bypass_change_detection().take_popups());
    // They would cover what the secrets have to say.
    if !in_view || !films.is_empty() {
        return;
    }
    waiting.pause -= ticks(&time);
    if waiting.pause > 0.0 {
        return;
    }
    let Some(popup) = waiting.queue.pop_front() else {
        return;
    };
    match popup {
        Popup::BonusPoints { before, gained } => {
            if let Some(mut note) = notes.iter_mut().find(|note| note.is_open()) {
                note.from = note.shown();
                note.to = before + gained;
                note.counted = 0.0;
            } else {
                spawn_note(&mut commands, before, gained);
            }
        }
        Popup::Medal { .. } | Popup::Challenge { .. } => {
            waiting.pause = APART;
            for mut banner in &mut banners {
                banner.newer += 1;
            }
            commands.play_sfx("pop1");
            spawn_banner(&mut commands, &popup);
        }
    }
}

fn ticks(time: &Time<Real>) -> f32 {
    (time.delta_secs() * TICKS_PER_SECOND as f32).min(3.0)
}

fn spawn_banner(commands: &mut Commands, popup: &Popup) {
    let (art, icon, name, description, reward) = match popup {
        Popup::Medal {
            index,
            name,
            description,
            reward,
        } => (
            "hud/popup-medal.png",
            medal_picture(*index),
            name,
            description,
            format!("{reward} BP"),
        ),
        Popup::Challenge {
            index,
            name,
            description,
            reward,
        } => (
            "hud/popup-challenge.png",
            Picture::new("boards/challenge-icons.png").frame(*index),
            name,
            description,
            format!("{reward} $"),
        ),
        Popup::BonusPoints { .. } => return,
    };
    let info = art::info(art);
    let place = info.point("/stage").unwrap_or_default();
    let banner = commands
        .spawn((
            Banner {
                age: 0.0,
                newer: 0,
                y: 0.0,
            },
            Picture::new(art),
            at(-info.size.x, place.y, layer::POPUP),
        ))
        .id();
    for (path, text) in [
        ("/name", (*name).to_owned()),
        ("/description", (*description).to_owned()),
        ("/reward", reward),
    ] {
        if let Some(mut field) = info.text_box(path) {
            // The longer descriptions of medals need two lines.
            let long = path == "/description" && text.chars().count() > 44;
            if long {
                field.size *= 0.84;
            }
            let (mut label, mut transform) = Label::in_box(&field, text);
            // Clear of the heading in the picture.
            if path != "/reward" && !long {
                transform.translation.y -= 2.0;
            }
            label.line_height = 1.0;
            commands.spawn((label, transform, ChildOf(banner)));
        }
    }
    let [x, y, width, height] = info
        .value("/icon")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or([10.0, 10.0, 40.0, 40.0]);
    let middle = vec2(x + width / 2.0, y + height / 2.0);
    if matches!(popup, Popup::Medal { .. }) {
        commands.spawn((
            Halo,
            Picture::new("hud/medal-flash.png").alpha(0.0),
            rel(middle.x, middle.y, 1.0),
            ChildOf(banner),
        ));
    }
    let scale = width / icon.info.size.max_element().max(1.0);
    commands.spawn((
        icon,
        rel(middle.x, middle.y, 2.0).with_scale(Vec3::splat(scale)),
        ChildOf(banner),
    ));
}

/// The files are numbered from 1 in the order of the medals.
fn medal_picture(index: usize) -> Picture {
    let prefix = format!("medals/{:02}-", index + 1);
    Picture::new(art::find(&prefix).unwrap_or("medals/01-milestone-1.png"))
}

fn move_banners(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut banners: Query<(Entity, &mut Banner, &Picture, &mut Transform)>,
) {
    let ticks = ticks(&time);
    for (entity, mut banner, picture, mut transform) in &mut banners {
        banner.age += ticks;
        if banner.age >= LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let target = banner.newer as f32 * STEP;
        banner.y += (target - banner.y) * (1.0 - 0.7f32.powf(ticks));
        let there = overshoot(progress(banner.age, 0.0, IN))
            - progress(banner.age, LIFE - OUT, OUT).powi(2) * 1.05;
        let place = picture.info.point("/stage").unwrap_or_default();
        let width = picture.info.size.x + 6.0;
        *transform = at(
            place.x - width * (1.0 - there),
            place.y + banner.y,
            layer::POPUP - banner.newer as f32 * 4.0,
        );
    }
}

fn turn_halos(
    time: Res<Time<Real>>,
    banners: Query<&Banner>,
    mut halos: Query<(&ChildOf, &mut Transform, &mut Picture), With<Halo>>,
) {
    for (parent, mut transform, mut picture) in &mut halos {
        let Ok(banner) = banners.get(parent.parent()) else {
            continue;
        };
        transform.rotate_z(-0.04 * ticks(&time));
        let grown = progress(banner.age, IN * 0.6, 14.0);
        transform.scale = Vec3::splat(0.35 + 0.35 * grown);
        let alpha = grown * (1.0 - 0.45 * progress(banner.age, 40.0, 60.0));
        if picture.tint.alpha() != alpha {
            picture.set_alpha(alpha);
        }
    }
}

impl Note {
    fn length(&self) -> f32 {
        NOTE_COUNT + NOTE_STAY
    }

    /// Not leaving yet, so another gain can join.
    fn is_open(&self) -> bool {
        self.counted < self.length()
    }

    fn shown(&self) -> i64 {
        let share = progress(self.counted, 6.0, NOTE_COUNT - 6.0);
        self.from + ((self.to - self.from) as f64 * f64::from(share)).round() as i64
    }
}

fn spawn_note(commands: &mut Commands, before: i64, gained: i64) {
    const ART: &str = "hud/bonus-points.png";
    let info = art::info(ART);
    let note = commands
        .spawn((
            Note {
                age: 0.0,
                counted: -IN,
                from: before,
                to: before + gained,
                start: before,
            },
            Picture::new(ART),
            at(0.0, STAGE.y + info.size.y, layer::POPUP + 5.0),
        ))
        .id();
    for (path, text) in [("/total", NoteText::Total), ("/gain", NoteText::Gain)] {
        if let Some(field) = info.text_box(path) {
            commands.spawn((text, Label::in_box(&field, ""), ChildOf(note)));
        }
    }
}

fn move_note(
    mut commands: Commands,
    time: Res<Time<Real>>,
    route: Res<State<Route>>,
    mut notes: Query<(Entity, &mut Note, &Picture, &mut Transform)>,
    mut texts: Query<(&ChildOf, &NoteText, &mut Label)>,
) {
    let ticks = ticks(&time);
    for (entity, mut note, picture, mut transform) in &mut notes {
        note.age += ticks;
        note.counted += ticks;
        let leaving = progress(note.counted, note.length(), OUT);
        if leaving >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let place = picture.info.point("/stage").unwrap_or_default();
        // Clear of the instruments and the button.
        let place = match route.get() {
            Route::Flight => vec2(424.0, place.y),
            Route::Ending => vec2(8.0, place.y),
            _ => place,
        };
        let hidden = STAGE.y + 10.0 - place.y;
        let there = overshoot(progress(note.age, 0.0, IN)) - leaving * leaving;
        *transform = at(
            place.x,
            place.y + hidden * (1.0 - there),
            layer::POPUP + 5.0,
        );
        for (parent, text, mut label) in &mut texts {
            if parent.parent() != entity {
                continue;
            }
            match text {
                NoteText::Total => Label::set(&mut label, note.shown().to_string()),
                NoteText::Gain => Label::set(&mut label, format!("{:+}", note.to - note.start)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::tests::*, *};
    use game_core::meta::medals::event::ACHIEVEMENT;

    fn count<T: Component>(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&T>().iter(world).count()
    }

    #[test]
    fn banners_wait_behind_a_window_and_end_with_the_game() {
        let mut game = shop();
        game.open_medals().unwrap();
        game.click_medal(ACHIEVEMENT).unwrap();
        let mut app = app(game);
        plugin(&mut app);
        let window = app
            .world_mut()
            .spawn((Modal, at(0.0, 0.0, layer::OPTIONS)))
            .id();
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(count::<Banner>(&mut app), 0);
        let waiting = app.world().resource::<Waiting>().queue.len();
        assert_eq!(waiting, 2);

        app.world_mut().despawn(window);
        app.update();
        assert_eq!(count::<Banner>(&mut app) + count::<Note>(&mut app), 1);

        app.world_mut().trigger(ForgetPopups);
        app.update();
        assert_eq!(count::<Banner>(&mut app) + count::<Note>(&mut app), 0);
        assert!(app.world().resource::<Waiting>().queue.is_empty());
    }
}
