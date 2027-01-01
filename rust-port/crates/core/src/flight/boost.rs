//! The boosts (layer "Boost", L5390-L5800).

use super::effects::Thrown;
use super::events::Event;
use super::math::{RADS, clip_frame};
use super::{EffectKind, Flight, Task};
use serde::{Deserialize, Serialize};

/// `debug_fuel` once the boost is spent for good.
const SPENT: f64 = -1000.0;
/// `stat_boost_economy[4]`: the Omega Drive burns the THOR Ramjet's rate below speed 50 (L5721).
const RAMJET_ECONOMY: f64 = 1.0;
/// `stat_boost_economy[10]`: the Solid Booster's first frame per stage uses the Auxiliary Boosters'
/// rate (L5769).
const AUXILIARY_ECONOMY: f64 = 4.0;

/// A flame clip. Scales and alpha are 1 for 100 %.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Jet {
    /// Width across the nozzle.
    pub scale_x: f64,
    /// Length of the flame.
    pub scale_y: f64,
    /// Only some boosts change it.
    pub alpha: f64,
    /// `jet._x`, only moved by the two balloons.
    pub x: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boost {
    /// `debug_fuel`
    pub fuel: f64,
    /// `debug_fuel_max`
    pub fuel_max: f64,
    old_fuel: f64,
    /// `debug_fuel_stage`: 0 to 5 for boosts with a use count, -1 for held ones.
    pub stage: i32,
    /// `debug_boost_power`
    pub power: f64,
    /// `boostEnabled`
    pub enabled: bool,
    /// `boost.boost._currentframe`. Per boost:
    /// - Propulsor: 1 idle, 2 to 5 spinning, 6 to 22 winding down.
    /// - Held jets, Canned Air, Cruise Missile: 1 off, 2 on.
    /// - Balloons: 1 full to 400 empty.
    /// - Rocket Firework: 1 off, 2 to 85 fuse, 86 burning.
    /// - Four-stage boosts: 1 to 5 = that many minus one stages gone, 6 to 9 = stage 1 to 4 burning.
    pub frame: u32,
    /// The clip runs by itself (only the Propulsor winding down).
    playing: bool,
    /// The Canned Air's pin is pulled and the can is empty.
    pub pin_gone: bool,
    /// Producing thrust during this tick.
    pub firing: bool,
    /// Flames to draw while `firing`. The second is only used by ramjets and the Cruise Missile.
    pub jets: [Jet; 2],
}

impl Boost {
    /// `initBoost`
    pub(super) fn new(base_fuel: f64, thrust: f64, kind: u8, bonus_fuel: u32, bonus: u32) -> Self {
        let fuel = base_fuel * (1.0 + 0.05 * f64::from(bonus_fuel));
        Self {
            fuel,
            fuel_max: fuel,
            old_fuel: fuel,
            stage: if kind >= 2 { 0 } else { -1 },
            power: thrust * (1.0 + 0.05 * f64::from(bonus)),
            enabled: false,
            frame: 1,
            playing: false,
            pin_gone: false,
            firing: false,
            jets: [Jet {
                alpha: 1.0,
                ..Jet::default()
            }; 2],
        }
    }

    pub(super) fn step_clip(&mut self) {
        if self.playing {
            self.frame += 1;
            if self.frame >= 23 {
                self.frame = 1;
                self.playing = false;
            }
        }
    }

    fn wind_down(&mut self) {
        self.frame = 6;
        self.playing = true;
    }

    /// Fuel burnt so far.
    fn used(&self) -> f64 {
        self.fuel_max - self.fuel
    }
}

/// `applyBoost` factor: boosting straight up only gives 85 %.
pub fn climb_factor(rotation: f64) -> f64 {
    ((-90.0 - rotation).abs() / 90.0 * 0.15 + 0.85).min(1.0)
}

/// Flame sizes of a four-stage boost, in percent: base length, base width and its variation while
/// lighting, then the same while burning with the amount the flame is short of when full.
struct StageFlame {
    light: (f64, f64, f64),
    burn: (f64, f64, f64, f64, f64),
}

