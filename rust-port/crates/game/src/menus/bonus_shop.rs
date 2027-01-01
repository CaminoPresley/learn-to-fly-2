//! The Bonus Shop with its music packs and ramp tool, and the VHS screen
//! (`scripts/Main timeline.as` L3751-L4017, `Library/!Bonus Shop/!Ramp Angle/bonusShop_rampAngle.as`).
use game_core::meta::{
    BonusAction, Refusal,
    bonus::{BonusItem, CAP_MESSAGE, MUSIC_COST, MUSIC_PITCH, MUSIC_TITLE, MusicPack, RampAngle},
    options::KeyCode as FlashKey,
    story::Cutscene,
};

use super::{Slide, is_current};
use crate::kit::prelude::*;

const SHOP: &str = "bonus-shop/background.png";
const TOOL: &str = "bonus-shop/ramp-tool.png";
/// The channel of the music previews; the shop's own music plays on 0.
const PREVIEW: u8 = 1;

/// Everything on the shelves that depends on what is owned.
#[derive(Component)]
struct Shelves;

#[derive(Component)]
struct Shop;

/// Title and text of the keeper's bubble.
#[derive(Component)]
struct Bubble;

#[derive(Component, Clone, Copy)]
struct Item(BonusItem);

#[derive(Component, Clone, Copy)]
struct Tape(MusicPack);

#[derive(Component)]
pub(super) struct RampTool;

#[derive(Component)]
struct RampHandle;

#[derive(Component)]
struct RampLip;

#[derive(Component)]
struct RampDegrees;

/// Rebuilds the shelves after a purchase.
#[derive(Event)]
struct Restock;

#[derive(Event)]
struct Say {
    title: String,
    text: String,
}

pub(super) fn plugin(app: &mut App) {
    app.add_observer(restock)
        .add_observer(say)
        .add_systems(OnEnter(Route::BonusShop), spawn)
        .add_systems(OnEnter(Route::Vhs), spawn_vhs)
        .add_systems(
            Update,
            (show_tapes, drag_ramp)
                .run_if(in_state(Route::BonusShop))
                .run_if(is_current),
        );
}

fn spawn(mut commands: Commands, session: Res<Session>) {
    let info = art::info(SHOP);
    let root = commands
        .spawn((
            DespawnOnExit(Route::BonusShop),
            Shop,
            Picture::new(SHOP),
            at(0.0, 0.0, 0.0),
        ))
        .id();
    for (name, path) in [
        ("bonus-shop/bubble.png", "/bubble/stage"),
        ("bonus-shop/points.png", "/points/stage"),
    ] {
        let place = info.point(path).unwrap_or_default();
        commands.spawn((
            Picture::new(name),
            rel(place.x, place.y, 1.0),
            ChildOf(root),
        ));
    }
    if let Some(field) = info.text_box("/music/title") {
        let text = format!("{MUSIC_TITLE}, {MUSIC_COST} points each. {MUSIC_PITCH}");
        commands.spawn((Label::in_box(&field, text), ChildOf(root)));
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
                warn!("can't leave the Bonus Shop: {refusal}");
            }
        });
    commands.trigger(Restock);
    commands.trigger(Say {
        title: "Bonus Shop".to_owned(),
        text: session.bonus_greeting().to_owned(),
    });
}

/// The picture of an item at the level that is for sale, or at the last one when sold out.
fn item_art(item: BonusItem, level: u8) -> String {
    let name = match item {
        BonusItem::Calendar => "day-reduction",
        BonusItem::MoneyGuide => "cash-bonus",
        BonusItem::PhoenixFeather => "air-resistance",
        BonusItem::BoostBooster => "boost-power",
        BonusItem::GlobalWarming => "obstacle-health",
        BonusItem::AirGlide => "red-zone-resistance",
        BonusItem::GravityReducer => "gravity",
        BonusItem::FuelTank => "fuel",
        BonusItem::HudInfo => "bonus-hud",
        BonusItem::RampAngle => return "bonus-upgrades/ramp-angle.png".to_owned(),
        BonusItem::OmegaCatalog => return "bonus-upgrades/omega-catalog.png".to_owned(),
        BonusItem::Vhs => return "bonus-upgrades/vhs.png".to_owned(),
    };
    let shown = (level + 1).min(item.max_level());
    format!("bonus-upgrades/{name}-level-{shown}.png")
}

