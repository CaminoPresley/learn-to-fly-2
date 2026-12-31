//! The screen after a story or classic outro (`!Endgame/endgame_body.as`): the days it took, the
//! reward and the new modes, one step after the other.
//!
//! Every step runs for as long as in the original and then waits. A click, or the space bar,
//! completes the step or goes on to the next.

use game_core::flight::GameMode;

use super::{GoOn, board::noise, overshoot, progress, stage_wide};
use crate::kit::prelude::*;

/// Ticks of the steps, from their first frame to their "done": 1-28, 29-56, 57-85 and 86-114.
const LENGTHS: [f32; 4] = [27.0, 27.0, 28.0, 28.0];
/// The points are paid on frame 41, 12 ticks into the second step.
const PAY: f32 = 12.0;
/// Tick of the third step on which the stamp lands.
const LANDS: f32 = 6.0;
/// Ticks in which a row of the reward counts up.
const COUNT: f32 = 10.0;

const BOARD: &str = "ending/board.png";
const CONFETTI: [&str; 6] = [
    "#e8483b", "#f2b632", "#4fa3d9", "#5fb548", "#f7f3e3", "#8f63b8",
];

#[derive(Resource)]
struct Show {
    step: usize,
    /// Ticks into the step.
    time: f32,
    /// Steps to show. Without new modes the last two are left out (frame 67).
    steps: usize,
    /// Ticks since the screen came up.
    age: f32,
}

#[derive(Component)]
struct Board;

/// The parts that come up with a step.
#[derive(Component)]
enum Part {
    /// Line of the reward by position and value.
    Reward(usize, i64),
    Comment,
    Unlocked,
    Stamp,
    /// Shown while a step waits.
    Hint,
    Done,
}

/// A piece of paper, by number.
#[derive(Component)]
struct Confetti(u32);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::Ending), open).add_systems(
        Update,
        (go_on, run_clock, show, let_it_rain)
            .chain()
            .run_if(in_state(Route::Ending))
            .run_if(resource_exists::<Show>),
    );
}

fn open(mut commands: Commands, session: Res<Session>) {
    let Some(ending) = session.ending() else {
        return;
    };
    let on_exit = || DespawnOnExit(Route::Ending);
    let backdrop = if ending.mode == GameMode::Classic {
        "ending/classic.png"
    } else {
        "ending/story.png"
    };
    commands.spawn((Picture::new(backdrop), at(0.0, 0.0, 0.0), on_exit()));
    commands.spawn((stage_wide(1.0), on_exit()));
    for number in 0..70 {
        let color = CONFETTI[number as usize % CONFETTI.len()];
        commands.spawn((
            Confetti(number),
            Sprite::from_color(
                Srgba::hex(color).unwrap_or(Srgba::WHITE),
                vec2(5.0, 8.0) * (0.7 + 0.6 * noise(number, 0)),
            ),
            at(-20.0, -20.0, 5.0),
            on_exit(),
        ));
    }

    let info = art::info(BOARD);
    let board = commands
        .spawn((
            Board,
            Picture::new(BOARD),
            at(0.0, -STAGE.y, 20.0),
            on_exit(),
        ))
        .id();
    let mut write = |path: &str, text: &str, part: Option<Part>| {
        let Some(field) = info.text_box(path) else {
            error!("{BOARD} has no text field {path}");
            return;
        };
        let mut label = commands.spawn((Label::in_box(&field, text), ChildOf(board)));
        if let Some(part) = part {
            label.insert((part, Visibility::Hidden));
        }
    };
    write(
        "/title",
        &format!("{} complete!", ending.mode_title()),
        None,
    );
    write(
        "/days",
        &format!("It took you {}", ending.days_text()),
        None,
    );
    write("/points_heading", "Bonus Points", None);
    let rewards = [
        ending.days_reward,
        ending.challenges_reward,
        ending.total_reward(),
    ];
    for (row, points) in rewards.into_iter().enumerate() {
        write(&format!("/rows/{row}"), "", Some(Part::Reward(row, points)));
    }
    write("/comment", ending.comment, Some(Part::Comment));
    write("/unlocked", "", Some(Part::Unlocked));

    let done = info.point("/done").unwrap_or(vec2(150.0, 360.0));
    let hint = art::info("ui/button-done.png");
    let middle = done + hint.size / 2.0 - hint.anchor;
    commands.spawn((
        Part::Hint,
        Label::new("Click to continue")
            .font(Font::UiMedium)
            .size(15.0)
            .color(Color::srgb_u8(0xff, 0xf0, 0xcf))
            .align(Align::Center),
        rel(middle.x, middle.y, 1.0),
        Visibility::Hidden,
        ChildOf(board),
    ));
    commands.spawn((
        Part::Done,
        button("ui/button-done.png"),
        rel(done.x, done.y, 2.0),
        Visibility::Hidden,
        ChildOf(board),
    ));
    if ending.unlocks_modes {
        commands.spawn((
            Part::Stamp,
            Picture::new("ending/unlocked.png").alpha(0.0),
            at(118.0, 92.0, 30.0),
            on_exit(),
        ));
    }
    commands.insert_resource(Show {
        step: 0,
        time: 0.0,
        steps: if ending.unlocks_modes { 4 } else { 2 },
        age: 0.0,
    });
}