impl Flight {
    fn thrust(&mut self, power: f64) {
        let power = power * climb_factor(self.player.rotation);
        self.glide.vx += (self.player.rotation * RADS).cos() * power;
        self.glide.vy += (self.player.rotation * RADS).sin() * power;
        self.boost.firing = true;
    }

    /// `base + Math.random() * spread`, from percent.
    fn flicker(&mut self, base: f64, spread: f64) -> f64 {
        (base + self.rng.random() * spread) / 100.0
    }

    fn set_jet(&mut self, index: usize, length: (f64, f64), width: (f64, f64)) {
        self.boost.jets[index].scale_y = self.flicker(length.0, length.1);
        self.boost.jets[index].scale_x = self.flicker(width.0, width.1);
    }

    /// `runBoost`: runs from the key press until the boost clips itself.
    pub(super) fn run_boost(&mut self) {
        if !self.boost.enabled {
            self.clip(Task::Boost);
            return;
        }
        let staged_out = self.boost.stage <= -1 || self.boost.stage >= 4;
        if self.boost.old_fuel > 0.1 && self.boost.fuel <= 0.1 && staged_out {
            self.try_secret_rob();
        }
        self.boost.old_fuel = self.boost.fuel;
        if self.boost.fuel == SPENT {
            return;
        }
        let economy = self.config.boost.economy;
        let power = self.boost.power;
        match self.config.boost.index {
            1 => self.run_propulsor(economy, power),
            2 => self.run_held(economy, power, 150.0),
            3 => self.run_held(economy, power, 300.0),
            4 => self.run_ramjet(
                economy,
                power,
                [(300.0, 150.0), (140.0, 15.0), (650.0, 150.0), (340.0, 15.0)],
            ),
            5 => self.run_balloon(economy, power, [(250.0, 40.0), (90.0, 10.0)], 0.3),
            6 => self.run_canned_air(economy, power),
            7 => self.run_firework(economy, power),
            8 => self.run_missile(economy, power),
            9 => self.run_staged(
                economy,
                economy,
                power,
                StageFlame {
                    light: (180.0, 80.0, 8.0),
                    burn: (180.0, 100.0, 0.0, 80.0, 8.0),
                },
            ),
            10 => self.run_staged(
                economy,
                economy,
                power,
                StageFlame {
                    light: (100.0, 30.0, 8.0),
                    burn: (400.0, 100.0, 300.0, 30.0, 8.0),
                },
            ),
            11 => self.run_staged(
                economy,
                economy,
                power,
                StageFlame {
                    light: (150.0, 50.0, 8.0),
                    burn: (450.0, 100.0, 300.0, 50.0, 8.0),
                },
            ),
            12 => self.run_ramjet(
                economy,
                power,
                [(400.0, 250.0), (170.0, 25.0), (850.0, 300.0), (440.0, 25.0)],
            ),
            13 => self.run_balloon(economy, power, [(450.0, 60.0), (110.0, 15.0)], 0.6),
            14 => self.run_staged(
                AUXILIARY_ECONOMY,
                economy,
                power,
                StageFlame {
                    light: (150.0, 30.0, 8.0),
                    burn: (600.0, 200.0, 600.0, 65.0, 25.0),
                },
            ),
            _ => {}
        }
    }

    fn run_propulsor(&mut self, economy: f64, power: f64) {
        if self.boost.fuel >= 0.1 && self.keys.boost {
            // Pressed again while winding down it runs on from there; the last frame's own script
            // jumps to 1 (`player_boost1.as`).
            self.boost.frame = match self.boost.frame {
                5 => 2,
                22 => 1,
                frame => frame + 1,
            };
            self.boost.playing = false;
            self.boost.fuel -= economy;
            self.thrust(power);
            return;
        }
        if self.boost.fuel < 0.1 {
            self.boost.fuel = SPENT;
        }
        self.boost.wind_down();
        self.clip(Task::Boost);
    }

    /// A held boost let go of, or run dry.
    fn shut_off(&mut self) {
        self.boost.frame = 1;
        if self.boost.fuel <= 0.0 {
            self.boost.fuel = SPENT;
        }
        self.clip(Task::Boost);
    }

