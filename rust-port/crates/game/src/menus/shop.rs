//! The cash shop of Story, Classic and Arcade (`scripts/Main timeline.as` L2511-L3180,
//! L3211-L3730): upgrades, equipment boxes, notes and the panel with the other windows.
use game_core::{
    flight::config::GameMode,
    meta::{
        Refusal, Screen,
        equipment::{Item, MAX_UPGRADE_LEVEL, Slot, Upgrade},
        options::KeyCode as FlashKey,
        save::SlotList,
    },
};

use super::{
    Slide, boards::OpenChallenges, catalog::OpenCatalog, is_current, slots, window_is_on_top,
};
use crate::kit::prelude::*;

/// Ticks for the money to count to its new value (`setCash`).
const COUNT_TICKS: f32 = 18.0;
const TOO_DEAR: Color = Color::srgb(0.73, 0.31, 0.31);

/// What the hint box says. Whatever the mouse is over sets it; `None` hides the box.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct Hint(pub Option<HintText>);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct HintText {
    pub title: String,
    pub price: String,
    pub text: String,
    /// The price can't be paid.
    pub too_dear: bool,
    /// Show the box at the top of the stage, away from a card at the bottom.
    pub on_top: bool,
}

#[derive(Component)]
struct HintBox;

/// The money display. Counts from the old to the new amount.
#[derive(Component)]
struct Money {
    from: i64,
    to: i64,
    age: f32,
}

#[derive(Component, Clone, Copy)]
struct Cell {
    upgrade: Upgrade,
    level: u8,
}

#[derive(Component, Clone, Copy)]
struct EquipmentBox(Slot);

#[derive(Component)]
struct BoxContent;

#[derive(Component)]
pub(super) struct SaveWindow;

/// Rebuilds the save window.
#[derive(Event)]
struct ShowSaves {
    /// Ask before overwriting this file.
    confirm: Option<usize>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Hint>()
        .add_observer(show_saves)
        .add_systems(OnEnter(Route::Shop), spawn)
        .add_systems(OnEnter(Route::ArcadeShop), spawn)
        .add_systems(
            Update,
            (
                hover_upgrades,
                show_cells,
                show_boxes,
                count_money.run_if(window_is_on_top),
                show_hint,
            )
                .chain()
                .run_if(in_state(Route::Shop).or_else(in_state(Route::ArcadeShop)))
                .run_if(is_current),
        );
}

