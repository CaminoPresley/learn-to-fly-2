//! Developer scenes that start in the middle of a flight, for `LTF_SCENE`.
//!
//! `flight` takes the keys of [`demo`](crate::dev::demo), `seed` and an autopilot that flies ahead before the first frame:
//! - `skip`: ticks to fly at most;
//! - `distance`, `altitude`, `depth`, `low`: stop so many feet far, at least so high, at least so
//!   deep, at most so high; all that are given have to be true;
//! - `after`: stop so many ticks after the first explosion or broken obstacle;
//! - `pitch`: angle to hold (without it several are tried until the goal is reached), `climb`: the same while the boost burns, `boosting=off`, `jump=off` (no slide-meter jump);
//! - `rob=on`: ROB comes as soon as the fuel runs out high enough.
use game_core::{
    flight::{Event, Flight, Input, Stage},
    meta::{Game, Screen},
};

use super::Playback;
use crate::{
    dev::{DevScenes, SceneArgs, demo},
    kit::prelude::*,
};

/// A flight to start with instead of a new one.
#[derive(Resource)]
pub struct Prepared {
    config: game_core::flight::FlightConfig,
    seed: u64,
    inputs: Vec<Input>,
}

impl Prepared {
    pub(super) fn start(&self) -> Playback {
        let mut playback = Playback::new(Flight::new(self.config, self.seed), self.seed);
        for input in &self.inputs {
            playback.advance(input);
            if let Some((_, age)) = &mut playback.flash {
                *age += 1.0;
            }
        }
        playback
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_dev_scene("flight", |world, args| {
        let mut game = launch(args);
        let prepared = fly_ahead(&mut game, args);
        world.insert_resource(prepared);
        world.insert_resource(Session(game));
    })
    .add_dev_scene("results", |world, args| {
        let mut game = demo(args);
        fly_day(world, &mut game);
        world.insert_resource(Session(game));
    });
}

fn launch(args: &SceneArgs) -> Game {
    let mut game = demo(args);
    let _ = game.ready();
    if game.screen() == Screen::Map {
        let _ = game.launch();
    }
    if args.get("tutorials") != Some("on") {
        game.close_tutorial();
    }
    game
}

#[derive(Clone, Copy)]
struct Autopilot {
    pitch: Option<f64>,
    climb: Option<f64>,
    boost: bool,
    jump: bool,
}

impl Autopilot {
    fn steer(&self, flight: &Flight) -> Input {
        let climb = self.climb.filter(|_| flight.boost().firing);
        let off = climb
            .or(self.pitch)
            .filter(|_| flight.stage() == Stage::Air)
            .map_or(0.0, |pitch| pitch - flight.player().rotation);
        Input {
            left: off < -2.0,
            right: off > 2.0,
            boost: self.boost,
            boost_pressed: self.boost,
            key_pressed: self.jump && flight.slide_meter().value >= 94,
            mouse: None,
        }
    }
}

/// Where the autopilot stops.
struct Goal {
    distance: Option<f64>,
    low: f64,
    altitude: Option<f64>,
    depth: Option<f64>,
    after: Option<u32>,
    most: u32,
}

impl Goal {
    fn new(args: &SceneArgs) -> Self {
        let mut goal = Self {
            distance: args.number("distance"),
            low: args.number("low").unwrap_or(f64::INFINITY),
            altitude: args.number("altitude"),
            depth: args.number("depth"),
            after: args.number("after"),
            most: 0,
        };
        let usual = if goal.is_set() { 30 * 300 } else { 0 };
        goal.most = args.number("skip").unwrap_or(usual);
        goal
    }

    fn is_set(&self) -> bool {
        self.distance.or(self.altitude).or(self.depth).is_some() || self.after.is_some()
    }