fn restock(
    _: On<Restock>,
    mut commands: Commands,
    session: Res<Session>,
    shops: Query<Entity, With<Shop>>,
    old: Query<Entity, With<Shelves>>,
) {
    let Ok(root) = shops.single() else {
        return;
    };
    for shelves in &old {
        commands.entity(shelves).despawn();
    }
    let shelves = commands
        .spawn((
            Shelves,
            rel(0.0, 0.0, 2.0),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    let info = art::info(SHOP);
    let layout = art::info("bonus-shop/item.png");
    let first = info.point("/cells/at").unwrap_or_default();
    let step = info.point("/cells/step").unwrap_or_default();
    for (order, card) in session.bonus_cards().into_iter().enumerate() {
        let place = first + step * Vec2::new((order % 4) as f32, (order / 4) as f32);
        let entity = commands
            .spawn((
                Item(card.item),
                button("bonus-shop/item.png"),
                rel(place.x, place.y, 0.0),
                ChildOf(shelves),
            ))
            .observe(choose_item)
            .observe(move |_: On<Entered>, mut commands: Commands| {
                commands.trigger(Say {
                    title: card.name.to_owned(),
                    text: card.pitch.to_owned(),
                });
            })
            .id();
        commands.spawn((
            Picture::new(item_art(card.item, card.level)).size(Vec2::splat(66.0)),
            rel(47.0, 33.0, 0.5),
            ChildOf(entity),
        ));
        // The ramp tool and the tapes are used after they are bought, so they are never "sold".
        let usable = matches!(card.item, BonusItem::RampAngle | BonusItem::Vhs);
        let price = match card.cost {
            Some(cost) => cost.to_string(),
            None if usable => "Use".to_owned(),
            None => "Sold out".to_owned(),
        };
        if let Some(field) = layout.text_box("/price") {
            commands.spawn((Label::in_box(&field, price), ChildOf(entity)));
        }
        if card.cost.is_none() && !usable {
            commands.spawn((
                Picture::new("bonus-shop/sold.png"),
                rel(47.0, 36.0, 1.5),
                ChildOf(entity),
            ));
        }
    }

    let first = info.point("/music/at").unwrap_or_default();
    let step = info.point("/music/step").unwrap_or_default();
    for (order, pack) in MusicPack::ALL.into_iter().enumerate() {
        let place = first + step * order as f32;
        commands
            .spawn((
                Tape(pack),
                Picture::new("bonus-shop/tapes.png").frame(order),
                Hotspot::new(0.0, 0.0, 46.0, 34.0),
                rel(place.x, place.y, 0.0),
                ChildOf(shelves),
            ))
            .observe(choose_tape)
            .observe(preview_tape)
            .observe(|_: On<Left>, mut commands: Commands| {
                commands.fade_music(PREVIEW, 0.0, 8.0);
                commands.fade_music(0, 1.0, 15.0);
            });
    }

    let field = art::info("bonus-shop/points.png").text_box("/text");
    let place = info.point("/points/stage").unwrap_or_default();
    if let Some(field) = field {
        let (label, offset) = Label::in_box(&field, session.profile().points.to_string());
        let moved = rel(place.x, place.y, 0.0).translation;
        commands.spawn((
            label,
            offset.with_translation(offset.translation + moved),
            ChildOf(shelves),
        ));
    }
    if session.is_bonus_shop_capped() {
        let place = art::info("bonus-shop/limit.png")
            .point("/stage")
            .unwrap_or_default();
        commands.spawn((
            Picture::new("bonus-shop/limit.png"),
            rel(place.x, place.y, 3.0),
            ChildOf(shelves),
        ));
    }
}

fn say(
    say: On<Say>,
    mut commands: Commands,
    shops: Query<Entity, With<Shop>>,
    old: Query<Entity, With<Bubble>>,
) {
    let Ok(root) = shops.single() else {
        return;
    };
    for bubble in &old {
        commands.entity(bubble).despawn();
    }
    let place = art::info(SHOP).point("/bubble/stage").unwrap_or_default();
    let layout = art::info("bonus-shop/bubble.png");
    let bubble = commands
        .spawn((
            Bubble,
            rel(place.x, place.y, 2.0),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    for (path, text) in [("/title", &say.title), ("/text", &say.text)] {
        if let Some(field) = layout.text_box(path) {
            let (label, offset) = Label::in_box(&field, text.clone());
            // The longest pitches need smaller letters to stay inside the bubble.
            let label = if path == "/text" && text.len() > 130 {
                label.size(if text.len() > 200 { 9.6 } else { 11.0 })
            } else {
                label
            };
            commands.spawn((label, offset, ChildOf(bubble)));
        }
    }
}

fn refuse(commands: &mut Commands, title: &str, refusal: Refusal) {
    let text = match refusal {
        Refusal::SpendingCap => CAP_MESSAGE.to_owned(),
        Refusal::NotEnoughPoints => {
            "You don't have the points for that. Medals pay well, I hear.".to_owned()
        }
        // The bubble already says that it is sold out.
        Refusal::SoldOut => return,
        other => {
            warn!("{title}: {other}");
            return;
        }
    };
    commands.trigger(Say {
        title: title.to_owned(),
        text,
    });
}

fn choose_item(
    click: On<Clicked>,
    mut commands: Commands,
    items: Query<&Item>,
    mut session: ResMut<Session>,
) {
    let Ok(&Item(item)) = items.get(click.entity) else {
        return;
    };
    let before = session.profile().points;
    match session.choose_bonus(item) {
        Ok(action) => {
            if session.profile().points != before {
                commands.play_sfx("cash");
            }
            if action != BonusAction::OpenedVhs {
                commands.trigger(Restock);
            }
            if action == BonusAction::OpenRampTool {
                open_tool(&mut commands, &session);
            }
        }
        Err(refusal) => refuse(&mut commands, item.name(), refusal),
    }
}

fn choose_tape(
    click: On<Clicked>,
    mut commands: Commands,
    tapes: Query<&Tape>,
    mut session: ResMut<Session>,
) {
    let Ok(&Tape(pack)) = tapes.get(click.entity) else {
        return;
    };
    let before = session.profile().points;
    match session.choose_music(pack) {
        Ok(()) => {
            let cue = if session.profile().points == before {
                "equip"
            } else {
                "cash"
            };
            commands.play_sfx(cue);
            commands.trigger(Restock);
        }
        Err(refusal) => refuse(&mut commands, pack.name(), refusal),
    }
}

/// The slow layer of a pack plays while the mouse is on its tape (`musicPreview`).
fn preview_tape(
    over: On<Entered>,
    mut commands: Commands,
    tapes: Query<&Tape>,
    session: Res<Session>,
) {
    let Ok(&Tape(pack)) = tapes.get(over.entity) else {
        return;
    };
    commands.fade_music(0, 0.0, 8.0);
    commands.play_music_on(PREVIEW, pack.flight_tracks()[0], true);
    let profile = session.profile();
    let text = if profile.music == pack {
        "That's what you're flying to right now.".to_owned()
    } else if profile.music_owned[pack.index()] {
        "It's yours already. Click to fly to it.".to_owned()
    } else {
        format!("Have a listen. {MUSIC_COST} points and it's yours.")
    };
    commands.trigger(Say {
        title: format!("{} music", pack.name()),
        text,
    });
}

/// Rows of the strip: idle, over, owned, selected.
fn show_tapes(session: Res<Session>, mut tapes: Query<(&Tape, &Hotspot, &mut Picture)>) {
    let profile = session.profile();
    for (tape, hotspot, mut picture) in &mut tapes {
        let row = if hotspot.over {
            1
        } else if profile.music == tape.0 {
            3
        } else if profile.music_owned[tape.0.index()] {
            2
        } else {
            0
        };
        let frame = row * 8 + tape.0.index();
        if picture.frame != frame {
            picture.frame = frame;
        }
    }
}

/// The drawing of the ramp's lip for a frame of the original tool. Every second one was drawn.
fn lip_art(frame: u32) -> &'static str {
    (0..=frame)
        .rev()
        .find_map(|frame| art::find(&format!("ramps/lip-{frame:03}.png")))
        .unwrap_or("ramps/lip-001.png")
}

fn open_tool(commands: &mut Commands, session: &Session) {
    let info = art::info(TOOL);
    let place = info.point("/stage").unwrap_or_default();
    let root = commands
        .spawn((
            DespawnOnExit(Route::BonusShop),
            RampTool,
            Modal,
            at(0.0, 0.0, layer::HUD),
            children![Picture::new("ui/dim.png").size(STAGE)],
        ))
        .id();
    let above = rel(place.x, -300.0, 1.0);
    let panel = commands
        .spawn((
            Picture::new(TOOL),
            above,
            Slide::new(above, rel(place.x, place.y, 1.0), 15.0),
            ChildOf(root),
        ))
        .id();
    let angle = session.profile().ramp_angle;
    commands.spawn((
        RampLip,
        Picture::new(lip_art(angle.preview_frame())),
        rel(40.0, 150.0, 1.0),
        ChildOf(panel),
    ));
    if let Some(field) = info.text_box("/angle") {
        commands.spawn((RampDegrees, Label::in_box(&field, ""), ChildOf(panel)));
    }
    commands.spawn((
        RampHandle,
        Picture::new("bonus-shop/ramp-handle.png"),
        // Reaches along the whole track, wherever the handle is.
        Hotspot::new(-23.0, -14.0, 46.0, 28.0),
        rel(339.0, 55.0, 2.0),
        ChildOf(panel),
    ));
    let reset = info.point("/reset").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-reset.png"),
            rel(reset.x, reset.y, 2.0),
            ChildOf(panel),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.reset_ramp_angle() {
                warn!("can't reset the ramp: {refusal}");
            }
        });
    let done = info.point("/done").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-done.png"),
            rel(done.x, done.y, 2.0),
            ChildOf(panel),
        ))
        .observe(
            |_: On<Clicked>, mut commands: Commands, tools: Query<Entity, With<RampTool>>| {
                for tool in &tools {
                    commands.entity(tool).despawn();
                }
            },
        );
}