/// The picture of an item, e.g. `sleighs/the-plank.png` for "The Plank".
pub(super) fn item_art(item: &Item) -> String {
    let folder = match item.slot {
        Slot::Sleigh => "sleighs",
        Slot::Glider => "gliders",
        Slot::Boost => "boosts",
        Slot::Payload => "payloads",
    };
    let mut slug = String::new();
    for letter in item.name.chars() {
        if letter.is_ascii_alphanumeric() {
            slug.push(letter.to_ascii_lowercase());
        } else if (letter == ' ' || letter == '-') && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    // The author's pack spells this one differently from the script.
    let slug = match slug.trim_matches('-') {
        "kaboom-box" => "ka-boom-box",
        slug => slug,
    };
    format!("{folder}/{slug}.png")
}

fn stage_of(name: &str) -> Vec2 {
    art::info(name).point("/stage").unwrap_or_default()
}

fn spawn(mut commands: Commands, session: Res<Session>, mut hint: ResMut<Hint>) {
    hint.0 = None;
    let route = Route::from(session.screen());
    let root = commands
        .spawn((
            DespawnOnExit(route),
            Picture::new("shop/background.png"),
            at(0.0, 0.0, 0.0),
        ))
        .id();
    money_and_day(&mut commands, root, &session);

    let notes = session.shop_notes();
    for (name, note) in ["shop/note-yellow.png", "shop/note-green.png"]
        .into_iter()
        .zip(notes)
    {
        // Further left than drawn, so that the panel's tab doesn't cover the words.
        let place = stage_of(name).min(Vec2::new(366.0, STAGE.y));
        let field = art::info(name).text_box("/text");
        commands
            .spawn((
                Picture::new(name),
                rel(place.x, place.y, 1.0),
                ChildOf(root),
            ))
            .with_children(|paper| {
                if let Some(field) = field {
                    paper.spawn(Label::in_box(&field, note));
                }
            });
    }

    upgrades(&mut commands, root);
    for &slot in session.slots() {
        equipment_box(&mut commands, root, slot);
    }
    right_panel(&mut commands, root, session.screen() == Screen::ArcadeShop);

    let place = stage_of("shop/hint.png");
    commands.spawn((
        DespawnOnExit(route),
        HintBox,
        Picture::new("shop/hint.png"),
        // Above the catalog, which is a window of its own.
        at(place.x, 500.0, layer::HUD + 50.0),
    ));
}

fn money_and_day(commands: &mut Commands, root: Entity, session: &Session) {
    let info = art::info("shop/cash.png");
    let place = stage_of("shop/cash.png");
    let cash = session.run().cash;
    commands
        .spawn((
            Picture::new("shop/cash.png"),
            // Clicking the money has its own two medals.
            Hotspot::new(0.0, 0.0, 200.0, 43.0),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.click_money() {
                warn!("can't click the money: {refusal}");
            }
        })
        .with_children(|display| {
            if let Some(field) = info.text_box("/text") {
                display.spawn((
                    Money {
                        from: cash,
                        to: cash,
                        age: COUNT_TICKS,
                    },
                    Label::in_box(&field, format!("{cash} $")),
                ));
            }
        });
    // Arcade has a single day.
    if session.run().mode != GameMode::Arcade {
        let place = stage_of("shop/day.png");
        let field = art::info("shop/day.png").text_box("/text");
        commands
            .spawn((
                Picture::new("shop/day.png"),
                rel(place.x, place.y, 1.0),
                ChildOf(root),
            ))
            .with_children(|display| {
                if let Some(field) = field {
                    display.spawn(Label::in_box(&field, format!("Day {}", session.run().day)));
                }
            });
    }
}

fn upgrades(commands: &mut Commands, root: Entity) {
    let info = art::info("shop/upgrades.png");
    let place = stage_of("shop/upgrades.png");
    let step = info
        .value("/cell_step")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(22.0) as f32;
    let panel = commands
        .spawn((
            Picture::new("shop/upgrades.png"),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ))
        .id();
    for (row, upgrade) in Upgrade::ALL.into_iter().enumerate() {
        let first = info.point(&format!("/cells/{row}")).unwrap_or_default();
        for level in 1..=MAX_UPGRADE_LEVEL {
            let x = first.x + step * f32::from(level - 1);
            commands
                .spawn((
                    Cell { upgrade, level },
                    Picture::new("shop/upgrade-cell.png"),
                    Hotspot::new(0.0, -15.0, step, 30.0),
                    rel(x, first.y, 1.0),
                    ChildOf(panel),
                ))
                .observe(buy_upgrade);
        }
    }
}

fn buy_upgrade(
    click: On<Clicked>,
    mut commands: Commands,
    cells: Query<&Cell>,
    mut session: ResMut<Session>,
) {
    let Ok(cell) = cells.get(click.entity) else {
        return;
    };
    if session.buy_upgrade(cell.upgrade, cell.level).is_ok() {
        commands.play_sfx("cash");
    }
}

fn equipment_box(commands: &mut Commands, root: Entity, slot: Slot) {
    let name = match slot {
        Slot::Sleigh => "shop/box-sleigh.png",
        Slot::Glider => "shop/box-glider.png",
        Slot::Boost => "shop/box-boost.png",
        Slot::Payload => "shop/box-payload.png",
    };
    let place = stage_of(name);
    commands
        .spawn((
            EquipmentBox(slot),
            button(name),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ))
        .observe(move |_: On<Clicked>, mut commands: Commands| {
            commands.trigger(OpenCatalog(slot));
        })
        .observe(
            move |_: On<Entered>, session: Res<Session>, mut hint: ResMut<Hint>| {
                let item = session.equipped(slot);
                let (title, text) = if item.index == 0 {
                    (slot.name(), slot.description())
                } else {
                    (item.title, item.description)
                };
                hint.0 = Some(HintText {
                    title: title.to_owned(),
                    price: String::new(),
                    text: text.to_owned(),
                    too_dear: false,
                    on_top: false,
                });
            },
        )
        .observe(|_: On<Left>, mut hint: ResMut<Hint>| hint.0 = None);
}

/// The item in each box, redrawn when another one is put on.
fn show_boxes(
    mut commands: Commands,
    session: Res<Session>,
    boxes: Query<(Entity, &EquipmentBox, Option<&Children>)>,
    contents: Query<(), With<BoxContent>>,
    mut shown: Local<Vec<(Entity, usize)>>,
) {
    shown.retain(|(entity, _)| boxes.contains(*entity));
    for (entity, &EquipmentBox(slot), children) in &boxes {
        let item = session.equipped(slot);
        if shown.contains(&(entity, item.index)) {
            continue;
        }
        shown.retain(|(other, _)| *other != entity);
        shown.push((entity, item.index));
        for child in children.into_iter().flatten() {
            if contents.contains(*child) {
                commands.entity(*child).despawn();
            }
        }
        if item.index == 0 {
            if let Some(field) = art::info("shop/box-sleigh.png").text_box("/empty") {
                commands.spawn((
                    BoxContent,
                    Label::in_box(&field, format!("No {}", slot.name().to_lowercase())),
                    ChildOf(entity),
                ));
            }
        } else {
            commands.spawn((
                BoxContent,
                Picture::new(item_art(item)).size(Vec2::splat(88.0)),
                rel(56.0, 50.0, 1.0),
                ChildOf(entity),
            ));
        }
    }
}

fn hover_upgrades(
    session: Res<Session>,
    cells: Query<(&Cell, &Hotspot)>,
    mut hint: ResMut<Hint>,
    mut hovering: Local<bool>,
) {
    let Some((cell, _)) = cells.iter().find(|(_, hotspot)| hotspot.over) else {
        if std::mem::take(&mut *hovering) {
            hint.0 = None;
        }
        return;
    };
    *hovering = true;
    let preview = session.preview_upgrade(cell.upgrade, cell.level);
    let new = HintText {
        title: cell.upgrade.name().to_owned(),
        price: preview.map_or_else(String::new, |preview| format!("- {} $", preview.cost)),
        text: match preview {
            Some(preview) => format!(
                "{}\nLevel {}, leaves you with {} $.",
                cell.upgrade.description(),
                preview.level,
                preview.cash_after
            ),
            None => cell.upgrade.description().to_owned(),
        },
        too_dear: preview.is_some_and(|preview| !preview.affordable),
        on_top: false,
    };
    if hint.0.as_ref() != Some(&new) {
        hint.0 = Some(new);
    }
}

/// Frames: 0 empty, 1 owned, 2 on the way to the mouse, 3 under the mouse, 4 beyond the cash.
fn show_cells(session: Res<Session>, mut cells: Query<(&Cell, &Hotspot, &mut Picture)>) {
    let over = cells
        .iter()
        .find(|(_, hotspot, _)| hotspot.over)
        .map(|(cell, ..)| *cell);
    for (cell, _, mut picture) in &mut cells {
        let owned = session.run().upgrade_level(cell.upgrade);
        let preview = over
            .filter(|over| over.upgrade == cell.upgrade && cell.level <= over.level)
            .and_then(|over| session.preview_upgrade(over.upgrade, over.level));
        let frame = match preview {
            _ if cell.level <= owned => 1,
            None => 0,
            Some(preview) if cell.level > preview.reachable => 4,
            Some(preview) if cell.level == preview.level => 3,
            Some(_) => 2,
        };
        if picture.frame != frame {
            picture.frame = frame;
        }
    }
}

fn count_money(
    time: Res<Time<Real>>,
    session: Res<Session>,
    mut displays: Query<(&mut Money, &mut Label)>,
) {
    let cash = session.run().cash;
    for (mut money, mut label) in &mut displays {
        if money.to != cash {
            *money = Money {
                from: money.to,
                to: cash,
                age: 0.0,
            };
        }
        money.age += time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
        let part = f64::from((money.age / COUNT_TICKS).min(1.0));
        let shown = money.from + ((money.to - money.from) as f64 * part).round() as i64;
        Label::set(&mut label, format!("{shown} $"));
    }
}

fn show_hint(
    mut commands: Commands,
    time: Res<Time<Real>>,
    session: Res<Session>,
    hint: Res<Hint>,
    modals: Query<(), With<Modal>>,
    mut boxes: Query<(Entity, &mut Transform), With<HintBox>>,
    mut written: Local<Option<(Entity, Option<HintText>)>>,
) {
    let info = art::info("shop/hint.png");
    let place = stage_of("shop/hint.png");
    // With nothing under the mouse the box explains itself, except over a catalog.
    let wanted = hint.0.clone().or_else(|| {
        modals.is_empty().then(|| HintText {
            title: "Workshop".to_owned(),
            price: String::new(),
            text: "Point at an upgrade or a box to read about it. Click a box to open its catalog."
                .to_owned(),
            too_dear: false,
            on_top: false,
        })
    });
    for (entity, mut transform) in &mut boxes {
        let fresh = written.as_ref().is_none_or(|(old, _)| *old != entity);
        // The last text stays on the box while it slides away.
        if let Some(text) = &wanted
            && (fresh || written.as_ref().is_some_and(|(_, old)| *old != wanted))
        {
            commands.entity(entity).despawn_related::<Children>();
            for (path, content) in [
                ("/title", &text.title),
                ("/price", &text.price),
                ("/text", &text.text),
            ] {
                if let Some(field) = info.text_box(path) {
                    let (mut label, place) = Label::in_box(&field, content.clone());
                    if path == "/price" && text.too_dear {
                        label.color = TOO_DEAR;
                    }
                    commands.spawn((label, place, ChildOf(entity)));
                }
            }
            *written = Some((entity, wanted.clone()));
        }
        let current = STAGE.y / 2.0 - transform.translation.y;
        let on_top = written
            .as_ref()
            .and_then(|(_, text)| text.as_ref())
            .is_some_and(|text| text.on_top);
        let (shown, hidden) = if on_top {
            (4.0, -110.0)
        } else {
            (place.y, 500.0)
        };
        let target = if wanted.is_some() { shown } else { hidden };
        let jumps = !session.options().animations || (on_top == (current > STAGE.y / 2.0));
        let y = if jumps && wanted.is_some() {
            shown
        } else if jumps {
            hidden
        } else {
            let ticks = time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
            target + (current - target) * 0.6_f32.powf(ticks)
        };
        let next = STAGE.y / 2.0 - y;
        if (transform.translation.y - next).abs() > 0.01 {
            transform.translation.y = next;
        }
    }
}

fn right_panel(commands: &mut Commands, root: Entity, arcade: bool) {
    let info = art::info("shop/right-panel.png");
    let open = info.point("/stage_open").unwrap_or_default();
    let closed = info.point("/stage_closed").unwrap_or_default();
    let start = rel(closed.x, closed.y, 2.0);
    let panel = commands
        .spawn((
            Picture::new("shop/right-panel.png"),
            start,
            Slide::new(start, rel(open.x, open.y, 2.0), 15.0),
            ChildOf(root),
        ))
        .id();
    let entries: &[&str] = if arcade {
        &["ready", "new-budget", "medals", "bonus-shop"]
    } else {
        &["ready", "challenges", "medals", "bonus-shop", "save"]
    };
    for &entry in entries {
        let place = info.point(&format!("/buttons/{entry}")).unwrap_or_default();
        let (picture, hotspot, frames) = button(&format!("shop/{entry}.png"));
        commands
            .spawn((
                (picture, hotspot.sound("beep2"), frames),
                rel(place.x, place.y, 1.0),
                ChildOf(panel),
            ))
            .observe(
                move |_: On<Clicked>, mut commands: Commands, mut session: ResMut<Session>| {
                    let done = match entry {
                        "ready" => session.ready(),
                        "new-budget" => session.change_budget(),
                        "medals" => session.open_medals(),
                        "bonus-shop" => session.open_bonus_shop(),
                        "challenges" => {
                            commands.trigger(OpenChallenges);
                            Ok(())
                        }
                        _ => {
                            commands.trigger(ShowSaves { confirm: None });
                            Ok(())
                        }
                    };
                    if let Err(refusal) = done {
                        warn!("{entry}: {refusal}");
                    }
                },
            );
    }
}

pub(super) fn close_with_escape(
    mut commands: Commands,
    keys: Res<Keys>,
    windows: Query<Entity, With<SaveWindow>>,
) {
    if keys.just_pressed().any(|key| key == FlashKey(27)) {
        for window in &windows {
            commands.entity(window).despawn();
        }
    }
}

fn close_saves(_: On<Clicked>, mut commands: Commands, windows: Query<Entity, With<SaveWindow>>) {
    for window in &windows {
        commands.entity(window).despawn();
    }
}

fn show_saves(
    show: On<ShowSaves>,
    mut commands: Commands,
    session: Res<Session>,
    windows: Query<Entity, With<SaveWindow>>,
) {
    const NAME: &str = "shop/save-panel.png";
    let again = !windows.is_empty();
    for window in &windows {
        commands.entity(window).despawn();
    }
    let root = commands
        .spawn((
            DespawnOnExit(Route::Shop),
            SaveWindow,
            Modal,
            at(0.0, 0.0, layer::HUD),
            children![Picture::new("ui/dim.png").size(STAGE)],
        ))
        .id();
    if let Some(slot) = show.confirm {
        confirm_overwrite(&mut commands, root, slot);
        return;
    }
    let info = art::info(NAME);
    let place = info.point("/stage").unwrap_or_default();
    let home = rel(place.x, place.y, 1.0);
    let above = rel(place.x, -340.0, 1.0);
    let panel = commands
        .spawn((Picture::new(NAME), home, ChildOf(root)))
        .id();
    if !again {
        commands
            .entity(panel)
            .insert((above, Slide::new(above, home, 14.0)));
    }
    for view in session.save_slots(SlotList::Save) {
        let slot = view.slot;
        let writable = slot != game_core::meta::save::AUTO_SAVE_SLOT;
        let Some(entity) = slots::spawn(&mut commands, panel, NAME, &view, writable) else {
            continue;
        };
        if writable {
            commands.entity(entity).observe(
                move |_: On<Clicked>, mut commands: Commands, mut session: ResMut<Session>| {
                    match session.save_game(slot, false) {
                        Ok(()) => commands.trigger(ShowSaves { confirm: None }),
                        Err(Refusal::NeedsConfirmation) => {
                            commands.trigger(ShowSaves {
                                confirm: Some(slot),
                            });
                        }
                        Err(refusal) => warn!("can't save to file {slot}: {refusal}"),
                    }
                },
            );
        }
    }
    let back = info.point("/back").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-back.png"),
            rel(back.x, back.y, 1.0),
            ChildOf(panel),
        ))
        .observe(close_saves);
}

