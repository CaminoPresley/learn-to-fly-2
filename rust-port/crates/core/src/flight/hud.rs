//! Values behind the flight's displays: instrument panel, bonus HUD, music mix, obstacle
//! indicator, slide meter and destruction meter.

use super::config::{FlightConfig, GameMode};
use super::math::{Point, wrap_degrees};
use super::obstacles::Obstacle;
use super::scenery::FOOT;
use super::stats::FlightStats;
use serde::{Deserialize, Serialize};

/// `runHUD` (L7646): timeline frames of the panel's needles and gauges.
///
/// Frames are at least 1 and have no upper limit except where noted; a dial with fewer frames
/// stays on its last one, as `gotoAndStop` does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hud {
    /// False until takeoff.
    pub visible: bool,
    /// `test_hud_level`, 1 to 12: which panel to draw.
    pub layout: u8,
    pub altitude: u32,
    /// Speed dial, 400 = the panel's top speed.
    pub speed: u32,
    /// Where the speed dial's red zone starts, in raw speed.
    pub red_zone: f64,
    /// Boost fuel, 1 = full to 401 = empty. Panel 1 has none.
    pub fuel: Option<u32>,
    /// Propeller fuel, likewise.
    pub propeller: Option<u32>,
    /// Map position, 800 = the panel's full range.
    pub map: Option<u32>,
    /// Compass angle in degrees.
    pub compass: Option<f64>,
    /// Digital speed.
    pub speed_text: Option<i32>,
}

pub(super) struct Gauges {
    pub fuel: f64,
    pub fuel_max: f64,
    pub propeller: f64,
    pub propeller_max: f64,
    pub rotation: f64,
}

fn frame(value: f64) -> u32 {
    value.ceil().max(1.0) as u32
}

fn gauge(left: f64, max: f64) -> u32 {
    (401.0 - (left / max * 400.0).ceil()).clamp(1.0, 401.0) as u32
}

impl Hud {
    /// `setHUD`
    pub(super) fn show(config: &FlightConfig) -> Self {
        let mut layout = config.glider.hud;
        if config.boost.index >= 1 && layout == 1 {
            layout = 8;
        }
        Self {
            visible: true,
            layout,
            red_zone: config.glider.red_zone,
            ..Self::default()
        }
    }

    pub(super) fn update(&mut self, stats: &FlightStats, gauges: &Gauges) {
        let FlightStats {
            altitude,
            speed,
            distance,
            ..
        } = *stats;
        let (altitude, top_speed) = match self.layout {
            1 | 8 => (altitude * 2.0 + 60.0, 50.0),
            2 => (altitude * 2.0 + 120.0, 100.0),
            3 => (altitude * 2.0 + 200.0, 150.0),
            4 => (altitude * 2.0 + 200.0, 200.0),
            5 => (altitude * 2.0, 100.0),
            6 | 12 => (altitude + 500.0, 200.0),
            7 => (altitude + 500.0, 345.0),
            10 => (altitude, 320.0),
            11 => (altitude + 500.0, 595.0),
            _ => (altitude + 500.0, 300.0),
        };
        self.altitude = frame(altitude);
        self.speed = frame(speed / top_speed * 400.0);
        self.fuel = (self.layout != 1).then(|| gauge(gauges.fuel, gauges.fuel_max));
        self.propeller = matches!(self.layout, 4 | 5 | 6 | 10)
            .then(|| gauge(gauges.propeller, gauges.propeller_max));
        self.map = match self.layout {
            4 => Some(frame(distance / 2000.0 * 800.0)),
            10 => Some(frame(distance / 6900.0 * 800.0)),
            _ => None,
        };
        self.compass = matches!(self.layout, 3 | 4 | 10).then_some(gauges.rotation);
        self.speed_text = matches!(self.layout, 7 | 9 | 11).then(|| speed.ceil() as i32);
    }
}

/// `runBonusHUD` (L7600). Fields the owned level does not show are `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BonusHud {
    /// `bonusItemOwn[11]`, or 0 before takeoff.
    pub level: u32,
    pub distance: i32,
    pub resistance: Option<i32>,
    pub red_zone: Option<i32>,
}

/// `changeVolume` and the slide's fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Music {
    /// Volume of the slow, medium and fast flight track, 0 to 1. Silent on the ramp.
    pub layers: [f64; 3],
    /// `slideFactor`, 0 to 1: volume of the slide loop.
    pub slide_factor: f64,
}

