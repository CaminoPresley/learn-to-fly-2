//! What can be bought with cash: the four equipment slots and the three upgrades.
//!
//! Names, prices and stats come from `scripts/Main timeline.as` L4019-L4090. The script only has
//! the names; the descriptions were drawn in the shop's hint box and are quoted here from the
//! Learn To Fly Wiki, spelling included. Only the texts of the empty slots (index 0) are new.

use serde::{Deserialize, Serialize};

use crate::flight::config::{BoostStats, GliderStats, PayloadStats, SleighStats};

/// One of the four shop slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Slot {
    Sleigh,
    Glider,
    Boost,
    Payload,
}

impl Slot {
    pub const ALL: [Slot; 4] = [Slot::Sleigh, Slot::Glider, Slot::Boost, Slot::Payload];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Sleigh => "Sleigh",
            Slot::Glider => "Glider",
            Slot::Boost => "Boost",
            Slot::Payload => "Payload",
        }
    }

    /// Text of the hint box when hovering the slot in the shop. Only the first one is original.
    pub fn description(self) -> &'static str {
        match self {
            Slot::Sleigh => {
                "Used on the ramp, they increase your initial acceleration and your take-off speed."
            }
            Slot::Glider => {
                "Used in the air, they keep you there. Pay attention to the top speed: past the redzone, you lose speed quickly."
            }
            Slot::Boost => {
                "Used in the air, they push you wherever you are pointing. Some can be held, others fire once or four times."
            }
            Slot::Payload => {
                "Used on icebergs. The heavier the payload, the harder you hit. Explosives go off when the hit was not enough."
            }
        }
    }

    /// Number of entries including the empty one at index 0.
    pub fn len(self) -> usize {
        match self {
            Slot::Sleigh => SLEIGHS.len(),
            Slot::Glider => GLIDERS.len(),
            Slot::Boost => BOOSTS.len(),
            Slot::Payload => PAYLOADS.len(),
        }
    }

    /// Always false; here because clippy wants it next to [`Slot::len`].
    pub fn is_empty(self) -> bool {
        false
    }

    pub fn items(self) -> impl Iterator<Item = &'static Item> {
        (0..self.len()).map(move |index| self.item(index))
    }

    /// # Panics
    /// If `index` is not below [`Slot::len`].
    pub fn item(self, index: usize) -> &'static Item {
        match self {
            Slot::Sleigh => &SLEIGHS[index].item,
            Slot::Glider => &GLIDERS[index].item,
            Slot::Boost => &BOOSTS[index].item,
            Slot::Payload => &PAYLOADS[index].item,
        }
    }

    /// The labels of the two gauges on each catalog card.
    pub fn gauge_labels(self) -> [&'static str; 2] {
        match self {
            Slot::Sleigh => ["Speed", "Take-off"],
            Slot::Glider => ["Flight", "Top speed"],
            Slot::Boost => ["Thrust", "Type"],
            Slot::Payload => ["Power", "Weight"],
        }
    }

    /// `getMeter` (L4098): the two gauges of an item, relative to the best item of the slot.
    pub fn gauges(self, index: usize) -> [Gauge; 2] {
        let of = |stat: fn(usize) -> f64| {
            let best = (0..self.len()).map(stat).fold(0.0, f64::max);
            Gauge::Fill((stat(index) / best * 400.0).ceil().max(1.0) as u16)
        };
        match self {
            Slot::Sleigh => [
                of(|i| SLEIGHS[i].stats.speed),
                of(|i| SLEIGHS[i].stats.jump),
            ],
            Slot::Glider => [of(|i| GLIDERS[i].flight), of(|i| GLIDERS[i].stats.red_zone)],
            Slot::Boost => [
                of(|i| BOOSTS[i].stats.thrust),
                Gauge::Uses(BOOSTS[index].stats.kind),
            ],
            Slot::Payload => [of(|i| PAYLOADS[i].stats.power), of(|i| PAYLOADS[i].weight)],
        }
    }
}

/// One gauge of a catalog card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    /// 1 to 400, the frame of the original gauge. 400 is full.
    Fill(u16),
    /// How a boost fires: 0 = held, otherwise the number of shots.
    Uses(u8),
}

