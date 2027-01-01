//! Whole flights with an autopilot: what a kind of equipment reaches has to fit the distances of
//! the obstacles (90, 400, 1000, 2200 and 4500 ft) and what it earns has to fit the prices.

mod flight_support;

use flight_support::*;
use game_core::flight::config::GameMode;
use game_core::flight::scenery::{GROUND_END_WIDTH, GROUND_TILE_WIDTH, SEA_TILE_WIDTH};
use game_core::flight::*;
use game_core::meta::cash;
use game_core::meta::equipment::{BOOSTS, GLIDERS, PAYLOADS, SLEIGHS};

const FIRST_DAY: Loadout = Loadout {
    sleigh: 0,
    glider: 0,
    boost: 0,
    payload: 0,
    length: 0,
    height: 0,
    fuel: 0,
};
/// Plank, Kite, Air Balloon, Sand.
const EARLY: Loadout = Loadout {
    sleigh: 1,
    glider: 1,
    boost: 5,
    payload: 1,
    length: 2,
    height: 2,
    fuel: 1,
};
/// Plank Mark II, Hang Glider, Sugar Rocket, Iron Pellets.
const MID: Loadout = Loadout {
    sleigh: 2,
    glider: 3,
    boost: 2,
    payload: 2,
    length: 4,
    height: 4,
    fuel: 4,
};
/// Good Ol' Sled, UltraLight Aircraft, THOR Ramjet, Cast Iron.
const LATE: Loadout = Loadout {
    sleigh: 3,
    glider: 6,
    boost: 4,
    payload: 3,
    length: 8,
    height: 8,
    fuel: 8,
};
/// (ka)Boom Box, H.I.G.H. Tech, "Lift-Off", Osmium: the best of the normal shop.
const BEST: Loadout = Loadout {
    sleigh: 7,
    glider: 4,
    boost: 11,
    payload: 4,
    length: 10,
    height: 10,
    fuel: 10,
};
/// SuperSlide, Omeglider, Omega Drive, Dark Matter.
const OMEGA: Loadout = Loadout {
    sleigh: 8,
    glider: 15,
    boost: 12,
    payload: 8,
    length: 10,
    height: 10,
    fuel: 10,
};

const CLIMBS: [f64; 4] = [-60.0, -40.0, -20.0, 0.0];
const CRUISES: [f64; 5] = [-30.0, -15.0, -5.0, 5.0, 15.0];

fn pilots() -> impl Iterator<Item = Pilot> {
    CLIMBS.into_iter().flat_map(|climb| {
        CRUISES.into_iter().map(move |cruise| Pilot {
            climb,
            cruise,
            boost: true,
        })
    })
}

/// The result with the highest score of a few flying styles, like a player who has learnt the
/// equipment.
fn best(
    results: impl Iterator<Item = FlightResult>,
    score: impl Fn(&FlightResult) -> f64,
) -> FlightResult {
    results
        .max_by(|a, b| score(a).total_cmp(&score(b)))
        .unwrap()
}

/// The hardest hit on one obstacle.
fn hunt(config: FlightConfig, obstacle: usize) -> FlightResult {
    let results = pilots().flat_map(|pilot| {
        [5.0, 15.0, 40.0, 100.0, 300.0].map(|range| {
            let hunter = Hunter {
                pilot,
                obstacle,
                range,
            };
            fly(config, 3, |flight| hunter.input(flight), |_| {})
        })
    });
    best(results, |result| -result.obstacle_health[obstacle])
}

fn farthest(loadout: Loadout) -> FlightResult {
    let results =
        pilots().map(|pilot| fly(config(loadout), 3, |flight| pilot.input(flight), |_| {}));
    best(results, |result| result.stats.max_distance)
}

fn earnings(result: &FlightResult) -> i64 {
    let stats = result.stats;
    let mode = GameMode::Story;
    cash::altitude(stats.max_altitude, mode, 0)
        + cash::distance(stats.max_distance, mode, 0)
        + cash::duration(stats.duration, mode, 0)
        + cash::speed(stats.max_speed, mode, 0).max(0)
        + cash::destruction(stats.destruction, 0)
}

#[test]
fn every_tier_of_equipment_gets_where_it_should() {
    // (equipment, feet, dollars). What a tier earns in a day buys a part of the next one.
    let table = [
        // Belly first off the ramp, and then the Plank (25) or the Kite (15).
        (FIRST_DAY, 15.0..40.0, 25..50),
        // Up to the snowman at 90 ft; the next items cost 100 to 250.
        (EARLY, 60.0..150.0, 60..200),
        // Past the snowpile at 400 ft; the next items cost 750 to 1500.
        (MID, 400.0..1000.0, 300..1000),
        // Past the iceberg at 2200 ft; the next items cost 5500 to 10000.
        (LATE, 2200.0..6000.0, 2000..6000),
        // Over The Wall at 4500 ft; the Omega Catalog starts at 10000.
        (BEST, 4500.0..10000.0, 4000..10000),
        (OMEGA, 10000.0..20000.0, 10000..25000),
    ];
    for (loadout, feet, dollars) in table {
        let result = farthest(loadout);
        let (distance, earned) = (result.stats.max_distance, earnings(&result));
        assert!(feet.contains(&distance), "{loadout:?} flew {distance} ft");
        assert!(dollars.contains(&earned), "{loadout:?} earned ${earned}");
    }
}

