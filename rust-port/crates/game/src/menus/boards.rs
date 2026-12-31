//! The challenge board of the shop (`scripts/Main timeline.as` L7939-L8086) and the medal box
//! (L389-L414, `Library/!Medals/box.as`).
use game_core::meta::{ChallengeCard, medals::MedalView, options::KeyCode as FlashKey};

use crate::kit::prelude::*;

/// Ticks for the lid of the medal box to open.
const LID_TICKS: f32 = 26.0;

/// Opens the challenge board over the shop.
#[derive(Event)]
pub(super) struct OpenChallenges;

#[derive(Component)]
pub(super) struct ChallengeBoard;

#[derive(Component)]
struct Tile(ChallengeCard);

#[derive(Component)]
struct Medal(MedalView);

/// The words about what the mouse is over.
#[derive(Component)]
struct Details;

#[derive(Component)]
struct Lid(f32);

pub(super) fn plugin(app: &mut App) {
    app.add_observer(open_challenges)
        .add_systems(OnEnter(Route::Medals), spawn_medals)
        .add_systems(
            Update,
            (
                show_challenge,
                (show_medal, open_lid).run_if(in_state(Route::Medals)),
            ),
        );
}

fn cells(info: &art::ArtInfo) -> impl Fn(usize) -> Vec2 + use<> {
    let first = info.point("/cells/at").unwrap_or_default();
    let step = info.point("/cells/step").unwrap_or_default();
    let columns = info
        .value("/cells/columns")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1)
        .max(1) as usize;
    move |index| first + step * Vec2::new((index % columns) as f32, (index / columns) as f32)
}

fn open_challenges(
    _: On<OpenChallenges>,
    mut commands: Commands,
    session: Res<Session>,
    route: Res<State<Route>>,
) {
    const NAME: &str = "boards/challenges.png";
    let info = art::info(NAME);
    let root = commands
        .spawn((
            DespawnOnExit(*route.get()),
            ChallengeBoard,
            Modal,
            Picture::new(NAME),
            at(0.0, 0.0, layer::HUD),
        ))
        .id();
    if let Some(place) = info.point("/hint_art/stage") {
        commands.spawn((
            Picture::new("boards/challenge-hint.png"),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ));
    }
    let cell = cells(info);
    let icon = art::info("boards/challenge-tile.png")
        .point("/icon")
        .unwrap_or_default();
    for (order, card) in session.challenge_board().into_iter().enumerate() {
        let place = cell(order);
        let index = card.index;
        commands.spawn((
            Picture::new("boards/challenge-tile.png").frame(usize::from(card.done)),
            Hotspot::new(0.0, 0.0, 74.0, 54.0),
            Tile(card),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
            children![(
                Picture::new("boards/challenge-icons.png").frame(index),
                rel(icon.x, icon.y, 1.0),
            )],
        ));
    }
    let back = info.point("/back").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-back.png"),
            rel(back.x, back.y, 3.0),
            ChildOf(root),
        ))
        .observe(
            |_: On<Clicked>,
             mut commands: Commands,
             boards: Query<Entity, With<ChallengeBoard>>| {
                for board in &boards {
                    commands.entity(board).despawn();
                }
            },
        );
}

fn show_challenge(
    mut commands: Commands,
    boards: Query<Entity, With<ChallengeBoard>>,
    mut tiles: Query<(&Tile, &Hotspot, &mut Picture)>,
    details: Query<Entity, With<Details>>,
    mut shown: Local<Option<(Entity, Option<usize>)>>,
) {
    let Ok(board) = boards.single() else {
        *shown = None;
        return;
    };
    let mut over = None;
    for (tile, hotspot, mut picture) in &mut tiles {
        let frame = usize::from(tile.0.done) + 2 * usize::from(hotspot.over);
        if picture.frame != frame {
            picture.frame = frame;
        }
        if hotspot.over {
            over = Some(tile.0);
        }
    }
    let state = Some((board, over.map(|card| card.index)));
    // The last challenge stays on the note while the mouse is between two tiles.
    let first = shown.is_none_or(|(old, _)| old != board);
    if *shown == state || (over.is_none() && !first) {
        return;
    }
    *shown = state;
    for old in &details {
        commands.entity(old).despawn();
    }
    let holder = commands
        .spawn((
            Details,
            rel(0.0, 0.0, 2.0),
            Visibility::default(),
            ChildOf(board),
        ))
        .id();
    let info = art::info("boards/challenges.png");
    let mut write = |path: &str, text: String| {
        if let Some(field) = info.text_box(&format!("/hint/{path}")) {
            commands.spawn((Label::in_box(&field, text), ChildOf(holder)));
        }
    };
    let Some(card) = over else {
        write("name", "Challenges".to_owned());
        write(
            "description",
            "Point at a challenge to read about it.".to_owned(),
        );
        return;
    };
    write("name", card.name.to_owned());
    write("description", card.description.to_owned());
    write("difficulty", card.difficulty.to_owned());
    write(
        "reward",
        card.reward
            .map_or_else(String::new, |reward| format!("{reward} $")),
    );
    let first = info.point("/hint/stars").unwrap_or_default();
    for star in 0..5_u8 {
        commands.spawn((
            Picture::new("boards/star.png").frame(usize::from(star < card.stars)),
            rel(first.x + 17.0 * f32::from(star), first.y, 1.0),
            ChildOf(holder),
        ));
    }
}