fn confirm_overwrite(commands: &mut Commands, root: Entity, slot: usize) {
    let info = art::info("ui/dialog.png");
    let place = info.point("/stage").unwrap_or_default();
    let dialog = commands
        .spawn((
            Picture::new("ui/dialog.png"),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ))
        .id();
    if let Some(field) = info.text_box("/text") {
        let text = format!("File {} holds another game. Overwrite it?", slot + 1);
        commands.spawn((Label::in_box(&field, text), ChildOf(dialog)));
    }
    commands
        .spawn((
            button("ui/button-overwrite.png"),
            rel(48.0, 118.0, 1.0),
            ChildOf(dialog),
        ))
        .observe(
            move |_: On<Clicked>, mut commands: Commands, mut session: ResMut<Session>| {
                if let Err(refusal) = session.save_game(slot, true) {
                    warn!("can't save to file {slot}: {refusal}");
                }
                commands.trigger(ShowSaves { confirm: None });
            },
        );
    commands
        .spawn((
            button("ui/button-cancel.png"),
            rel(172.0, 118.0, 1.0),
            ChildOf(dialog),
        ))
        .observe(|_: On<Clicked>, mut commands: Commands| {
            commands.trigger(ShowSaves { confirm: None });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_a_picture() {
        for slot in Slot::ALL {
            for item in slot.items().skip(1) {
                let name = item_art(item);
                assert!(
                    art::asset(&format!("art/{name}")).is_some(),
                    "{} has no picture {name}",
                    item.name
                );
            }
        }
    }
}