/// The part of an item the shop shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub slot: Slot,
    pub index: usize,
    pub name: &'static str,
    /// Heading of the hint box. Differs from the name for three gliders.
    pub title: &'static str,
    pub description: &'static str,
    pub cost: i64,
}

impl Item {
    /// Only sold in the Omega Catalog.
    pub fn is_omega(&self) -> bool {
        match self.slot {
            Slot::Sleigh => self.index >= 8,
            Slot::Glider => self.index >= 15,
            Slot::Boost => self.index >= 12,
            Slot::Payload => self.index >= 8,
        }
    }

    /// The Brick: free, hidden in the glider catalog, and in Story mode only.
    pub fn is_secret(&self) -> bool {
        self.slot == Slot::Glider && self.index == BRICK
    }

    /// The type shown on a boost's card, or the family of any other item.
    pub fn family(&self) -> &'static str {
        match (self.slot, self.index) {
            (_, 0) => "",
            (Slot::Sleigh, i) if SLEIGHS[i].stats.jump > 0.0 => "Active sleigh",
            (Slot::Sleigh, _) => "Regular sleigh",
            (Slot::Glider, i) if GLIDERS[i].stats.prop_lift > 0.0 => "Propelled glider",
            (Slot::Glider, i) if GLIDERS[i].stats.lift_min > 0.0 => "Passive glider",
            (Slot::Glider, _) => "Regular glider",
            (Slot::Boost, i) => match BOOSTS[i].stats.kind {
                0 => "Toggled",
                1 => "One shot",
                _ => "4-shot",
            },
            (Slot::Payload, i) if PAYLOADS[i].stats.boom > 0.0 => "Explosive payload",
            (Slot::Payload, _) => "Regular payload",
        }
    }
}

/// Glider index of The Brick.
pub const BRICK: usize = 14;
/// Index of the payload that changes the Pacifist movie.
pub const NUCLEAR_WARHEAD: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sleigh {
    pub item: Item,
    pub stats: SleighStats,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glider {
    pub item: Item,
    /// `stat_glider_flight`, only used by the card's gauge.
    pub flight: f64,
    pub stats: GliderStats,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boost {
    pub item: Item,
    pub stats: BoostStats,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Payload {
    pub item: Item,
    /// `stat_payload_weight`, only used by the card's gauge.
    pub weight: f64,
    pub stats: PayloadStats,
}

/// One of the three upgrades bought by level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Upgrade {
    RampLength,
    RampHeight,
    Fuel,
}

/// The script's tables go on to level 21, but the shop stops at 10 (L2534).
pub const MAX_UPGRADE_LEVEL: u8 = 10;

const LENGTH_COST: [i64; 11] = [0, 10, 40, 150, 250, 500, 800, 1300, 2500, 5000, 8500];
const HEIGHT_COST: [i64; 11] = [0, 20, 50, 200, 350, 650, 1000, 2000, 3500, 6000, 10000];
const FUEL_COST: [i64; 11] = [0, 50, 100, 250, 500, 850, 1250, 2000, 3500, 6000, 10000];
const LENGTH: [f64; 11] = [
    -85.0, -185.0, -330.0, -550.0, -915.0, -1500.0, -2500.0, -3500.0, -4500.0, -5500.0, -7500.0,
];
const HEIGHT: [f64; 11] = [
    350.0, 450.0, 550.0, 750.0, 1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 4000.0, 5000.0,
];
const FUEL: [f64; 11] = [
    23.0, 30.0, 40.0, 55.0, 70.0, 90.0, 115.0, 145.0, 180.0, 240.0, 350.0,
];

impl Upgrade {
    pub const ALL: [Upgrade; 3] = [Upgrade::RampLength, Upgrade::RampHeight, Upgrade::Fuel];

    pub fn name(self) -> &'static str {
        match self {
            Upgrade::RampLength => "Ramp Length",
            Upgrade::RampHeight => "Ramp Height",
            Upgrade::Fuel => "Fuel",
        }
    }

    /// Text of the hint box. Written for this port.
    pub fn description(self) -> &'static str {
        match self {
            Upgrade::RampLength => {
                "A longer ramp means more time to pick up speed before take-off."
            }
            Upgrade::RampHeight => {
                "A higher ramp means a longer way down. Which, for once, is a good thing."
            }
            Upgrade::Fuel => "More fuel for your boosts. Does nothing without a boost, obviously.",
        }
    }

    /// Price of buying `level` directly, whatever the current level is.
    ///
    /// # Panics
    /// If `level` is above [`MAX_UPGRADE_LEVEL`].
    pub fn cost(self, level: u8) -> i64 {
        let table = match self {
            Upgrade::RampLength => &LENGTH_COST,
            Upgrade::RampHeight => &HEIGHT_COST,
            Upgrade::Fuel => &FUEL_COST,
        };
        table[usize::from(level)]
    }

    /// The raw value the flight uses at `level`.
    ///
    /// # Panics
    /// If `level` is above [`MAX_UPGRADE_LEVEL`].
    pub fn value(self, level: u8) -> f64 {
        let table = match self {
            Upgrade::RampLength => &LENGTH,
            Upgrade::RampHeight => &HEIGHT,
            Upgrade::Fuel => &FUEL,
        };
        table[usize::from(level)]
    }
}

