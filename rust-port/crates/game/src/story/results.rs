//! The results of a day (`!Result/results.as`, `results_noDes.as`, `results_arcade.as`) with their
//! pages for new challenges and Bonus Points.
//!
//! The original's clocks are kept: a row counts for 20 ticks and starts 10 after the one above it,
//! the total follows on frame 146, challenges come in every 20 ticks from frame 204. Everything is
//! counted from the frame on which the paper has arrived; what the first frames of the original
//! showed isn't in its scripts.

use game_core::flight::GameMode;
use game_core::meta::results::{Results, ResultsPage};

use super::{GoOn, overshoot, progress, stage_wide};
use crate::kit::prelude::*;

/// Frame on which this port's animation starts.
const START: f32 = 40.0;
/// Frame of "80": the rows start counting.
const COUNT: f32 = 80.0;
/// Frame of the label "result": everything has its final value, the total counts.
const RESULT: f32 = 146.0;
/// Frames between turning to the challenges and the first line, 165 to 204.
const TURN: f32 = 39.0;
/// Ticks per challenge, and after a click.
const PACE: f32 = 20.0;
const FAST_PACE: f32 = 3.0;
/// Ticks a page takes to slide in or out.
const SLIDE: f32 = 12.0;

/// z on the page.
const STAMP: f32 = 5.0;

/// The state of the whole screen.
#[derive(Resource)]
struct Sheet {
    page: ResultsPage,
    /// Playhead of the current page in ticks.
    time: f32,
    /// The player didn't want to watch the rows count.
    skipped: bool,
    /// Challenges listed so far and the ticks until the next one.
    listed: usize,
    wait: f32,
    pace: f32,
    paper: Entity,
}

#[derive(Component)]
enum Live {
    Value(usize),
    Cash(usize),
    Meter(usize),
    Record { row: usize, since: Option<f32> },
    Total,
    Continue,
    Name(usize),
    Icon(usize),
    Reward(usize),
    GrandTotal,
    Points,
}

/// A page sliding away.
#[derive(Component)]
struct Leaving(f32);

#[derive(Component)]
struct Dim;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::Results), open).add_systems(
        Update,
        (go_on, run_clock, slide, fill)
            .chain()
            .run_if(in_state(Route::Results))
            .run_if(resource_exists::<Sheet>),
    );
}

fn open(mut commands: Commands, session: Res<Session>) {
    let Some(results) = session.results() else {
        return;
    };
    commands.spawn((
        Dim,
        Picture::new("ui/dim.png").size(STAGE).alpha(0.0),
        at(0.0, 0.0, layer::RESULTS),
        DespawnOnExit(Route::Results),
    ));
    commands.spawn((stage_wide(layer::RESULTS), DespawnOnExit(Route::Results)));
    let paper = figures_page(&mut commands, results);
    commands.insert_resource(Sheet {
        page: ResultsPage::Figures,
        time: START,
        skipped: false,
        listed: 0,
        wait: 0.0,
        pace: PACE,
        paper,
    });
}

/// The sheet of a page, outside of the stage until [`slide`] moves it.
fn sheet(commands: &mut Commands, art: &str) -> Entity {
    let place = art::info(art).point("/stage").unwrap_or_default();
    commands
        .spawn((
            Picture::new(art),
            at(place.x, place.y - STAGE.y, layer::RESULTS + 10.0),
            DespawnOnExit(Route::Results),
        ))
        .id()
}

fn field(
    commands: &mut Commands,
    page: Entity,
    art: &str,
    path: &str,
    text: &str,
    live: Option<Live>,
) {
    let Some(field) = art::info(art).text_box(path) else {
        error!("{art} has no text field {path}");
        return;
    };
    let mut label = commands.spawn((Label::in_box(&field, text), ChildOf(page)));
    if let Some(live) = live {
        label.insert(live);
    }
}