    fn run_held(&mut self, economy: f64, power: f64, flame: f64) {
        if self.boost.fuel >= 0.1 && self.keys.boost {
            self.boost.frame = 2;
            self.set_jet(0, (flame, 60.0), (100.0, 0.0));
            self.boost.fuel -= economy;
            self.thrust(power);
        } else {
            self.shut_off();
        }
    }

    /// THOR Ramjet and Omega Drive: weak below speed 50. `fast` holds the flame sizes above it.
    fn run_ramjet(&mut self, economy: f64, power: f64, fast: [(f64, f64); 4]) {
        if !(self.boost.fuel >= 0.1 && self.keys.boost) {
            self.shut_off();
            return;
        }
        self.boost.frame = 2;
        let speed = self.stats.speed;
        if speed <= 49.0 {
            self.set_jet(0, (150.0 + 2.0 * speed, 100.0), (100.0, 15.0));
            self.set_jet(1, (300.0 + 2.0 * speed, 100.0), (240.0, 15.0));
            self.boost.jets[0].alpha = (25.0 + speed) / 100.0;
            self.boost.fuel -= RAMJET_ECONOMY * 0.6 + 0.4 * speed / 50.0;
            self.thrust(power * 0.5 + 0.35 * speed / 50.0);
        } else {
            self.set_jet(0, fast[0], fast[1]);
            self.set_jet(1, fast[2], fast[3]);
            self.boost.jets[0].alpha = 1.0;
            self.boost.fuel -= economy;
            self.thrust(power);
        }
    }

    /// Air Balloon and Balloon Mk.II: once opened they empty themselves.
    fn run_balloon(&mut self, economy: f64, power: f64, flame: [(f64, f64); 2], alpha: f64) {
        if self.boost.fuel >= 0.1 && self.boost.frame == 1 && self.keys.boost {
            self.boost.frame = 2;
            self.boost.fuel -= 0.1;
        } else if self.boost.fuel <= 0.1 {
            self.boost.frame = 400;
            self.boost.fuel = SPENT;
            self.clip(Task::Boost);
        } else {
            let left = self.boost.fuel / self.boost.fuel_max;
            self.boost.frame = clip_frame(
                (self.boost.used() / self.boost.fuel_max * 399.0).ceil() + 1.0,
                400,
            );
            self.set_jet(0, flame[0], flame[1]);
            self.boost.jets[0].x = -50.0 - left * 30.0;
            self.boost.jets[0].alpha = left * alpha;
            self.boost.fuel -= economy;
            self.thrust(power);
        }
    }

    fn run_canned_air(&mut self, economy: f64, power: f64) {
        let first = self.boost.frame == 1 && self.keys.boost;
        if self.boost.fuel < 0.1 {
            self.boost.frame = 1;
            self.boost.pin_gone = true;
            self.boost.fuel = SPENT;
            self.clip(Task::Boost);
            return;
        }
        if first {
            let pin = Thrown {
                kind: EffectKind::CanPin,
                at: self.player.point(),
                scale: 90.0,
                alpha: 255.0,
                direction: self.stats.direction - 90.0 + self.rng.random() * 180.0,
                speed: self.stats.speed * 1.1,
                spin: 35.0 - self.rng.random() * 70.0,
                resistance: 0.94,
                gravity: 1.0,
                life: 300.0,
                fade: 30.0,
            };
            self.effects.throw(pin);
            self.boost.frame = 2;
            self.set_jet(0, (360.0, 100.0), (170.0, 8.0));
            self.boost.jets[0].alpha = 0.35;
        } else {
            self.set_jet(0, (360.0, 100.0), (170.0, 8.0));
            let fading =
                (self.boost.used() - self.boost.fuel_max * 0.65) / (self.boost.fuel * 0.65);
            self.boost.jets[0].alpha = (0.35 - fading.max(0.0) * 0.35).max(0.0);
        }
        self.boost.fuel -= economy;
        self.thrust(power);
    }

    fn run_firework(&mut self, economy: f64, power: f64) {
        if self.boost.fuel >= 0.1 && self.boost.frame == 1 && self.keys.boost {
            self.boost.frame = 2;
        } else if self.boost.frame <= 85 {
            self.boost.frame += 1;
        } else if self.boost.fuel >= 0.1 {
            self.set_jet(0, (500.0, 100.0), (85.0, 8.0));
            self.boost.fuel -= economy;
            self.thrust(power);
        } else {
            self.boost.frame = 1;
            self.boost.fuel = SPENT;
            self.clip(Task::Boost);
        }
    }

