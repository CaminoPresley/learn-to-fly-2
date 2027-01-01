//! The map between shop and flight, with its hint, the day's note and the next target
//! (`scripts/Library/!Stage/stage.as`, `stage_day.as`).
use game_core::{
    flight::config::GameMode,
    meta::{DayNote, MapBoard, options::KeyCode as FlashKey, story::OBSTACLES},
};

use super::Slide;
use crate::kit::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::Map), spawn);
}

fn spawn(mut commands: Commands, session: Res<Session>) {
    let Some(board) = session.map() else {
        return;
    };
    let name = if session.run().mode == GameMode::Classic {
        "map/background-classic.png"
    } else {
        "map/background.png"
    };
    let info = art::info(name);
    let root = commands
        .spawn((
            DespawnOnExit(Route::Map),
            Picture::new(name),
            at(0.0, 0.0, 0.0),
        ))
        .id();

    for (index, _) in board
        .destroyed
        .iter()
        .enumerate()
        .filter(|(_, gone)| **gone)
    {
        if let Some(place) = info.point(&format!("/obstacles/{index}")) {
            commands.spawn((
                Picture::new("map/cross.png"),
                rel(place.x, place.y, 1.0),
                ChildOf(root),
            ));
        }
    }
    poster(&mut commands, root, info, board);
    hint(&mut commands, root, info, board);
    if let Some(place) = info.point("/day/stage") {
        let note = commands
            .spawn((
                Picture::new("map/day.png"),
                rel(place.x, place.y, 2.0),
                ChildOf(root),
            ))
            .id();
        day(&mut commands, note, &board.day);
    }

    let fly = info.point("/fly").unwrap_or(Vec2::new(506.0, 440.0));
    let (picture, hotspot, frames) = button("ui/button-fly.png");
    commands
        .spawn((
            (picture, hotspot.key(FlashKey::SPACE).sound("beep2"), frames),
            rel(fly.x, fly.y, 5.0),
            ChildOf(root),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.launch() {
                warn!("can't fly: {refusal}");
            }
        });
    commands
        .spawn((
            button("ui/button-back.png"),
            rel(12.0, 10.0, 5.0),
            ChildOf(root),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.back() {
                warn!("can't go back to the shop: {refusal}");
            }
        });
}

fn poster(commands: &mut Commands, root: Entity, info: &art::ArtInfo, board: &MapBoard) {
    let (Some(target), Some(place)) = (board.target, info.point("/poster/stage")) else {
        return;
    };
    let layout = art::info("map/poster.png");
    let index = OBSTACLES
        .iter()
        .position(|obstacle| obstacle.name == target.name)
        .unwrap_or(0);
    let poster = commands
        .spawn((
            Picture::new("map/poster.png"),
            rel(place.x, place.y, 2.0),
            ChildOf(root),
        ))
        .id();
    if let Some(middle) = layout.point("/picture/at") {
        commands.spawn((
            Picture::new("map/target.png").frame(index),
            rel(middle.x, middle.y, 1.0),
            ChildOf(poster),
        ));
    }
    for (path, text) in [("/name", target.name), ("/text", target.description)] {
        if let Some(field) = layout.text_box(path) {
            commands.spawn((Label::in_box(&field, text), ChildOf(poster)));
        }
    }
}

fn hint(commands: &mut Commands, root: Entity, info: &art::ArtInfo, board: &MapBoard) {
    let Some(place) = info.point("/hint/stage") else {
        return;
    };
    let layout = art::info("map/hint.png");
    let pivot = layout.point("/pivot").unwrap_or_default();
    // The page is 484 pixels wide: at the full 10 degrees it would hang off the stage and over the
    // buttons, so the tilt is scaled down.
    let turn = turned(board.hint_rotation as f32 * 0.3);
    let middle = rel(place.x + pivot.x, place.y + pivot.y, 3.0).with_rotation(turn);
    let below = rel(place.x + pivot.x, 560.0, 3.0).with_rotation(turn);
    let page = commands
        .spawn((
            below,
            Visibility::default(),
            Slide::new(below, middle, 15.0),
            ChildOf(root),
        ))
        .id();
    let page = commands
        .spawn((
            Picture::new("map/hint.png"),
            rel(-pivot.x, -pivot.y, 0.0),
            ChildOf(page),
        ))
        .id();
    if let Some(field) = layout.text_box("/text") {
        commands.spawn((Label::in_box(&field, board.hint), ChildOf(page)));
    }
}

fn day(commands: &mut Commands, note: Entity, day: &DayNote) {
    let layout = art::info("map/day.png");
    let mut write = |path: &str, text: String| {
        if let Some(field) = layout.text_box(path) {
            commands.spawn((Label::in_box(&field, text), ChildOf(note)));
        }
    };
    match day {
        DayNote::Plain(day) => write("/day", format!("Day {day}")),
        DayNote::Quote(quote) => write("/quote", quote.clone()),
        DayNote::Crossed([today, past @ ..]) => {
            write("/crossed_today", today.to_string());
            // The oldest day comes first on the note.
            for (index, day) in past.iter().rev().enumerate() {
                write(&format!("/crossed/{index}"), day.to_string());
            }
            for index in 0..past.len() {
                if let Some(field) = layout.text_box(&format!("/crossed/{index}")) {
                    let [x, y, width, height] = field.rect;
                    commands.spawn((
                        Picture::new("map/day-cross.png"),
                        rel(x + width / 2.0, y + height / 2.0, 2.0),
                        ChildOf(note),
                    ));
                }
            }
        }
    }
}
