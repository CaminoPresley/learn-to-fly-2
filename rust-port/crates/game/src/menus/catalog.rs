//! The catalog of one equipment slot, with turning pages (`scripts/Main timeline.as` L2639-L2830,
//! `Library/!Shop/!mc/pageflip*.as`, `shop_mag_page_*.as`). The Omega Catalog of the Bonus Shop
//! replaces it with a darker one that has more cards.
use game_core::meta::{
    Purchase,
    bonus::BonusItem,
    catalog::{Card, CardState, Page},
    equipment::{Gauge, Slot},
    options::KeyCode as FlashKey,
};

use super::shop::{Hint, HintText, item_art};
use crate::kit::prelude::*;

/// A page takes 18 frames to turn.
const FLIP_TICKS: f32 = 18.0;

/// Opens the catalog on its first page.
#[derive(Event)]
pub(super) struct OpenCatalog(pub Slot);

#[derive(Component)]
pub(super) struct Catalog {
    slot: Slot,
    page: usize,
    omega: bool,
    /// Ticks since a page started to turn, and whether it turns forwards.
    flip: Option<(f32, bool)>,
}

impl Catalog {
    /// "catalog/left.png" or "catalog/omega-left.png".
    fn art(&self, name: &str) -> String {
        let omega = if self.omega { "omega-" } else { "" };
        format!("catalog/{omega}{name}.png")
    }
}

/// The two pages with their cards.
#[derive(Component)]
struct Content;

#[derive(Component)]
struct Flip;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(open)
        .add_systems(Update, (turn, build).chain());
}

fn open(
    open: On<OpenCatalog>,
    mut commands: Commands,
    mut session: ResMut<Session>,
    route: Res<State<Route>>,
    mut hint: ResMut<Hint>,
) {
    // The first catalog ever comes with a tutorial.
    if let Err(refusal) = session.open_catalog() {
        warn!("can't open the catalog: {refusal}");
        return;
    }
    hint.0 = None;
    commands.spawn((
        DespawnOnExit(*route.get()),
        Catalog {
            slot: open.0,
            page: 0,
            omega: session.profile().bonus_level(BonusItem::OmegaCatalog) > 0,
            flip: None,
        },
        Modal,
        at(0.0, 0.0, layer::HUD),
        children![Picture::new("ui/dim.png").size(STAGE)],
    ));
}

/// Starts turning to the next or previous page, if there is one.
fn flip(catalog: &mut Mut<Catalog>, session: &Session, forwards: bool) {
    let pages = session.catalog(catalog.slot).len();
    let possible = if forwards {
        catalog.page + 1 < pages
    } else {
        catalog.page > 0
    };
    if catalog.flip.is_some() || !possible {
        return;
    }
    if session.options().animations {
        catalog.flip = Some((0.0, forwards));
    } else if forwards {
        catalog.page += 1;
    } else {
        catalog.page -= 1;
    }
}

pub(super) fn keyboard(
    mut commands: Commands,
    keys: Res<Keys>,
    session: Res<Session>,
    mut hint: ResMut<Hint>,
    mut catalogs: Query<(Entity, &mut Catalog)>,
    modals: Query<(), With<Modal>>,
) {
    // The options may be open on top.
    if modals.iter().count() != 1 || session.tutorial().is_some() {
        return;
    }
    for (entity, mut catalog) in &mut catalogs {
        for key in keys.just_pressed() {
            match key {
                FlashKey::RIGHT | FlashKey::LEFT => {
                    hint.0 = None;
                    flip(&mut catalog, &session, key == FlashKey::RIGHT);
                }
                FlashKey(27) => {
                    hint.0 = None;
                    commands.entity(entity).despawn();
                }
                _ => {}
            }
        }
    }
}

fn turn(
    time: Res<Time<Real>>,
    mut catalogs: Query<&mut Catalog>,
    mut flips: Query<&mut Picture, With<Flip>>,
) {
    for mut catalog in &mut catalogs {
        let Some((age, forwards)) = catalog.flip else {
            continue;
        };
        let age = age + time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
        if age >= FLIP_TICKS {
            catalog.flip = None;
            if forwards {
                catalog.page += 1;
            } else {
                catalog.page -= 1;
            }
            continue;
        }
        // The pages are only rebuilt at the start and the end.
        catalog.bypass_change_detection().flip = Some((age, forwards));
        for mut picture in &mut flips {
            let frames = picture.info.frames;
            let step = ((age / FLIP_TICKS * frames as f32) as usize).min(frames - 1);
            let frame = if forwards { step } else { frames - 1 - step };
            if picture.frame != frame {
                picture.frame = frame;
            }
        }
    }
}