pub static SLEIGHS: [Sleigh; 10] = [
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 0,
            name: "None",
            title: "None",
            description: "No sleigh. The dummy goes down the ramp on its belly.",
            cost: 0,
        },
        stats: SleighStats {
            index: 0,
            speed: 0.29,
            friction: 0.9905,
            takeoff_mult: 0.0,
            jump: 0.0,
            takeoff: 2.0,
            spin: 2.0,
            gravity: 0.6,
            resistance: 0.92,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 1,
            name: "The Plank",
            title: "The Plank",
            description: "According to our research, rough edges and extra nails should increase speed while reducing friction!",
            cost: 25,
        },
        stats: SleighStats {
            index: 1,
            speed: 0.52,
            friction: 0.995,
            takeoff_mult: 0.000007,
            jump: 0.0,
            takeoff: 2.0,
            spin: 3.0,
            gravity: 0.5,
            resistance: 0.92,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 2,
            name: "The Plank Mark II",
            title: "The Plank Mark II",
            description: "Though it cannot be explained, the smooth edges seem to increase performance. We also removed the nails...",
            cost: 125,
        },
        stats: SleighStats {
            index: 2,
            speed: 0.64,
            friction: 0.997,
            takeoff_mult: 0.00001,
            jump: 0.0,
            takeoff: 2.0,
            spin: 2.0,
            gravity: 0.5,
            resistance: 0.93,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 3,
            name: "Good Ol' Sled",
            title: "Good Ol' Sled",
            description: "Available in natural finish, wood, brown and clear coating",
            cost: 750,
        },
        stats: SleighStats {
            index: 3,
            speed: 0.78,
            friction: 0.999,
            takeoff_mult: 0.000013,
            jump: 0.0,
            takeoff: 1.8,
            spin: 2.0,
            gravity: 0.6,
            resistance: 0.94,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 4,
            name: "Bobsleigh",
            title: "Bobsleigh",
            description: "The ultimate solution when looking for speed, acceleration, control, and coolness factor",
            cost: 2500,
        },
        stats: SleighStats {
            index: 4,
            speed: 1.0,
            friction: 1.01,
            takeoff_mult: 0.00002,
            jump: 0.0,
            takeoff: 1.3,
            spin: 0.5,
            gravity: 0.7,
            resistance: 0.98,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 5,
            name: "Spring Box",
            title: "Spring Box",
            description: "Placing a spring on THE PLANK resulted in a particular takeoff. The test subject crashed violently, but we made some changes since then...",
            cost: 100,
        },
        stats: SleighStats {
            index: 5,
            speed: 0.4,
            friction: 0.985,
            takeoff_mult: 0.0,
            jump: 15.0,
            takeoff: 2.0,
            spin: 4.0,
            gravity: 0.6,
            resistance: 0.9,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 6,
            name: "El Bouncy",
            title: "El Bouncy",
            description: "Concept from the Spring Box was improved to allow further comfort and vertical launch.",
            cost: 500,
        },
        stats: SleighStats {
            index: 6,
            speed: 0.47,
            friction: 0.986,
            takeoff_mult: 0.0,
            jump: 40.0,
            takeoff: 2.0,
            spin: 3.0,
            gravity: 0.6,
            resistance: 0.9,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 7,
            name: "(ka)Boom Box",
            title: "(ka)Boom Box",
            description: "Very little is known on the risk of using high explosive to achieve flight, but lying face-down on a bed of C4 can't be all that bad!",
            cost: 2500,
        },
        stats: SleighStats {
            index: 7,
            speed: 0.54,
            friction: 0.987,
            takeoff_mult: 0.0,
            jump: 100.0,
            takeoff: 2.0,
            spin: 2.0,
            gravity: 0.6,
            resistance: 0.92,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 8,
            name: "SuperSlide",
            title: "SuperSlide",
            description: "This is your regular bobsleigh... on steroids. Alright, alright, it's just a paint job and a really nice decal.",
            cost: 10000,
        },
        stats: SleighStats {
            index: 8,
            speed: 1.1,
            friction: 1.02,
            takeoff_mult: 0.00005,
            jump: 0.0,
            takeoff: 1.3,
            spin: 2.0,
            gravity: 0.6,
            resistance: 0.95,
        },
    },
    Sleigh {
        item: Item {
            slot: Slot::Sleigh,
            index: 9,
            name: "Omega Coil",
            title: "Omega Coil",
            description: "Scientists still have yet to figure out why spray-painting a coil gold makes it incredibly powerful.",
            cost: 15000,
        },
        stats: SleighStats {
            index: 9,
            speed: 0.6,
            friction: 0.989,
            takeoff_mult: 0.00002,
            jump: 350.0,
            takeoff: 2.0,
            spin: 2.0,
            gravity: 0.6,
            resistance: 0.93,
        },
    },
];