impl Show {
    fn is_waiting(&self) -> bool {
        self.time >= LENGTHS[self.step]
    }

    fn is_last(&self) -> bool {
        self.step + 1 == self.steps
    }

    /// Ticks since `step` began; negative before that and huge after its end.
    fn since(&self, step: usize) -> f32 {
        match self.step.cmp(&step) {
            std::cmp::Ordering::Less => -1.0,
            std::cmp::Ordering::Equal => self.time,
            std::cmp::Ordering::Greater => f32::MAX,
        }
    }
}

fn go_on(
    mut commands: Commands,
    ask: GoOn,
    buttons: Query<&Hotspot, With<Part>>,
    mut session: ResMut<Session>,
    mut show: ResMut<Show>,
    mut pressed: Local<bool>,
) {
    // The button reacts when the mouse is let go, like all of them.
    let over = buttons.iter().any(|button| button.over);
    if ask.pointer.pressed {
        *pressed = over;
    }
    let released = ask.pointer.released && over && std::mem::take(&mut *pressed);
    if !released && !ask.asked() {
        return;
    }
    if !show.is_waiting() {
        show.time = LENGTHS[show.step];
        return;
    }
    commands.play_sfx_with("Click", 0.8);
    if !show.is_last() {
        show.step += 1;
        show.time = 0.0;
    } else if let Err(why) = session.finish_ending() {
        debug!("the ending is over already: {why}");
    }
}

fn run_clock(
    mut commands: Commands,
    time: Res<Time>,
    modals: Query<(), With<Modal>>,
    curtain: Res<Curtain>,
    mut session: ResMut<Session>,
    mut show: ResMut<Show>,
) {
    let ticks = time.delta_secs() * TICKS_PER_SECOND as f32;
    show.age += ticks;
    if !modals.is_empty() || !curtain.is_open() {
        return;
    }
    let (step, before) = (show.step, show.time);
    show.time += ticks;
    let passes = |tick: f32| before < tick && show.time >= tick;
    match step {
        1 => {
            for row in 0..3 {
                if passes(row_start(row)) {
                    commands.play_sfx_with("beep1", 0.6);
                }
            }
        }
        2 if passes(LANDS) => commands.play_sfx("STORYOUTRO_dramaticHit"),
        3 if passes(1.0) => commands.play_sfx("pop1"),
        _ => {}
    }
    // Also when the step was completed by a click.
    if (step == 1 && show.time >= PAY || step > 1)
        && session.ending().is_some_and(|ending| !ending.claimed)
    {
        session.claim_ending();
    }
}

/// Tick of the second step on which a row starts.
fn row_start(row: usize) -> f32 {
    1.0 + 6.0 * row as f32
}