fn figures_page(commands: &mut Commands, results: &Results) -> Entity {
    let (art, title) = match results.mode {
        GameMode::Story => ("results/story.png", format!("Day {}", results.day)),
        GameMode::Classic => ("results/classic.png", format!("Day {}", results.day)),
        GameMode::Arcade => ("results/arcade.png", "Your score".to_owned()),
    };
    let info = art::info(art);
    let page = sheet(commands, art);
    field(commands, page, art, "/title", &title, None);
    field(commands, page, art, "/total", "", Some(Live::Total));
    field(
        commands,
        page,
        art,
        "/continue",
        "Click to continue",
        Some(Live::Continue),
    );
    for row in 0..results.rows.len() {
        let path = format!("/rows/{row}");
        field(
            commands,
            page,
            art,
            &format!("{path}/value"),
            "",
            Some(Live::Value(row)),
        );
        field(
            commands,
            page,
            art,
            &format!("{path}/cash"),
            "",
            Some(Live::Cash(row)),
        );
        let meter: Vec<f32> = info
            .value(&format!("{path}/meter"))
            .and_then(|value| serde_json::from_value(value.clone()).ok())
            .unwrap_or_default();
        if let [x, y, width, height] = meter[..] {
            commands.spawn((
                Live::Meter(row),
                Picture::new("results/meter.png")
                    .size(vec2(width, height))
                    .crop(Rect::new(0.0, 0.0, 0.0, height)),
                rel(x, y, 1.0),
                ChildOf(page),
            ));
        }
        if let Some(place) = info.point(&format!("{path}/record")) {
            // Moved off the value and the end of the meter.
            commands.spawn((
                Live::Record { row, since: None },
                Picture::new("results/record.png").alpha(0.0),
                rel(place.x + 27.0, place.y - 6.0, STAMP),
                ChildOf(page),
            ));
        }
    }
    page
}

fn challenges_page(commands: &mut Commands) -> Entity {
    const ART: &str = "results/challenges.png";
    /// Room for the icon in front of the name.
    const ICON: f32 = 30.0;
    let info = art::info(ART);
    let page = sheet(commands, ART);
    let corner = info.point("/rows/at").unwrap_or_default();
    let number = |path, usual: f32| {
        info.value(path)
            .and_then(serde_json::Value::as_f64)
            .map_or(usual, |value| value as f32)
    };
    let step = number("/rows/step", 30.0);
    for row in 0..number("/rows/count", 6.0) as usize {
        let place = corner + Vec2::Y * step * row as f32;
        for (path, live, indent) in [
            ("/rows/name", Live::Name(row), ICON),
            ("/rows/reward", Live::Reward(row), 0.0),
        ] {
            let Some(field) = info.text_box(path) else {
                continue;
            };
            let (label, mut transform) = Label::in_box(&field, "");
            transform.translation += rel(place.x + indent, place.y, 0.0).translation;
            commands.spawn((live, label, transform, ChildOf(page)));
        }
        commands.spawn((
            Live::Icon(row),
            Picture::new("boards/challenge-icons.png").alpha(0.0),
            rel(place.x + 19.0, place.y + 14.0, 1.0).with_scale(Vec3::splat(0.5)),
            ChildOf(page),
        ));
    }
    field(commands, page, ART, "/total", "", Some(Live::GrandTotal));
    page
}

fn points_page(commands: &mut Commands) -> Entity {
    const ART: &str = "results/bonus-points.png";
    let page = sheet(commands, ART);
    field(commands, page, ART, "/points", "0", Some(Live::Points));
    field(
        commands,
        page,
        ART,
        "/continue",
        "Click to continue",
        Some(Live::Continue),
    );
    page
}

fn go_on(
    mut commands: Commands,
    ask: GoOn,
    mut session: ResMut<Session>,
    mut sheet: ResMut<Sheet>,
    live: Query<(Entity, &ChildOf), With<Live>>,
) {
    if !ask.asked() {
        return;
    }
    match sheet.page {
        ResultsPage::Figures if sheet.time < RESULT => {
            sheet.skipped = true;
            sheet.time = RESULT;
            return;
        }
        ResultsPage::Challenges => {
            let all = session
                .results()
                .map_or(0, |results| results.challenges.len());
            if sheet.listed < all {
                sheet.pace = FAST_PACE;
                sheet.wait = sheet.wait.min(FAST_PACE);
                return;
            }
        }
        _ => {}
    }
    if let Err(why) = session.next_results_page() {
        debug!("the results are over already: {why}");
        return;
    }
    let Some(page) = session.results().map(|results| results.page) else {
        // On the way to the shop: `stopBgm`, while the transition closes.
        commands.stop_music();
        return;
    };
    commands.entity(sheet.paper).insert(Leaving(0.0));
    // It keeps its figures on the way out.
    for (part, page) in &live {
        if page.parent() == sheet.paper {
            commands.entity(part).remove::<Live>();
        }
    }
    sheet.paper = match page {
        ResultsPage::Challenges => challenges_page(&mut commands),
        ResultsPage::BonusPoints => points_page(&mut commands),
        ResultsPage::Figures => return,
    };
    sheet.page = page;
    sheet.time = 0.0;
    sheet.wait = TURN;
}