pub static GLIDERS: [Glider; 17] = [
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 0,
            name: "None",
            title: "None",
            description: "No glider. Nothing but flippers, and we know how that ends.",
            cost: 0,
        },
        flight: 0.0,
        stats: GliderStats {
            index: 0,
            red_zone: 50.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.02,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.7,
            spin_red_zone: 25.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 1,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 1,
            name: "Kite",
            title: "Kite",
            description: "Want the fun of hang-gliding without the costs associated with it? Gliders are the most overrated pieces of equipment anyway...",
            cost: 15,
        },
        flight: 1.0,
        stats: GliderStats {
            index: 1,
            red_zone: 25.0,
            gliding_speed: 10.0,
            falling_speed: 2.0,
            control: 0.1,
            catch: 0.7,
            upcatch: 0.6,
            lift_max: 0.3,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.2,
            spin_red_zone: 25.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 1,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 2,
            name: "Old Glider",
            title: "Beat-Up Glider",
            description: "Ebay said it was 'brand new' :(",
            cost: 200,
        },
        flight: 2.0,
        stats: GliderStats {
            index: 2,
            red_zone: 60.0,
            gliding_speed: 12.0,
            falling_speed: 3.0,
            control: 0.15,
            catch: 0.73,
            upcatch: 0.63,
            lift_max: 0.33,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.0,
            spin_red_zone: 40.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 2,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 3,
            name: "Hang Glider",
            title: "Hang Glider",
            description: "Entry-level hang glider with good flight capability, control and reliability.",
            cost: 800,
        },
        flight: 3.0,
        stats: GliderStats {
            index: 3,
            red_zone: 100.0,
            gliding_speed: 25.0,
            falling_speed: 4.0,
            control: 0.3,
            catch: 0.76,
            upcatch: 0.66,
            lift_max: 0.36,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.1,
            spin_red_zone: 65.0,
            gravity: 0.4,
            float: 0.125,
            pile_offset: 0.0,
            hud: 3,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 4,
            name: "H.I.G.H. Tech",
            title: "H.I.G.H. Tech",
            description: "Years of research in nanotechnology were required for this amazing product to reach this particular shade of green. Beautiful...",
            cost: 5000,
        },
        flight: 4.0,
        stats: GliderStats {
            index: 4,
            red_zone: 250.0,
            gliding_speed: 50.0,
            falling_speed: 5.0,
            control: 0.5,
            catch: 0.79,
            upcatch: 0.69,
            lift_max: 0.395,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.2,
            spin_red_zone: 120.0,
            gravity: 0.4,
            float: 0.1,
            pile_offset: 0.0,
            hud: 7,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 5,
            name: "UltraLight Trike",
            title: "UltraLight Trike",
            description: "For all aviation enthusiasts who don't mind putting their lives at stake if it means flying!",
            cost: 1500,
        },
        flight: 4.0,
        stats: GliderStats {
            index: 5,
            red_zone: 175.0,
            gliding_speed: 40.0,
            falling_speed: 10.0,
            control: 0.5,
            catch: 0.8,
            upcatch: 0.7,
            lift_max: 0.36,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.6,
            spin_red_zone: 140.0,
            gravity: 0.4,
            float: 0.0,
            pile_offset: 40.0,
            hud: 12,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 6,
            name: "UltraLight Aircraft",
            title: "UltraLight Aircraft",
            description: "Mini-airplane offering amongst the best top-speed on the market, though they offer less control than hang-gliders.",
            cost: 7500,
        },
        flight: 5.0,
        stats: GliderStats {
            index: 6,
            red_zone: 300.0,
            gliding_speed: 40.0,
            falling_speed: 20.0,
            control: 0.75,
            catch: 0.8,
            upcatch: 0.7,
            lift_max: 0.39,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.7,
            spin_red_zone: 200.0,
            gravity: 0.4,
            float: 0.0,
            pile_offset: 50.0,
            hud: 7,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 7,
            name: "Pingu Balloon",
            title: "Pingu Balloon",
            description: "If you seriously hope to fly by strapping a balloon to your back... this item is a must!",
            cost: 25,
        },
        flight: 4.0,
        stats: GliderStats {
            index: 7,
            red_zone: 15.0,
            gliding_speed: 12.0,
            falling_speed: 3.0,
            control: 0.05,
            catch: 0.1,
            upcatch: 0.2,
            lift_max: 0.37,
            lift_min: 0.15,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.2,
            spin_red_zone: 15.0,
            gravity: 0.4,
            float: 0.4,
            pile_offset: 0.0,
            hud: 1,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 8,
            name: "Umbrella",
            title: "Umbrella",
            description: "Because part of flying is simply 'not falling'",
            cost: 125,
        },
        flight: 5.0,
        stats: GliderStats {
            index: 8,
            red_zone: 25.0,
            gliding_speed: 20.0,
            falling_speed: 7.0,
            control: 0.06,
            catch: 0.5,
            upcatch: 0.45,
            lift_max: 0.38,
            lift_min: 0.18,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.3,
            spin_red_zone: 25.0,
            gravity: 0.4,
            float: 0.2,
            pile_offset: 0.0,
            hud: 1,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 9,
            name: "Parachute",
            title: "Parasail",
            description: "Welcome to the world of passive flight. It's not about getting air, it's about stopping the fall.",
            cost: 500,
        },
        flight: 6.0,
        stats: GliderStats {
            index: 9,
            red_zone: 45.0,
            gliding_speed: 25.0,
            falling_speed: 10.0,
            control: 0.08,
            catch: 0.5,
            upcatch: 0.55,
            lift_max: 0.39,
            lift_min: 0.23,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.3,
            spin_red_zone: 45.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 8,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 10,
            name: "Zeppelin",
            title: "Zeppelin",
            description: "Using the Zeppelin assures a long and easy flight. Its shape allows it to reach speed much higher than other passive devices.",
            cost: 3500,
        },
        flight: 7.0,
        stats: GliderStats {
            index: 10,
            red_zone: 100.0,
            gliding_speed: 40.0,
            falling_speed: 15.0,
            control: 0.1,
            catch: 0.7,
            upcatch: 0.65,
            lift_max: 0.395,
            lift_min: 0.28,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 0.8,
            spin_red_zone: 100.0,
            gravity: 0.4,
            float: 0.6,
            pile_offset: 0.0,
            hud: 3,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 11,
            name: "Old Fan",
            title: "Old Fan",
            description: "When budget is a concern and you REALLY want that helicopter style, try out the NEW Old Fan!",
            cost: 350,
        },
        flight: 10.0,
        stats: GliderStats {
            index: 11,
            red_zone: 50.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.1,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.42,
            prop_resist_x: 0.995,
            prop_resist_y: 0.991,
            prop_fuel: 275.0,
            prop_decay: 25.0,
            spin: 1.2,
            spin_red_zone: 50.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 5,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 12,
            name: "Propeller",
            title: "Propel-it",
            description: "Part of a DIY project, Propel-it allows you to install a propeller on just about anything you can think of. Neverending possibilities!",
            cost: 2250,
        },
        flight: 15.0,
        stats: GliderStats {
            index: 12,
            red_zone: 100.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.1,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.55,
            prop_resist_x: 0.998,
            prop_resist_y: 0.992,
            prop_fuel: 550.0,
            prop_decay: 35.0,
            spin: 1.5,
            spin_red_zone: 100.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 4,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 13,
            name: "Whirlybird 512",
            title: "Whirlybird 512",
            description: "The smallest helicopter in the world. Model 511 was abandoned after several injuries, coma and death of users. 512 is fixed they say...",
            cost: 5500,
        },
        flight: 20.0,
        stats: GliderStats {
            index: 13,
            red_zone: 200.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.1,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.77,
            prop_resist_x: 0.9991,
            prop_resist_y: 0.991,
            prop_fuel: 1150.0,
            prop_decay: 50.0,
            spin: 2.0,
            spin_red_zone: 200.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 6,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 14,
            name: "The Brick",
            title: "The Brick",
            description: "Bad aerodynamics, unecessary weight, square... But seriously, when you're THIS cool, you don't bother for details.",
            cost: 0,
        },
        flight: 0.0,
        stats: GliderStats {
            index: 14,
            red_zone: 50.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.02,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.0,
            spin_red_zone: 25.0,
            gravity: 0.42,
            float: 0.15,
            pile_offset: 0.0,
            hud: 1,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 15,
            name: "Omeglider",
            title: "Omeglider",
            description: "Originally designed to reach outer space, it's now being sold because its previous owner completely forgot about space suits...",
            cost: 35000,
        },
        flight: 15.0,
        stats: GliderStats {
            index: 15,
            red_zone: 400.0,
            gliding_speed: 50.0,
            falling_speed: 10.0,
            control: 0.75,
            catch: 0.8,
            upcatch: 0.7,
            lift_max: 0.395,
            lift_min: 0.0,
            prop_lift: 0.0,
            prop_resist_x: 1.0,
            prop_resist_y: 1.0,
            prop_fuel: -1.0,
            prop_decay: -1.0,
            spin: 1.3,
            spin_red_zone: 250.0,
            gravity: 0.4,
            float: 0.15,
            pile_offset: 0.0,
            hud: 11,
        },
    },
    Glider {
        item: Item {
            slot: Slot::Glider,
            index: 16,
            name: "The Chopper",
            title: "The Chopper",
            description: "GET TO THE CHOPPA !!!11!1!one!",
            cost: 40000,
        },
        flight: 24.0,
        stats: GliderStats {
            index: 16,
            red_zone: 300.0,
            gliding_speed: 999.0,
            falling_speed: 998.0,
            control: 0.0,
            catch: 0.01,
            upcatch: 0.1,
            lift_max: 0.0,
            lift_min: 0.0,
            prop_lift: 0.99,
            prop_resist_x: 0.9997,
            prop_resist_y: 0.994,
            prop_fuel: 1600.0,
            prop_decay: 60.0,
            spin: 1.1,
            spin_red_zone: 225.0,
            gravity: 0.6,
            float: 0.15,
            pile_offset: 0.0,
            hud: 10,
        },
    },
];