fn drag_ramp(
    pointer: Res<Pointer>,
    mut session: ResMut<Session>,
    mut handles: Query<(&Hotspot, &ChildOf, &mut Transform), With<RampHandle>>,
    panels: Query<&GlobalTransform>,
    mut lips: Query<&mut Picture, With<RampLip>>,
    mut degrees: Query<&mut Label, With<RampDegrees>>,
    mut grip: Local<Option<f32>>,
) {
    let Ok((hotspot, parent, mut transform)) = handles.single_mut() else {
        *grip = None;
        return;
    };
    let Ok(panel) = panels.get(parent.parent()) else {
        return;
    };
    // The top of the slider's range is 55 pixels below the panel's corner.
    let mouse = panel.translation().y - (STAGE.y / 2.0 - pointer.at.y) - 55.0;
    if hotspot.down {
        // `startDrag` without centring: the handle keeps its distance to the mouse.
        let slider = session.profile().ramp_angle.slider() as f32;
        let offset = *grip.get_or_insert(slider - mouse);
        if pointer.moved
            && let Err(refusal) = session.set_ramp_slider(f64::from(mouse + offset))
        {
            warn!("can't bend the ramp: {refusal}");
        }
    } else {
        *grip = None;
    }
    let angle: RampAngle = session.profile().ramp_angle;
    let y = -(55.0 + angle.slider() as f32);
    if transform.translation.y != y {
        transform.translation.y = y;
    }
    // The preview's window is 270x166 pixels at 0.72 of the ramp's size, with the lip 22 pixels from
    // its left and 102 from its upper edge.
    const SCALE: f32 = 0.72;
    let name = lip_art(angle.preview_frame());
    for mut picture in &mut lips {
        if picture.info.name != name || picture.size.is_none() {
            picture.show(name);
            let info = picture.info;
            let top = (info.anchor.y - 102.0 / SCALE).max(0.0);
            let bottom = (info.anchor.y + 64.0 / SCALE).min(info.size.y);
            let right = (248.0 / SCALE).min(info.size.x);
            picture.crop = Some(Rect::new(0.0, top, right, bottom));
            picture.size = Some(info.size * SCALE);
        }
    }
    for mut label in &mut degrees {
        // Negative is up in the rules; players expect the opposite.
        Label::set(&mut label, format!("{}\u{b0}", -angle.degrees()));
    }
}