fn build(
    mut commands: Commands,
    session: Res<Session>,
    catalogs: Query<(Entity, Ref<Catalog>)>,
    content: Query<Entity, Or<(With<Content>, With<Flip>)>>,
) {
    for (root, catalog) in &catalogs {
        if !catalog.is_changed() {
            continue;
        }
        for old in &content {
            commands.entity(old).despawn();
        }
        let pages = session.catalog(catalog.slot);
        spread(&mut commands, root, &catalog, &pages);
        if let Some((_, forwards)) = catalog.flip {
            let name = catalog.art("flip");
            let place = art::info(&name).point("/stage").unwrap_or_default();
            let last = art::info(&name).frames - 1;
            commands.spawn((
                Flip,
                Picture::new(&name).frame(if forwards { 0 } else { last }),
                rel(place.x, place.y, 10.0),
                ChildOf(root),
            ));
        }
    }
}

fn spread(commands: &mut Commands, root: Entity, catalog: &Catalog, pages: &[Page]) {
    // The turning leaf uncovers one new page at once; the other old one stays until it is covered.
    let (left, right) = match catalog.flip {
        Some((_, true)) => (catalog.page, catalog.page + 1),
        Some((_, false)) => (catalog.page - 1, catalog.page),
        None => (catalog.page, catalog.page),
    };
    let (Some(left_page), Some(right_page)) = (pages.get(left), pages.get(right)) else {
        return;
    };
    // Nothing can be bought while a page turns.
    let resting = catalog.flip.is_none();
    let heading = format!("{} catalog", catalog.slot.name());
    for (side, cards, title, number) in [
        ("left", &left_page.left, heading, left * 2 + 1),
        (
            "right",
            &right_page.right,
            catalog.slot.description_title().to_owned(),
            right * 2 + 2,
        ),
    ] {
        let name = catalog.art(side);
        let info = art::info(&name);
        let place = info.point("/stage").unwrap_or_default();
        let sheet = commands
            .spawn((
                Content,
                Picture::new(&name),
                rel(place.x, place.y, 1.0),
                ChildOf(root),
            ))
            .id();
        for (path, text) in [("/title", title), ("/number", number.to_string())] {
            if let Some(field) = info.text_box(path) {
                commands.spawn((Label::in_box(&field, text), ChildOf(sheet)));
            }
        }
        for (row, card) in cards.iter().enumerate() {
            let place = info.point(&format!("/cards/{row}")).unwrap_or_default();
            if let Some(card) = card {
                spawn_card(commands, sheet, catalog, card, place, row == 1, resting);
            }
        }
    }

    if !resting {
        return;
    }
    for (name, forwards, possible) in [
        ("next", true, catalog.page + 1 < pages.len()),
        ("previous", false, catalog.page > 0),
    ] {
        if !possible {
            continue;
        }
        let name = catalog.art(name);
        let place = art::info(&name).point("/stage").unwrap_or_default();
        commands
            .spawn((
                Content,
                button(&name),
                rel(place.x, place.y, 6.0),
                ChildOf(root),
            ))
            .observe(
                move |_: On<Clicked>,
                      session: Res<Session>,
                      mut hint: ResMut<Hint>,
                      mut catalogs: Query<&mut Catalog>| {
                    hint.0 = None;
                    for mut catalog in &mut catalogs {
                        flip(&mut catalog, &session, forwards);
                    }
                },
            );
    }
    let place = art::info("ui/close.png")
        .point("/catalog_stage")
        .unwrap_or_default();
    commands
        .spawn((
            Content,
            button("ui/close.png"),
            rel(place.x, place.y, 7.0),
            ChildOf(root),
        ))
        .observe(
            |_: On<Clicked>,
             mut commands: Commands,
             mut hint: ResMut<Hint>,
             catalogs: Query<Entity, With<Catalog>>| {
                hint.0 = None;
                for catalog in &catalogs {
                    commands.entity(catalog).despawn();
                }
            },
        );
}

/// Idle, over and equipped are the frames of a card.
#[derive(Component)]
struct CardFrame {
    equipped: bool,
}