pub static BOOSTS: [Boost; 15] = [
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 0,
            name: "None",
            title: "None",
            description: "No boost. Gravity will do all the work.",
            cost: 0,
        },
        stats: BoostStats {
            index: 0,
            kind: 0,
            thrust: 0.0,
            economy: 0.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 1,
            name: "Propulsor",
            title: "Propulsor",
            description: "Somewhere between a pocket-fan and a propeller is the propulsor. Cheap and easy to install, it offers very little thrust.",
            cost: 100,
        },
        stats: BoostStats {
            index: 1,
            kind: 0,
            thrust: 0.8,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 2,
            name: "Sugar Rocket",
            title: "Sugar Rocket",
            description: "Sure, KNO3 Rocket makes it all sound more powerful and high tech... but WAY less tasty!",
            cost: 250,
        },
        stats: BoostStats {
            index: 2,
            kind: 0,
            thrust: 1.5,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 3,
            name: "Pulse Jet",
            title: "Pulse Jet",
            description: "The valveless construction and simple design brings this jet engine to be sold at a price affordable enough for enthusiasts to use!",
            cost: 1000,
        },
        stats: BoostStats {
            index: 3,
            kind: 0,
            thrust: 2.4,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 4,
            name: "THOR Ramjet",
            title: "THOR Ramjet",
            description: "The most powerful and efficient jet engine currently available, the THOR Ramjet suffers from poor performance at speeds lower than 50 mph.",
            cost: 10000,
        },
        stats: BoostStats {
            index: 4,
            kind: 0,
            thrust: 4.0,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 5,
            name: "Air Balloon",
            title: "Air Balloon",
            description: "Pulling the string attached to the balloon tip releases a one time thrust of incredible power! (Whether incredibly strong or weak isn't specified)",
            cost: 35,
        },
        stats: BoostStats {
            index: 5,
            kind: 1,
            thrust: 0.5,
            economy: 1.5,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 6,
            name: "Canned Air",
            title: "Canned Air",
            description: "Operating on the same principles as the Air Balloon, the canned air offers increased thrust at a reasonable price!",
            cost: 150,
        },
        stats: BoostStats {
            index: 6,
            kind: 1,
            thrust: 1.2,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 7,
            name: "Rocket Firework",
            title: "Rocket Firework",
            description: "Propulsion, looks, and a big colored BOOM... but these are disarmed...",
            cost: 800,
        },
        stats: BoostStats {
            index: 7,
            kind: 1,
            thrust: 2.8,
            economy: 1.2,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 8,
            name: "Cruise Missile",
            title: "Cruise Missile",
            description: "Nothing beats the feeling of being strapped to a flying missile! We guarantee 99.9% of our missiles to be safely disarmed!",
            cost: 9500,
        },
        stats: BoostStats {
            index: 8,
            kind: 1,
            thrust: 5.5,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 9,
            name: "\"Whistle\" Rocket",
            title: "\"Whistle\" Rocket",
            description: "Good things come in small packages they say! These will offer you 4 small boost shots per flight!",
            cost: 175,
        },
        stats: BoostStats {
            index: 9,
            kind: 4,
            thrust: 1.0,
            economy: 3.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 10,
            name: "Auxiliary Boosters",
            title: "Auxiliary Boosters",
            description: "Usually seen on military planes, these boosters offer 4 short but powerful shots.",
            cost: 1250,
        },
        stats: BoostStats {
            index: 10,
            kind: 4,
            thrust: 2.0,
            economy: 4.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 11,
            name: "\"Lift-Off\"",
            title: "\"Lift-Off\"",
            description: "Often seen on space shuttles, these 4 booster engines offer uncomparable thrust in their category!",
            cost: 7500,
        },
        stats: BoostStats {
            index: 11,
            kind: 4,
            thrust: 3.6,
            economy: 3.6,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 12,
            name: "Omega Drive",
            title: "Omega Drive",
            description: "If you've never seen a penguin reaching mach 2, here's your chance.",
            cost: 25000,
        },
        stats: BoostStats {
            index: 12,
            kind: 0,
            thrust: 6.0,
            economy: 1.0,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 13,
            name: "Balloon Mk.II",
            title: "Balloon Mk.II",
            description: "Creators of the Air Balloon knew their design was ahead of their time. Using ALIEN technology they were able to reach their initial view of this propulsion system.",
            cost: 25000,
        },
        stats: BoostStats {
            index: 13,
            kind: 1,
            thrust: 8.0,
            economy: 1.2,
        },
    },
    Boost {
        item: Item {
            slot: Slot::Boost,
            index: 14,
            name: "Solid Booster",
            title: "Solid Booster",
            description: "Often seen on space shuttles, these 4 booster engines offer uncomparable thrust in their category!",
            cost: 25000,
        },
        stats: BoostStats {
            index: 14,
            kind: 4,
            thrust: 7.0,
            economy: 3.6,
        },
    },
];