/// Days it takes to break an obstacle, hitting it once a day.
fn siege(loadout: Loadout, obstacle: usize) -> Option<u32> {
    let mut config = config(loadout);
    for day in 1..=20 {
        let result = hunt(config, obstacle);
        if result.stats.destroyed[obstacle] {
            if obstacle == 4 {
                assert_eq!(result.ending, Ending::Cutscene(Cutscene::StoryOutro));
            }
            return Some(day);
        }
        if !result.touched_obstacle {
            return None;
        }
        config.obstacles[obstacle].health_left = result.obstacle_health[obstacle];
    }
    None
}

#[test]
fn obstacles_fall_in_the_order_the_story_expects() {
    const SNOWMAN: usize = 0;
    const SNOWPILE: usize = 1;
    const HILL: usize = 2;
    const ICEBERG: usize = 3;
    const WALL: usize = 4;
    assert_eq!(siege(FIRST_DAY, SNOWMAN), None);
    assert!(siege(EARLY, SNOWMAN).is_some_and(|days| days > 1));
    assert_eq!(siege(EARLY, SNOWPILE), None);
    assert_eq!(siege(MID, SNOWMAN), Some(1));
    assert_eq!(siege(MID, SNOWPILE), Some(1));
    assert_eq!(siege(MID, HILL), None);
    assert_eq!(siege(LATE, HILL), Some(1));
    assert_eq!(siege(LATE, ICEBERG), Some(1));
    assert_eq!(siege(LATE, WALL), None);
    assert!(siege(BEST, WALL).is_some_and(|days| (2..=4).contains(&days)));
    assert_eq!(siege(OMEGA, WALL), Some(1));
}

/// Presses random keys, changing its mind now and then.
fn fidget(seed: u64) -> impl FnMut(&Flight) -> Input {
    let mut rng = Rng::new(seed);
    let mut input = Input::IDLE;
    move |_| {
        if rng.random() < 0.1 {
            let mut coin = || rng.random() < 0.5;
            let boost = coin();
            input = Input {
                left: coin(),
                right: coin(),
                boost,
                boost_pressed: boost,
                key_pressed: coin(),
                mouse: Some(Point::new(640.0 * rng.random(), 480.0 * rng.random())),
            };
        }
        input
    }
}

#[test]
fn every_item_can_be_flown_to_the_end() {
    let mut loadouts = Vec::new();
    for level in [0, 4, 10] {
        for glider in 0..GLIDERS.len() {
            for sleigh in 0..SLEIGHS.len() {
                for boost in 0..BOOSTS.len() {
                    loadouts.push(Loadout {
                        sleigh,
                        glider,
                        boost,
                        payload: (sleigh + glider + boost) % PAYLOADS.len(),
                        length: level,
                        height: level,
                        fuel: level,
                    });
                }
            }
        }
    }
    for (seed, loadout) in (0..).zip(loadouts) {
        let mut config = config(loadout);
        config.control = if seed % 2 == 0 {
            ControlMode::Keyboard
        } else {
            ControlMode::Mouse
        };
        let result = fly(config, seed, fidget(seed), |flight| {
            let (player, glide) = (flight.player(), flight.glide());
            assert!(
                (player.x + player.y + player.rotation + glide.vx + glide.vy).is_finite(),
                "{loadout:?}"
            );
        });
        assert!(result.stats.max_distance.is_finite());
        assert!(
            (0.0..10_000.0).contains(&result.stats.max_speed),
            "{loadout:?}"
        );
    }
}

#[test]
fn the_camera_and_the_ground_keep_up_with_the_player() {
    for loadout in [FIRST_DAY, EARLY, MID, LATE, BEST, OMEGA] {
        let pilot = Pilot {
            climb: -40.0,
            cruise: -5.0,
            boost: true,
        };
        let mut lost = 0;
        fly(
            config(loadout),
            3,
            |flight| pilot.input(flight),
            |flight| {
                let player = flight.player();
                if !(0.0..=640.0).contains(&player.x) || !(0.0..=480.0).contains(&player.y) {
                    lost += 1;
                }
                let scenery = flight.scenery();
                let shore = scenery.ground_end.x + GROUND_END_WIDTH;
                let ground = scenery
                    .ground
                    .map(|tile| (tile.x, tile.x + GROUND_TILE_WIDTH));
                if scenery.ground_y() < 480.0 && shore > 640.0 {
                    assert!(covers_the_stage(&ground), "gap in the ground: {ground:?}");
                }
                let sea = scenery.sea.map(|tile| (tile.x, tile.x + SEA_TILE_WIDTH));
                if scenery.sea_y() < 480.0 && shore < 0.0 {
                    assert!(covers_the_stage(&sea), "gap in the sea: {sea:?}");
                }
            },
        );
        // The Omega Drive outruns the camera for a moment.
        assert!(lost < 15, "off screen for {lost} frames");
    }
}

fn covers_the_stage(tiles: &[(f64, f64)]) -> bool {
    let mut covered = 0.0;
    while let Some(tile) = tiles
        .iter()
        .find(|tile| tile.0 <= covered + 1.0 && tile.1 > covered)
    {
        covered = tile.1;
        if covered >= 640.0 {
            return true;
        }
    }
    false
}

#[test]
fn a_flight_only_depends_on_its_seed_and_input() {
    let run = |seed| {
        let mut flight = Flight::new(config(LATE), seed);
        let mut input = fidget(5);
        for _ in 0..600 {
            let input = input(&flight);
            flight.tick(&input);
        }
        flight
    };
    assert_eq!(run(1), run(1));
    assert_ne!(run(1).scenery(), run(2).scenery());
}