    /// Cruise Missile: 30 % thrust while the first 25 units of fuel burn, whatever the tank holds.
    /// With the smallest tank that phase even runs into negative fuel (L5597).
    fn run_missile(&mut self, economy: f64, power: f64) {
        let used = self.boost.used();
        if self.boost.fuel >= 0.1 && self.boost.frame == 1 && self.keys.boost {
            self.boost.frame = 2;
            self.boost.jets[0].alpha = 0.6;
            self.boost.jets[1].alpha = 0.0;
        } else if used <= 25.0 {
            self.set_jet(0, (150.0 + used * 10.0, 100.0), (60.0, 8.0));
            self.set_jet(1, (used * 22.0, 100.0), (used * 6.0, 50.0));
            self.boost.jets[0].alpha = 0.6 + used * 0.015;
            self.boost.jets[1].alpha = used * 0.03;
            self.boost.fuel -= 0.5;
            self.thrust(power * 0.3);
        } else if self.boost.fuel >= 0.1 {
            // The flames keep the transparency they ended the warm-up with: 97.5 % and 75 %.
            self.set_jet(0, (500.0, 100.0), (60.0, 8.0));
            self.set_jet(1, (550.0, 100.0), (160.0, 50.0));
            self.boost.fuel -= economy;
            self.thrust(power);
        } else {
            self.boost.frame = 1;
            self.boost.fuel = SPENT;
            self.clip(Task::Boost);
        }
    }

    /// Whistle Rockets, Auxiliary Boosters, "Lift-Off" and Solid Booster: four stages, each with a
    /// full tank.
    fn run_staged(&mut self, first_economy: f64, economy: f64, power: f64, flame: StageFlame) {
        if self.boost.stage > 4 {
            return;
        }
        // "Lift-Off" compares with 5 instead of 4 (L5678), which makes no difference: frame 5 is
        // only reached when all stages are gone.
        if self.boost.frame <= 4 && self.keys.boost && self.boost.stage <= 3 {
            self.boost.stage += 1;
            self.boost.fuel = self.boost.fuel_max;
            self.boost.frame = self.boost.stage as u32 + 5;
            let (length, width, spread) = flame.light;
            self.set_jet(0, (length, 100.0), (width, spread));
            self.boost.fuel -= first_economy;
            self.thrust(power);
        } else if self.boost.fuel >= 0.1 {
            let (length, flicker, short, width, spread) = flame.burn;
            let left = self.boost.fuel / self.boost.fuel_max;
            self.set_jet(0, (length - left * short, flicker), (width, spread));
            self.boost.fuel -= economy;
            self.thrust(power);
        } else {
            if self.config.boost.index == 11 {
                let part = Thrown {
                    kind: EffectKind::LiftOffPart(self.boost.stage as u8),
                    at: self.player.point(),
                    scale: 155.0,
                    alpha: 255.0,
                    direction: self.stats.direction,
                    speed: self.stats.speed,
                    spin: 15.0 - self.rng.random() * 30.0,
                    resistance: 0.94,
                    gravity: 1.0,
                    life: 300.0,
                    fade: 30.0,
                };
                self.effects.throw(part);
            }
            self.boost.frame = self.boost.stage as u32 + 1;
            if self.boost.stage <= 3 {
                self.boost.fuel = self.boost.fuel_max;
            } else {
                self.boost.stage = 5;
            }
            self.clip(Task::Boost);
        }
    }

    /// The supply box of `!rob64_com` frame 122: a full tank for the equipped boost.
    pub(super) fn refill_boost(&mut self) {
        let fresh = Self::fresh_boost(&self.config);
        self.boost = Boost {
            // Stage 0 even for held boosts, as in the script.
            stage: 0,
            enabled: self.boost.enabled,
            old_fuel: self.boost.old_fuel,
            ..fresh
        };
        self.events.push(Event::Flash(1));
        self.events.push(Event::SupplyBoxOpened);
    }
}