/// The picture of a medal: the files are numbered from 1.
fn medal_art(index: usize) -> Option<&'static str> {
    art::find(&format!("medals/{:02}-", index + 1))
}

fn spawn_medals(mut commands: Commands, session: Res<Session>) {
    const NAME: &str = "boards/medals.png";
    let info = art::info(NAME);
    let root = commands
        .spawn((
            DespawnOnExit(Route::Medals),
            Picture::new(NAME),
            at(0.0, 0.0, 0.0),
        ))
        .id();
    let cell = cells(info);
    for view in session.medal_box() {
        let index = view.index;
        let Some(name) = medal_art(index) else {
            continue;
        };
        let place = cell(index);
        let picture = Picture::new(name).size(Vec2::splat(50.0));
        let picture = if view.earned {
            picture
        } else {
            picture.tint(Color::srgba(0.0, 0.0, 0.0, 0.35))
        };
        commands
            .spawn((
                picture,
                Hotspot::new(-26.0, -29.0, 53.0, 58.0),
                Medal(view),
                rel(place.x + 26.5, place.y + 29.0, 1.0),
                ChildOf(root),
            ))
            .observe(move |_: On<Clicked>, mut session: ResMut<Session>| {
                if let Err(refusal) = session.click_medal(index) {
                    warn!("can't click the medal: {refusal}");
                }
            });
    }
    if let Some(place) = info.point("/hint_art/stage") {
        commands.spawn((
            Picture::new("boards/medal-hint.png"),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ));
    }
    let back = info.point("/back").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-back.png"),
            rel(back.x, back.y, 3.0),
            ChildOf(root),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.back() {
                warn!("can't leave the medal box: {refusal}");
            }
        });
    if session.options().animations {
        let place = art::info("boards/medal-lid.png")
            .point("/stage")
            .unwrap_or_default();
        commands.spawn((
            Lid(0.0),
            Picture::new("boards/medal-lid.png"),
            rel(place.x, place.y, 4.0),
            ChildOf(root),
        ));
    }
}

/// The lid folds up towards its upper edge once the transition has uncovered it.
fn open_lid(
    mut commands: Commands,
    time: Res<Time<Real>>,
    curtain: Res<Curtain>,
    mut lids: Query<(Entity, &mut Lid, &mut Transform)>,
) {
    if !curtain.is_open() {
        return;
    }
    for (entity, mut lid, mut transform) in &mut lids {
        lid.0 += time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
        let part = (lid.0 / LID_TICKS).min(1.0);
        transform.scale.y = (part * std::f32::consts::FRAC_PI_2).cos().max(0.001);
        if part >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn show_medal(
    mut commands: Commands,
    roots: Query<(Entity, &Picture), (With<DespawnOnExit<Route>>, Without<ChildOf>)>,
    medals: Query<(&Medal, &Hotspot)>,
    details: Query<Entity, With<Details>>,
    mut shown: Local<Option<(Entity, Option<usize>)>>,
) {
    let Some((root, _)) = roots
        .iter()
        .find(|(_, picture)| picture.info.name == "boards/medals.png")
    else {
        return;
    };
    let over = medals
        .iter()
        .find(|(_, hotspot)| hotspot.over)
        .map(|(medal, _)| &medal.0);
    let state = Some((root, over.map(|view| view.index)));
    let first = shown.is_none_or(|(old, _)| old != root);
    if *shown == state || (over.is_none() && !first) {
        return;
    }
    *shown = state;
    for old in &details {
        commands.entity(old).despawn();
    }
    let place = art::info("boards/medals.png")
        .point("/hint_art/stage")
        .unwrap_or_default();
    let holder = commands
        .spawn((
            Details,
            rel(place.x, place.y, 2.0),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    let info = art::info("boards/medal-hint.png");
    let mut write = |path: &str, text: &str| {
        if let Some(field) = info.text_box(path) {
            commands.spawn((Label::in_box(&field, text), ChildOf(holder)));
        }
    };
    let Some(view) = over else {
        write("/name", "Medals");
        write("/description", "Point at a medal to see how to earn it.");
        return;
    };
    write("/name", view.name);
    write("/reward", &view.reward);
    write("/description", view.description);
    if !view.progress.is_empty() {
        write("/progress", &format!("Progress: {}", view.progress));
    }
    if let Some(name) = medal_art(view.index) {
        let picture = Picture::new(name).size(Vec2::splat(64.0));
        commands.spawn((
            if view.earned {
                picture
            } else {
                picture.tint(Color::srgba(0.0, 0.0, 0.0, 0.35))
            },
            rel(42.0, 42.0, 1.0),
            ChildOf(holder),
        ));
    }
}

pub(super) fn close_with_escape(
    mut commands: Commands,
    keys: Res<Keys>,
    modals: Query<(), With<Modal>>,
    boards: Query<Entity, With<ChallengeBoard>>,
) {
    if modals.iter().count() == 1 && keys.just_pressed().any(|key| key == FlashKey(27)) {
        for board in &boards {
            commands.entity(board).despawn();
        }
    }
}