/// `changeVolume(speed)` (L1105): crossfades around speed 75 and 150.
pub fn music_layers(speed: f64) -> [f64; 3] {
    const FIRST: f64 = 75.0;
    const SECOND: f64 = 150.0;
    const BUFFER: f64 = 25.0;
    let fade_out = |middle: f64| (1.0 - (speed - middle) / BUFFER).min(1.0);
    let fade_in = |middle: f64| ((speed - (middle - BUFFER * 0.5)) / BUFFER).clamp(0.0, 1.0);
    if speed <= FIRST - BUFFER {
        [1.0, 0.0, 0.0]
    } else if speed <= FIRST + BUFFER {
        [fade_out(FIRST), fade_in(FIRST), 0.0]
    } else if speed <= SECOND - BUFFER {
        [0.0, 1.0, 0.0]
    } else if speed <= SECOND + BUFFER {
        [0.0, fade_out(SECOND), fade_in(SECOND)]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// `obstacle_ind` (L7373): the arrow at the right edge pointing at the nearest obstacle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Indicator {
    /// Slides in when this turns true and out when it turns false.
    pub active: bool,
    /// Ticks since `active` last changed.
    pub age: u32,
    /// Obstacle 0 to 4 it shows.
    pub target: usize,
    /// Direction of the arrow in degrees.
    pub rotation: f64,
    /// Stage height, 75 to 300. X is always 535.
    pub y: f64,
    /// Rounded feet to the obstacle, `None` once it is destroyed.
    pub feet: Option<i32>,
}

/// Height each arrow aims at, relative to the ground.
const INDICATOR_HEIGHT: [f64; 5] = [-55.0, -100.0, -250.0, -400.0, -1500.0];
/// `oIActiveDistance`, in feet.
const INDICATOR_RANGE: [f64; 5] = [50.0, 112.0, 225.0, 400.0, 700.0];

impl Indicator {
    pub(super) fn update(
        &mut self,
        mode: GameMode,
        player: Point,
        obstacles: &[Obstacle],
        destroyed: &[bool; 5],
    ) {
        if mode != GameMode::Story {
            return;
        }
        let target = nearest(player.x, obstacles);
        let obstacle = &obstacles[target];
        let feet = (player.x - obstacle.x).abs() / FOOT;
        self.age += 1;
        let show = !destroyed[target] && feet <= INDICATOR_RANGE[target];
        if show != self.active {
            self.active = show;
            self.age = 0;
        }
        self.target = target;
        let aim = obstacle.y + INDICATOR_HEIGHT[target];
        let angle = (player.y - aim).atan2(player.x - obstacle.x) / 0.01745 - 180.0;
        self.rotation = wrap_degrees(angle);
        self.y = aim.clamp(75.0, 300.0);
        self.feet = (!destroyed[target]).then(|| (feet + 0.5).floor() as i32);
    }
}

/// Index of the obstacle closest to `x`; the later one wins a tie.
pub(super) fn nearest(x: f64, obstacles: &[Obstacle]) -> usize {
    let mut target = 0;
    let mut distance = f64::MAX;
    for (i, obstacle) in obstacles.iter().enumerate() {
        let d = (x - obstacle.x).abs();
        if d <= distance {
            distance = d;
            target = i;
        }
    }
    target
}

/// `destructionMeter` (L7545): the obstacle's health bar after a hit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DestructionMeter {
    /// Obstacle 0 to 4.
    pub obstacle: usize,
    /// Health is gone: play the "destroyed" animation once `delay` is over.
    pub destroyed: bool,
    /// Ticks since the hit.
    pub age: u32,
    /// Bar, 1 = full health to 400 = none left.
    pub frame: u32,
    delay: u32,
    from: f64,
    to: f64,
    timer: f64,
    timer_max: f64,
}

impl DestructionMeter {
    pub(super) fn new(obstacle: usize, health_left: f64, health_max: f64) -> Self {
        let bar = 400.0 - (0.01 + health_left / health_max * 399.98).floor();
        let destroyed = bar >= 400.0;
        let timer = if destroyed { 20.0 } else { 30.0 };
        Self {
            obstacle,
            destroyed,
            age: 0,
            frame: bar.clamp(1.0, 400.0) as u32,
            delay: if destroyed { 4 } else { 5 },
            // `obstacle_startofday_health` is the same array as `obstacle_health_left` (L6161), so
            // the bar never sweeps from the old value; it shows the new one right away.
            from: bar,
            to: bar,
            timer,
            timer_max: timer,
        }
    }

    pub(super) fn step(&mut self) {
        self.age += 1;
        if self.delay >= 1 {
            self.delay -= 1;
            return;
        }
        self.timer = (self.timer - 1.0).max(-1.0);
        let left = self.timer * self.timer / self.timer_max / self.timer_max;
        self.frame = (self.from + (self.to - self.from) * (1.0 - left))
            .ceil()
            .clamp(1.0, 400.0) as u32;
    }

    /// Ticks until the "destroyed" animation starts, 0 once it runs.
    pub fn delay(&self) -> u32 {
        self.delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_crossfades_with_speed() {
        assert_eq!(music_layers(50.0), [1.0, 0.0, 0.0]);
        // At 80 the first track is at 1 - 5/25, the second at 17.5/25.
        let layers = music_layers(80.0);
        assert!((layers[0] - 0.8).abs() < 1e-12 && (layers[1] - 0.7).abs() < 1e-12);
        assert_eq!(music_layers(110.0), [0.0, 1.0, 0.0]);
        assert_eq!(music_layers(200.0), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn destruction_meter_shows_the_share_that_is_gone() {
        // Half of 250 left: 400 - floor(0.01 + 199.99) = 200.
        assert_eq!(DestructionMeter::new(1, 125.0, 250.0).frame, 200);
        let dead = DestructionMeter::new(1, -40.0, 250.0);
        assert!(dead.destroyed);
        assert_eq!(dead.frame, 400);
    }
}