pub(super) fn close_with_escape(
    mut commands: Commands,
    keys: Res<Keys>,
    tools: Query<Entity, With<RampTool>>,
) {
    if keys.just_pressed().any(|key| key == FlashKey(27)) {
        for tool in &tools {
            commands.entity(tool).despawn();
        }
    }
}

fn spawn_vhs(mut commands: Commands, session: Res<Session>) {
    const NAME: &str = "bonus-shop/vhs.png";
    const ROW: &str = "bonus-shop/vhs-row.png";
    let info = art::info(NAME);
    let root = commands
        .spawn((
            DespawnOnExit(Route::Vhs),
            Picture::new(NAME),
            at(0.0, 0.0, 0.0),
        ))
        .id();
    // The order on the screen (L4009-L4013).
    for (row, (scene, title)) in [
        (Cutscene::Intro, "Intro"),
        (Cutscene::StoryIntro, "Story: the beginning"),
        (Cutscene::StoryOutro, "Story: the end"),
        (Cutscene::Pacifist, "Story: the peaceful end"),
        (Cutscene::ClassicOutro, "Classic: the end"),
    ]
    .into_iter()
    .enumerate()
    {
        let Some([x, y, ..]) = info
            .value(&format!("/rows/{row}/rect"))
            .and_then(|rect| serde_json::from_value::<[f32; 4]>(rect.clone()).ok())
        else {
            continue;
        };
        let seen = session.profile().cutscenes_seen[scene.index()];
        let entity = commands.spawn((rel(x, y, 1.0), ChildOf(root))).id();
        let field = art::info(ROW).text_box("/title");
        if let Some(field) = field {
            let text = if seen { title } else { "???" };
            commands.spawn((Label::in_box(&field, text), ChildOf(entity)));
        }
        if !seen {
            commands.entity(entity).insert(Picture::new(ROW).frame(2));
            continue;
        }
        commands
            .entity(entity)
            .insert((Picture::new(ROW), Hotspot::of(ROW).sound("beep2")))
            .observe(
                |over: On<Entered>,
                 mut rows: Query<(&mut Picture, &Children)>,
                 mut labels: Query<&mut Label>| {
                    paint_row(
                        over.entity,
                        1,
                        Color::srgb_u8(0x0c, 0x15, 0x1a),
                        &mut rows,
                        &mut labels,
                    );
                },
            )
            .observe(
                |out: On<Left>,
                 mut rows: Query<(&mut Picture, &Children)>,
                 mut labels: Query<&mut Label>| {
                    paint_row(
                        out.entity,
                        0,
                        Color::srgb_u8(0x8d, 0xff, 0x9a),
                        &mut rows,
                        &mut labels,
                    );
                },
            )
            .observe(move |_: On<Clicked>, mut session: ResMut<Session>| {
                if let Err(refusal) = session.replay(scene) {
                    warn!("can't play this tape: {refusal}");
                }
            });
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
                warn!("can't leave the VHS screen: {refusal}");
            }
        });
}

fn paint_row(
    row: Entity,
    frame: usize,
    color: Color,
    rows: &mut Query<(&mut Picture, &Children)>,
    labels: &mut Query<&mut Label>,
) {
    let Ok((mut picture, children)) = rows.get_mut(row) else {
        return;
    };
    picture.frame = frame;
    for &child in children {
        if let Ok(mut label) = labels.get_mut(child) {
            label.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bonus_level_and_lip_has_a_picture() {
        for item in BonusItem::ALL {
            for level in 0..=item.max_level() {
                let name = item_art(item, level);
                assert!(art::asset(&format!("art/{name}")).is_some(), "{name}");
            }
        }
        for frame in 2..=102 {
            let name = lip_art(frame);
            assert!(art::asset(&format!("art/{name}")).is_some(), "{name}");
        }
    }
}