    fn is_reached(&self, flight: &Flight) -> bool {
        let stats = flight.stats();
        self.distance.or(self.altitude).or(self.depth).is_some()
            && self
                .distance
                .is_none_or(|goal| (goal..goal + 60.0).contains(&stats.distance))
            && self.altitude.is_none_or(|goal| stats.altitude >= goal)
            && self.depth.is_none_or(|goal| -stats.altitude >= goal)
            && stats.altitude <= self.low
    }
}

/// Flies until the goal, and says whether it got there.
fn fly(mut flight: Flight, pilot: Autopilot, goal: &Goal) -> (Flight, Vec<Input>, bool) {
    let mut inputs = Vec::new();
    let mut countdown: Option<u32> = None;
    while (inputs.len() as u32) < goal.most {
        if goal.is_reached(&flight) || countdown == Some(0) {
            return (flight, inputs, true);
        }
        let input = pilot.steer(&flight);
        let before = flight.clone();
        flight.tick(&input);
        if flight.result().is_some() {
            return (before, inputs, false);
        }
        inputs.push(input);
        let broken =
            |event: &Event| matches!(event, Event::Explosion | Event::ObstacleDestroyed { .. });
        if let Some(ticks) = &mut countdown {
            *ticks -= 1;
        } else if flight.events().iter().any(broken) {
            countdown = goal.after;
        }
    }
    (flight, inputs, !goal.is_set())
}

fn fly_ahead(game: &mut Game, args: &SceneArgs) -> Prepared {
    let mut config = game.flight_config();
    if args.get("rob") == Some("on") {
        config.secret_rob_odds = 1.0;
    }
    let seed = args.number("seed").unwrap_or(7);
    let goal = Goal::new(args);
    let asked = Autopilot {
        pitch: args.number("pitch"),
        climb: args.number("climb"),
        boost: args.get("boosting") != Some("off"),
        jump: args.get("jump") != Some("off"),
    };
    let mut pilots = vec![asked];
    if goal.is_set() && asked.pitch.is_none() {
        for climb in [None, Some(-60.0), Some(-30.0), Some(0.0)] {
            pilots.extend(
                [-10.0, 0.0, 10.0, -20.0, -30.0, 20.0, 40.0].map(|pitch| Autopilot {
                    pitch: Some(pitch),
                    climb: asked.climb.or(climb),
                    ..asked
                }),
            );
        }
    }
    let start = || Flight::new(config, seed);
    let mut found = fly(start(), pilots[0], &goal);
    for pilot in &pilots[1..] {
        if found.2 {
            break;
        }
        found = fly(start(), *pilot, &goal);
    }
    let (flight, inputs, reached) = found;
    let stats = flight.stats();
    let how = if reached {
        "flown"
    } else {
        "goal missed, flown"
    };
    info!(
        "{how} ahead: {} ticks, {} ft far, {} ft high, speed {}",
        flight.ticks(),
        stats.distance,
        stats.altitude,
        stats.speed
    );
    let mut again = start();
    for input in &inputs {
        again.tick(input);
        game.observe_flight(again.stats(), again.events());
    }
    game.take_popups();
    Prepared {
        config,
        seed,
        inputs,
    }
}

/// Flies `game` from the shop to the end of the day, holding the boost, and leaves the last frame of
/// the flight behind the results.
pub fn fly_day(world: &mut World, game: &mut Game) {
    let _ = game.ready();
    if game.screen() == Screen::Map {
        let _ = game.launch();
    }
    game.close_tutorial();
    let mut playback = Playback::new(Flight::new(game.flight_config(), 7), 7);
    let pilot = Autopilot {
        pitch: None,
        climb: None,
        boost: true,
        jump: true,
    };
    for _ in 0..30 * 600 {
        let input = pilot.steer(&playback.now);
        playback.advance(&input);
        game.observe_flight(playback.now.stats(), playback.now.events());
        if let Some(result) = playback.now.result() {
            let _ = game.finish_flight(&result);
            break;
        }
    }
    playback.flash = None;
    world.insert_resource(playback);
}
