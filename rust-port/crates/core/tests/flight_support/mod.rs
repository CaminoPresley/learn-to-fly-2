//! Loadouts and an autopilot for the flight tests.

use game_core::flight::config::*;
use game_core::flight::scenery::FOOT;
use game_core::flight::*;
use game_core::meta::equipment::{BOOSTS, GLIDERS, PAYLOADS, SLEIGHS, Upgrade};

/// Equipment indices and upgrade levels of one launch.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loadout {
    pub sleigh: usize,
    pub glider: usize,
    pub boost: usize,
    pub payload: usize,
    pub length: u8,
    pub height: u8,
    pub fuel: u8,
}

pub fn config(loadout: Loadout) -> FlightConfig {
    FlightConfig {
        mode: GameMode::Story,
        control: ControlMode::Keyboard,
        transitions: true,
        day: 1,
        sleigh: SLEIGHS[loadout.sleigh].stats,
        glider: GLIDERS[loadout.glider].stats,
        boost: BOOSTS[loadout.boost].stats,
        payload: PAYLOADS[loadout.payload].stats,
        ramp: RampConfig {
            length_level: loadout.length.into(),
            length: Upgrade::RampLength.value(loadout.length),
            height_level: loadout.height.into(),
            height: Upgrade::RampHeight.value(loadout.height),
            jump_angle: -40.0,
            lip_frame: 1,
        },
        fuel: Upgrade::Fuel.value(loadout.fuel),
        bonus: BonusLevels::default(),
        obstacles: [ObstacleState::default(); 5],
        story_completed: false,
        mode_goal_reached: false,
        pacifist_medal: true,
        planet_crusher_medal: true,
        secret_rise_odds: 0.0,
        secret_rob_odds: 0.0,
    }
}

/// Plays like a decent player: triggers the slide meter near the top, holds the boost while
/// climbing out, and steers towards a pitch.
#[derive(Clone, Copy, Debug)]
pub struct Pilot {
    /// Pitch while boosting and while gliding, in degrees.
    pub climb: f64,
    pub cruise: f64,
    pub boost: bool,
}

fn steer(flight: &Flight, pitch: f64) -> Input {
    let error = pitch - flight.player().rotation;
    Input {
        left: error < -2.0,
        right: error > 2.0,
        ..Input::IDLE
    }
}

impl Pilot {
    pub fn input(&self, flight: &Flight) -> Input {
        if flight.stage() != Stage::Air {
            let jump = flight.slide_meter().value >= 94;
            return Input {
                key_pressed: jump,
                ..Input::IDLE
            };
        }
        let boost = flight.boost();
        let burning = self.boost && boost.power > 0.0 && boost.fuel > 0.1 && boost.stage < 5;
        let mut input = steer(flight, if burning { self.climb } else { self.cruise });
        input.boost = self.boost;
        input.boost_pressed = self.boost;
        input
    }
}

/// Cruises like [`Pilot`] and dives at an obstacle once it is close.
#[derive(Clone, Copy, Debug)]
pub struct Hunter {
    pub pilot: Pilot,
    pub obstacle: usize,
    /// Distance in feet from which to aim.
    pub range: f64,
}

impl Hunter {
    pub fn input(&self, flight: &Flight) -> Input {
        let cruise = self.pilot.input(flight);
        let (player, target) = (flight.player(), &flight.obstacles()[self.obstacle]);
        let (dx, dy) = (target.x - player.x, target.y - 20.0 - player.y);
        if flight.stage() != Stage::Air || !(0.0..self.range * FOOT).contains(&dx) {
            return cruise;
        }
        let steering = steer(flight, dy.atan2(dx).to_degrees());
        Input {
            left: steering.left,
            right: steering.right,
            ..cruise
        }
    }
}

/// Runs a flight to its end and calls `watch` after every tick.
pub fn fly(
    config: FlightConfig,
    seed: u64,
    mut pilot: impl FnMut(&Flight) -> Input,
    mut watch: impl FnMut(&Flight),
) -> FlightResult {
    let mut flight = Flight::new(config, seed);
    for _ in 0..60_000 {
        let input = pilot(&flight);
        flight.tick(&input);
        watch(&flight);
        if let Some(result) = flight.result() {
            return result;
        }
    }
    panic!(
        "the flight never ended: {:?} {:?}",
        flight.player(),
        flight.stats()
    );
}