pub static PAYLOADS: [Payload; 9] = [
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 0,
            name: "Snow",
            title: "Snow",
            description: "Plain snow, straight from the backyard. Free, light, and about as scary as it sounds.",
            cost: 0,
        },
        weight: 0.0,
        stats: PayloadStats {
            index: 0,
            power: 0.5,
            boom: 0.0,
            boom_out: 0.0,
            resist: 0.82,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 1,
            name: "Sand",
            title: "Sand",
            description: "Heavier than snow, it is very cheap and will increase impact force.",
            cost: 25,
        },
        weight: 1.0,
        stats: PayloadStats {
            index: 1,
            power: 1.0,
            boom: 0.0,
            boom_out: 0.0,
            resist: 0.88,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 2,
            name: "Iron Pellets",
            title: "Iron Pellets",
            description: "Further increasing weight and impact force, iron pellets are a very popular choice amongst iceberg haters.",
            cost: 175,
        },
        weight: 2.0,
        stats: PayloadStats {
            index: 2,
            power: 2.5,
            boom: 0.0,
            boom_out: 0.0,
            resist: 0.94,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 3,
            name: "Cast Iron",
            title: "Cast Iron",
            description: "Forget bags filled with anything, this lead-core/cast-iron envelope is sure to pack a punch against those frozen freaks.",
            cost: 1000,
        },
        weight: 5.0,
        stats: PayloadStats {
            index: 3,
            power: 6.0,
            boom: 0.0,
            boom_out: 0.0,
            resist: 0.97,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 4,
            name: "Osmium",
            title: "Osmium",
            description: "Twice the density of lead (and MANY times its price...) Osmium is the ultimate reusable solution.",
            cost: 10000,
        },
        weight: 10.0,
        stats: PayloadStats {
            index: 4,
            power: 13.0,
            boom: 0.0,
            boom_out: 0.0,
            resist: 1.0,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 5,
            name: "Dyna-MIGHT",
            title: "Dyna-MIGHT",
            description: "A single stick of these is enough to blow that fake penguin of yours off this planet! ...Oh, you're after the icebergs... that'll work too...",
            cost: 200,
        },
        weight: 1.0,
        stats: PayloadStats {
            index: 5,
            power: 0.6,
            boom: 250.0,
            boom_out: 55.0,
            resist: 0.85,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 6,
            name: "C4",
            title: "C4",
            description: "A simple name, a big reputation, C4 has been there for quite some time and what can we say... It gets the job done!",
            cost: 1500,
        },
        weight: 3.0,
        stats: PayloadStats {
            index: 6,
            power: 1.5,
            boom: 1750.0,
            boom_out: 70.0,
            resist: 0.89,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 7,
            name: "Nuclear Warhead",
            title: "Nuclear Warhead",
            description: "Now with reduced radiation fallout for all to enjoy this amazing firework show with some friends!",
            cost: 10000,
        },
        weight: 5.0,
        stats: PayloadStats {
            index: 7,
            power: 4.0,
            boom: 4500.0,
            boom_out: 90.0,
            resist: 0.93,
        },
    },
    Payload {
        item: Item {
            slot: Slot::Payload,
            index: 8,
            name: "Dark Matter",
            title: "Dark Matter",
            description: "Very little is known about dark matter, but penguins have been using it for years to crush obstacles that stood in their way.",
            cost: 25000,
        },
        weight: 8.0,
        stats: PayloadStats {
            index: 8,
            power: 15.0,
            boom: 0.0,
            boom_out: 0.0,
            resist: 0.98,
        },
    },
];