fn run_clock(
    mut commands: Commands,
    time: Res<Time>,
    session: Res<Session>,
    modals: Query<(), With<Modal>>,
    mut sheet: ResMut<Sheet>,
    mut dims: Query<&mut Picture, With<Dim>>,
) {
    if !modals.is_empty() {
        return;
    }
    let ticks = time.delta_secs() * TICKS_PER_SECOND as f32;
    sheet.time += ticks;
    if sheet.page == ResultsPage::Challenges {
        let all = session
            .results()
            .map_or(0, |results| results.challenges.len());
        sheet.wait -= ticks;
        if sheet.listed < all && sheet.wait <= 0.0 {
            sheet.listed += 1;
            sheet.wait += sheet.pace;
            commands.play_sfx_with("Click", 0.7);
        }
    }
    for mut dim in &mut dims {
        if dim.tint.alpha() < 0.9 {
            let alpha = (dim.tint.alpha() + ticks * 0.07).min(0.9);
            dim.set_alpha(alpha);
        }
    }
}

/// Drops the current page in from above and lets the last one go.
fn slide(
    mut commands: Commands,
    time: Res<Time>,
    sheet: Res<Sheet>,
    mut pages: Query<(Entity, &Picture, &mut Transform, Option<&mut Leaving>)>,
) {
    for (entity, picture, mut transform, leaving) in &mut pages {
        let place = picture.info.point("/stage").unwrap_or_default();
        if let Some(mut leaving) = leaving {
            leaving.0 += time.delta_secs() * TICKS_PER_SECOND as f32;
            let gone = progress(leaving.0, 0.0, SLIDE);
            *transform = at(
                place.x - STAGE.x * 1.05 * gone * gone,
                place.y,
                layer::RESULTS + 5.0,
            )
            .with_rotation(turned(-6.0 * gone));
            if gone >= 1.0 {
                commands.entity(entity).despawn();
            }
        } else if entity == sheet.paper {
            let start = if sheet.page == ResultsPage::Figures {
                START
            } else {
                4.0
            };
            let mut there = overshoot(progress(sheet.time, start, SLIDE * 1.5));
            if sheet.skipped && sheet.page == ResultsPage::Figures {
                there = 1.0;
            }
            *transform = at(
                place.x,
                place.y - STAGE.y * (1.0 - there),
                layer::RESULTS + 10.0,
            );
        }
    }
}