type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Part,
        &'static mut Visibility,
        &'static mut Transform,
        Option<&'static mut Label>,
        Option<&'static mut Picture>,
    ),
    Without<Board>,
>;

fn show(
    show: Res<Show>,
    mut boards: Query<(&Picture, &mut Transform), With<Board>>,
    mut parts: Pieces,
) {
    let there = overshoot(progress(show.since(0), 0.0, 18.0));
    // The stamp makes the board jump.
    let hit = show.since(2) - LANDS;
    let shake = if (0.0..8.0).contains(&hit) {
        (hit * 2.4).sin() * (8.0 - hit) * 0.5
    } else {
        0.0
    };
    for (picture, mut transform) in &mut boards {
        let place = picture.info.point("/stage").unwrap_or_default();
        *transform = at(
            place.x + shake,
            place.y - (STAGE.y + 20.0) * (1.0 - there),
            20.0,
        );
    }
    for (part, mut visibility, mut transform, label, picture) in &mut parts {
        let (shown, text) = match part {
            Part::Reward(row, points) => {
                let age = show.since(1) - row_start(*row);
                let share = f64::from(progress(age, 0.0, COUNT));
                let count = (*points as f64 * share).round() as i64;
                (age >= 0.0, Some(count.to_string()))
            }
            Part::Comment => {
                let age = show.since(1) - row_start(3);
                if let Some(mut label) = label {
                    label.set_alpha(progress(age, 0.0, 8.0));
                }
                visibility.set_if_neq(visible(age >= 0.0));
                continue;
            }
            Part::Unlocked => {
                let text = match show.step {
                    0..2 => "",
                    2 => "Classic Mode is unlocked!",
                    _ => "Classic Mode is unlocked!\nArcade Mode is unlocked!",
                };
                let shown = show.since(2) >= LANDS;
                (shown, Some(text.to_owned()))
            }
            Part::Stamp => {
                let landed = progress(show.since(2), 0.0, LANDS);
                transform.scale = Vec3::splat(3.0 - 2.0 * landed * landed);
                transform.rotation = turned(-9.0);
                if let Some(mut picture) = picture
                    && picture.tint.alpha() != landed
                {
                    picture.set_alpha(landed);
                }
                (landed > 0.0, None)
            }
            Part::Hint => {
                if let Some(mut label) = label {
                    label.set_alpha(0.65 + 0.35 * (show.age * 0.13).sin());
                }
                visibility.set_if_neq(visible(show.is_waiting() && !show.is_last()));
                continue;
            }
            Part::Done => (show.is_waiting() && show.is_last(), None),
        };
        visibility.set_if_neq(visible(shown));
        if let (Some(text), Some(mut label)) = (text, label) {
            Label::set(&mut label, text);
        }
    }
}

fn visible(shown: bool) -> Visibility {
    if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn let_it_rain(show: Res<Show>, mut pieces: Query<(&Confetti, &mut Transform)>) {
    const PERIOD: f32 = STAGE.y + 60.0;
    for (&Confetti(number), mut transform) in &mut pieces {
        let speed = 1.6 + 2.2 * noise(number, 1);
        // Some pieces are above the stage when it starts, the others come in time.
        let fallen = show.age * speed + PERIOD * (0.6 - noise(number, 2) * 1.2);
        if fallen < 0.0 {
            continue;
        }
        let sway = (show.age * 0.09 + 6.3 * noise(number, 3)).sin();
        *transform = at(
            STAGE.x * noise(number, 4) + 14.0 * sway,
            fallen % PERIOD - 30.0,
            // Some of it falls in front of the board.
            if number.is_multiple_of(5) { 25.0 } else { 5.0 },
        )
        .with_rotation(turned(show.age * (noise(number, 5) - 0.5) * 16.0))
        .with_scale(vec3(
            1.0,
            (show.age * 0.2 + number as f32).cos().abs().max(0.15),
            1.0,
        ));
    }
}