fn spawn_card(
    commands: &mut Commands,
    sheet: Entity,
    catalog: &Catalog,
    card: &Card,
    place: Vec2,
    bottom: bool,
    resting: bool,
) {
    let name = if card.item.is_omega() {
        "catalog/omega-card.png"
    } else {
        "catalog/card.png"
    };
    let info = art::info(name);
    let slot = catalog.slot;
    let index = card.item.index;
    let equipped = card.state == CardState::Equipped;
    let hidden = card.state == CardState::Hidden;
    let entity = commands
        .spawn((
            Hotspot::new(0.0, 0.0, 268.0, 166.0).enabled(resting),
            rel(place.x, place.y, 1.0),
            ChildOf(sheet),
        ))
        .observe(
            move |_: On<Clicked>,
                  mut commands: Commands,
                  mut session: ResMut<Session>,
                  mut hint: ResMut<Hint>,
                  mut catalogs: Query<&mut Catalog>| {
                match session.choose_item(slot, index) {
                    Ok(Purchase::Bought) => commands.play_sfx("cash"),
                    Ok(Purchase::Equipped) => commands.play_sfx("equip"),
                    // Too expensive, or already on: the original does nothing either.
                    Ok(Purchase::Unchanged) | Err(_) => return,
                }
                hint.0 = None;
                for mut catalog in &mut catalogs {
                    catalog.set_changed();
                }
            },
        )
        .id();
    // The Brick gives nothing away until it is bought.
    if hidden {
        return;
    }
    commands.entity(entity).insert((
        Picture::new(name).frame(if equipped { 2 } else { 0 }),
        CardFrame { equipped },
    ));
    let text = HintText {
        title: card.item.title.to_owned(),
        price: card
            .price
            .map_or_else(String::new, |price| format!("- {price} $")),
        text: card.item.description.to_owned(),
        too_dear: card.state == CardState::CannotAfford,
        on_top: bottom,
    };
    commands
        .entity(entity)
        .observe(
            move |over: On<Entered>,
                  mut hint: ResMut<Hint>,
                  mut cards: Query<(&CardFrame, &mut Picture)>| {
                hint.0 = Some(text.clone());
                if let Ok((card, mut picture)) = cards.get_mut(over.entity)
                    && !card.equipped
                {
                    picture.frame = 1;
                }
            },
        )
        .observe(
            |out: On<Left>,
             mut hint: ResMut<Hint>,
             mut cards: Query<(&CardFrame, &mut Picture)>| {
                hint.0 = None;
                if let Ok((card, mut picture)) = cards.get_mut(out.entity)
                    && !card.equipped
                {
                    picture.frame = 0;
                }
            },
        );

    // Drawn at 85 % when it is too expensive.
    let alpha = if card.state == CardState::CannotAfford {
        0.85
    } else {
        1.0
    };
    if let Some([x, y, width, height]) = info
        .value("/icon")
        .and_then(|icon| serde_json::from_value::<[f32; 4]>(icon.clone()).ok())
    {
        commands.spawn((
            Picture::new(item_art(card.item))
                .size(Vec2::new(width, height))
                .alpha(alpha),
            rel(x + width / 2.0, y + height / 2.0, 1.0),
            ChildOf(entity),
        ));
    }
    let price = match card.price {
        Some(0) => "Free".to_owned(),
        Some(price) => format!("{price} $"),
        None => String::new(),
    };
    for (path, text) in [
        ("/name", card.item.name.to_owned()),
        ("/family", card.item.family().to_owned()),
        ("/price", price),
    ] {
        if let Some(field) = info.text_box(path) {
            commands.spawn((Label::in_box(&field, text), ChildOf(entity)));
        }
    }
    gauges(commands, entity, info, slot, card);
    let stamp = match card.state {
        CardState::Equipped => Some("catalog/stamp-equipped.png"),
        CardState::Owned => Some("catalog/stamp-owned.png"),
        CardState::CannotAfford => Some("catalog/stamp-too-expensive.png"),
        CardState::ForSale | CardState::Hidden => None,
    };
    if let (Some(stamp), Some(place)) = (stamp, info.point("/stamp")) {
        commands.spawn((
            Picture::new(stamp),
            rel(place.x, place.y, 3.0).with_rotation(turned(-8.0)),
            ChildOf(entity),
        ));
    }
}

fn gauges(commands: &mut Commands, entity: Entity, info: &art::ArtInfo, slot: Slot, card: &Card) {
    for (row, (gauge, label)) in card.gauges.iter().zip(slot.gauge_labels()).enumerate() {
        if let Some(field) = info.text_box(&format!("/gauges/{row}/label")) {
            commands.spawn((Label::in_box(&field, label), ChildOf(entity)));
        }
        let Some([x, y, _, height]) = info
            .value(&format!("/gauges/{row}/rect"))
            .and_then(|rect| serde_json::from_value::<[f32; 4]>(rect.clone()).ok())
        else {
            continue;
        };
        match *gauge {
            Gauge::Fill(fill) => {
                let size = art::info("catalog/gauge.png").size;
                let width = (size.x * f32::from(fill) / 400.0).max(0.5);
                commands.spawn((
                    Picture::new("catalog/gauge.png").crop(Rect::new(0.0, 0.0, width, size.y)),
                    rel(x, y, 1.0),
                    ChildOf(entity),
                ));
            }
            Gauge::Uses(uses) => {
                // Frame 1 stands for a boost that is held instead of fired.
                let (count, frame) = if uses == 0 { (1, 1) } else { (uses, 0) };
                for shot in 0..count {
                    commands.spawn((
                        Picture::new("catalog/shot.png").frame(frame),
                        rel(x + 7.0 + 15.0 * f32::from(shot), y + height / 2.0, 1.5),
                        ChildOf(entity),
                    ));
                }
            }
        }
    }
}

/// The heading of the right page.
trait DescriptionTitle {
    fn description_title(self) -> &'static str;
}

impl DescriptionTitle for Slot {
    fn description_title(self) -> &'static str {
        match self {
            Slot::Sleigh => "For the ramp",
            Slot::Glider | Slot::Boost => "For the air",
            Slot::Payload => "For the ice",
        }
    }
}