fn fill(
    session: Res<Session>,
    mut sheet: ResMut<Sheet>,
    mut commands: Commands,
    clock: Res<Time>,
    mut live: Query<(
        &mut Live,
        &mut Transform,
        Option<&mut Label>,
        Option<&mut Picture>,
    )>,
) {
    // While the transition closes the last state stays.
    let Some(results) = session.results() else {
        return;
    };
    let time = sheet.time;
    let counting = (time - COUNT).max(0.0) as u32;
    let done = time >= RESULT;
    let tick = if done { u32::MAX } else { counting };
    for (mut live, mut transform, mut label, picture) in &mut live {
        let mut write = |text: String| {
            if let Some(label) = &mut label {
                Label::set(label, text);
            }
        };
        match &mut *live {
            Live::Value(row) => {
                let (figure, unit) = (&results.rows[*row], unit(results, *row));
                let value = if time < COUNT {
                    String::new()
                } else {
                    figure.value_text(tick)
                };
                write(if value.is_empty() {
                    value
                } else {
                    format!("{value} {unit}").trim_end().to_owned()
                });
            }
            // Zeros from frame 70 on.
            Live::Cash(row) => write(if time < COUNT - 10.0 {
                String::new()
            } else {
                results.rows[*row].cash_text(tick)
            }),
            Live::Meter(row) => {
                let Some(mut picture) = picture else { continue };
                let share = if time < COUNT {
                    0.0
                } else {
                    f32::from(results.rows[*row].meter(tick) - 1) / 399.0
                };
                let size = picture.info.size;
                let crop = Rect::new(0.0, 0.0, size.x * share, size.y);
                if picture.crop != Some(crop) {
                    picture.crop = Some(crop);
                }
            }
            Live::Record { row, since } => {
                let full = time >= COUNT && results.rows[*row].meter(tick) == 400;
                if full && since.is_none() {
                    *since = Some(time);
                    commands.play_sfx_with("pop1", 0.8);
                }
                let Some(mut picture) = picture else { continue };
                let landed = since.map_or(0.0, |since| progress(time, since, 5.0));
                if picture.tint.alpha() != landed {
                    picture.set_alpha(landed);
                }
                transform.scale = Vec3::splat(2.0 - landed * landed);
            }
            Live::Total => write(if done {
                // A click shows the full total at once.
                let shown = if sheet.skipped { 20.0 } else { time - RESULT };
                results.total_text(shown as u32)
            } else {
                String::new()
            }),
            Live::Continue => {
                let ready = match sheet.page {
                    ResultsPage::Figures => time >= RESULT + 20.0,
                    _ => time >= 40.0,
                };
                if let Some(mut label) = label {
                    let alpha = if ready {
                        0.65 + 0.35 * (clock.elapsed_secs() * 4.0).sin()
                    } else {
                        0.0
                    };
                    if label.color.alpha() != alpha {
                        label.set_alpha(alpha);
                    }
                }
            }
            // The newest challenge is on top and pushes the others down.
            Live::Name(row) => write(
                line(&sheet, results, *row)
                    .map_or_else(String::new, |at| results.challenges[at].name.to_owned()),
            ),
            Live::Reward(row) => {
                write(line(&sheet, results, *row).map_or_else(String::new, |at| {
                    format!("{} $", results.challenges[at].reward)
                }))
            }
            Live::Icon(row) => {
                let Some(mut picture) = picture else { continue };
                let shown = line(&sheet, results, *row).map(|at| results.challenges[at].index);
                let alpha = f32::from(u8::from(shown.is_some()));
                let frame = shown.unwrap_or(0);
                if picture.frame != frame || picture.tint.alpha() != alpha {
                    picture.frame = frame;
                    picture.set_alpha(alpha);
                }
                if *row == 0 {
                    let fresh = 1.0 - ((sheet.pace - sheet.wait) / 8.0).clamp(0.0, 1.0);
                    transform.scale = Vec3::splat(0.5 + 0.4 * fresh);
                }
            }
            Live::GrandTotal => {
                write(format!("{} $", results.grand_total(sheet.listed)));
                let fresh = if sheet.listed == 0 {
                    0.0
                } else {
                    1.0 - ((sheet.pace - sheet.wait) / 8.0).clamp(0.0, 1.0)
                };
                transform.scale = Vec3::splat(1.0 + 0.25 * fresh);
            }
            Live::Points => {
                let shown = (time - SLIDE * 1.5).max(0.0) as u32;
                let points = if time < SLIDE * 1.5 {
                    0
                } else {
                    results.bonus_points_shown(shown)
                };
                write(points.to_string());
            }
        }
    }
    // Nothing to be pushed any more: let the last bump end.
    if sheet.page == ResultsPage::Challenges && sheet.listed >= results.challenges.len() {
        sheet.pace = PACE;
    }
}

/// Which challenge is on `row` of the list.
fn line(sheet: &Sheet, results: &Results, row: usize) -> Option<usize> {
    let at = sheet.listed.checked_sub(row + 1)?;
    (at < results.challenges.len()).then_some(at)
}

fn unit(results: &Results, row: usize) -> &'static str {
    use game_core::meta::results::Figure;
    match results.rows[row].figure {
        Figure::Distance | Figure::Altitude => "ft",
        Figure::Duration => "s",
        Figure::Speed => "mph",
        // The bounty, which is no share of anything.
        Figure::Destruction => "",
    }
}
