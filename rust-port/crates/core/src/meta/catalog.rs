//! The catalog: which item sits on which card of which page.
//!
//! Layout from `scripts/Library/!Shop/!mc/shop_mag_page_*.as`; the Omega variants add one page or
//! fill blank cards.

use super::equipment::{BRICK, Gauge, Item, Slot};

/// Two facing pages with two cards each. `None` is a blank card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub left: [Option<usize>; 2],
    pub right: [Option<usize>; 2],
}

const fn spread(l1: usize, l2: usize, r1: usize, r2: usize) -> Spread {
    const fn card(index: usize) -> Option<usize> {
        if index == 0 { None } else { Some(index) }
    }
    Spread {
        left: [card(l1), card(l2)],
        right: [card(r1), card(r2)],
    }
}

static SLEIGH: [Spread; 2] = [spread(1, 2, 3, 4), spread(5, 6, 7, 0)];
static SLEIGH_OMEGA: [Spread; 3] = [spread(1, 2, 3, 4), spread(5, 6, 7, 0), spread(8, 9, 0, 0)];
static GLIDER: [Spread; 4] = [
    spread(1, 2, 3, 4),
    spread(5, 6, 7, 8),
    spread(9, 10, 11, 12),
    spread(13, BRICK, 0, 0),
];
static GLIDER_OMEGA: [Spread; 4] = [
    spread(1, 2, 3, 4),
    spread(5, 6, 7, 8),
    spread(9, 10, 11, 12),
    spread(13, BRICK, 15, 16),
];
static BOOST: [Spread; 3] = [spread(1, 2, 3, 4), spread(5, 6, 7, 8), spread(9, 10, 11, 0)];
static BOOST_OMEGA: [Spread; 4] = [
    spread(1, 2, 3, 4),
    spread(5, 6, 7, 8),
    spread(9, 10, 11, 0),
    spread(12, 13, 14, 0),
];
static PAYLOAD: [Spread; 2] = [spread(1, 2, 3, 4), spread(5, 6, 7, 0)];
static PAYLOAD_OMEGA: [Spread; 2] = [spread(1, 2, 3, 4), spread(5, 6, 7, 8)];

/// The spreads of a slot's catalog, before hiding The Brick.
pub fn spreads(slot: Slot, omega: bool) -> &'static [Spread] {
    match (slot, omega) {
        (Slot::Sleigh, false) => &SLEIGH,
        (Slot::Sleigh, true) => &SLEIGH_OMEGA,
        (Slot::Glider, false) => &GLIDER,
        (Slot::Glider, true) => &GLIDER_OMEGA,
        (Slot::Boost, false) => &BOOST,
        (Slot::Boost, true) => &BOOST_OMEGA,
        (Slot::Payload, false) => &PAYLOAD,
        (Slot::Payload, true) => &PAYLOAD_OMEGA,
    }
}

/// How a card looks and what clicking it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardState {
    /// Not owned and too expensive; drawn at 85% opacity.
    CannotAfford,
    ForSale,
    Owned,
    Equipped,
    /// The unowned Brick: draw nothing and show no hint, but let the player click it.
    Hidden,
}

/// A card ready to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub item: &'static Item,
    pub state: CardState,
    pub gauges: [Gauge; 2],
    /// The price, only while the item is not owned.
    pub price: Option<i64>,
}

/// A spread ready to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub left: [Option<Card>; 2],
    pub right: [Option<Card>; 2],
}
