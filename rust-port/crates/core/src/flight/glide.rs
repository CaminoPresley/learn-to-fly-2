//! Flying, steering, propellers, landing and the sea (layers "Glider", L4860-L5350, and
//! "Propellers", L5352-L5388).

use super::config::{ControlMode, FlightConfig, GameMode};
use super::effects::{Thrown, snow_part};
use super::events::{Cutscene, Event, Sound};
use super::hud::music_layers;
use super::math::{Point, RADS, length};
use super::placement::HITSPOT_HEIGHT;
use super::{Flight, Input, Task};
use serde::{Deserialize, Serialize};

/// `CLASSIC_MODE_GOAL`, in feet.
pub const CLASSIC_GOAL: f64 = 6000.0;
const ROTATION_SPEED: f64 = 2.0;
const ROTATION_ALTER: f64 = 1.25;
const ROTATION_MAX_DECREASE: f64 = -0.3;
const MOUSE_TOLERANCE: f64 = 1.0;

/// `GROUND_COLLISION_ADJUST`
pub(super) const GROUND_ADJUST: f64 = -7.0;
const GROUND_FRICTION: f64 = 0.985;
const GROUND_FIXED_FRICTION: f64 = 0.3;
const GLIDE_END_TIMER: i32 = 30;

const SEA_RESISTANCE: f64 = 0.9;
const SEA_FLOAT: f64 = 0.88;
const SEA_END_TIMER: i32 = 40;
const SEA_MIN_BOUNCE: f64 = -15.0;
const SEA_MAX_BOUNCE: f64 = 17.0;
const SEA_BOUNCE_FRICTION: f64 = 0.85;
const SEA_BOUNCE_DELAY: i32 = 9;
const SEA_BUBBLE_SPEED_USED: f64 = 0.15;
const SEA_BUBBLE_DIVE: f64 = 0.6;
const SEA_END_SPEED: f64 = 0.001;

const SNOW_BOOM_MAX_SPEED: f64 = 300.0;
const SNOW_BOOM_MIN_SPEED: f64 = 25.0;
const MAX_SPEED: f64 = 2500.0;

/// Glider, propeller and payload values with the Bonus Shop applied (L4881-L4926, L5353-L5361).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Tuning {
    pub red_zone_resistance: f64,
    pub air_resistance: f64,
    pub gravity: f64,
    pub lift_max: f64,
    pub prop_resist_x: f64,
}

impl Tuning {
    pub(super) fn new(config: &FlightConfig) -> Self {
        let bonus = config.bonus;
        let closer_to_one =
            |value: f64| value + (1.0 - value) * 0.1 * f64::from(bonus.air_resistance);
        let gravity = config.glider.gravity * (1.0 - 0.0333 * f64::from(bonus.gravity));
        Self {
            red_zone_resistance: 0.05 * (1.0 - 0.1 * f64::from(bonus.red_zone)),
            air_resistance: closer_to_one(0.9965),
            gravity,
            lift_max: config.glider.lift_max.min(gravity * 0.999),
            prop_resist_x: closer_to_one(config.glider.prop_resist_x),
        }
    }
}

/// `glide_*`
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Glide {
    pub vx: f64,
    pub vy: f64,
    pub vmag: f64,
    /// `glide_vdir`, degrees.
    pub direction: f64,
    /// `grav_mag`: falling speed on top of `vy`.
    pub gravity: f64,
    /// `glide_ratio`, 0 to 1.
    pub lift_ratio: f64,
}

/// `test_prop_fuel` and `test_prop_decay`
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Propeller {
    /// The propeller art spins while this is above zero.
    pub fuel: f64,
    pub fuel_max: f64,
    pub decay: f64,
    decay_max: f64,
}

impl Propeller {
    pub(super) fn new(config: &FlightConfig) -> Self {
        let fuel = config.glider.prop_fuel * (1.0 + 0.1 * f64::from(config.bonus.fuel));
        Self {
            fuel,
            fuel_max: fuel,
            decay: config.glider.prop_decay,
            decay_max: config.glider.prop_decay,
        }
    }
}

/// `glide_ratio`: share of the lift range available at `speed`.
///
/// The original reads the height of a 400-frame clip, `glide_ratio_gauge`, that is not in the
/// source. Known are its ends: "speed at which lift = lift_min" (`falling`, frame 1) and "speed at
/// which lift = lift_max" (`gliding`, frame 400). In between this uses Flash's own ease-out,
/// `2t - t^2`: a straight line would not have needed a drawing, and a wing that gains most of its
/// lift early is what the "falling speed" of 2 to 5 for the first gliders asks for.
pub fn lift_ratio(speed: f64, falling: f64, gliding: f64) -> f64 {
    let frame = ((speed - falling) / (gliding - falling) * 400.0)
        .floor()
        .clamp(1.0, 400.0);
    let t = (frame - 1.0) / 399.0;
    2.0 * t - t * t
}

/// Speed multiplier for the pitch: climbing costs speed, diving gains it (L4949-L4958).
pub fn pitch_factor(rotation: f64, catch: f64, upcatch: f64) -> f64 {
    if (-90.0..=0.0).contains(&rotation) {
        1.0 - (rotation / -85.0) * 0.1 * upcatch
    } else if (0.0..=90.0).contains(&rotation) {
        1.0 - (rotation / -85.0) * 0.1 * catch
    } else if (90.0..=180.0).contains(&rotation) {
        1.0 - ((rotation - 180.0) / 85.0) * 0.1 * catch
    } else {
        1.0 - ((rotation + 180.0) / 85.0) * 0.1 * upcatch
    }
}

/// How far beyond the red zone `speed` is, 0 to 5.
pub fn red_zone_excess(speed: f64, red_zone: f64) -> f64 {
    ((speed - red_zone) / red_zone).clamp(0.0, 5.0)
}

/// Degrees per frame while steering.
pub fn turn_speed(spin: f64, speed: f64, spin_red_zone: f64) -> f64 {
    let alter = ROTATION_ALTER * ((spin_red_zone - speed) / spin_red_zone);
    spin * ROTATION_SPEED * (1.0 + alter.clamp(ROTATION_MAX_DECREASE, 1.0))
}

impl Flight {
    fn level(&self) -> bool {
        (-90.0..=90.0).contains(&self.player.rotation)
    }

    /// The ground test shared by landing, steering, snow piling and the duration counter. It does
    /// not ask whether there is ground below.
    pub(super) fn touches_ground_line(&self) -> bool {
        let y = self.player.y + GROUND_ADJUST;
        let ground = self.scenery.ground_y();
        if self.level() {
            y >= ground
        } else {
            y >= ground - HITSPOT_HEIGHT
        }
    }

    pub(super) fn above_ground(&self) -> bool {
        self.scenery.above_ground(self.player.x)
    }

    /// `runRotate`
    pub(super) fn run_rotate(&mut self, input: &Input) {
        let glider = self.config.glider;
        let step = turn_speed(glider.spin, self.stats.speed, glider.spin_red_zone);
        let (kick_left, kick_right) = match self.config.control {
            ControlMode::Mouse => {
                let target = self.mouse_target;
                if target >= MOUSE_TOLERANCE {
                    self.player
                        .turn_to(self.player.rotation + step.min(target / 3.0));
                }
                if target <= -MOUSE_TOLERANCE {
                    self.player
                        .turn_to(self.player.rotation - step.min(-target / 3.0));
                }
                // The signs differ from the keyboard's, so with the mouse the kick only fires
                // inside the dead zone (L5043).
                (
                    target > 0.0 && target <= MOUSE_TOLERANCE,
                    (-MOUSE_TOLERANCE..0.0).contains(&target),
                )
            }
            ControlMode::Keyboard => {
                if input.right {
                    self.player.turn_to(self.player.rotation + step);
                }
                if input.left {
                    self.player.turn_to(self.player.rotation - step);
                }
                (input.left, input.right)
            }
        };
        // A small hop, so that a sliding player can lift off again.
        if self.above_ground()
            && self.stats.speed >= glider.falling_speed
            && self.touches_ground_line()
        {
            let kick = if self.level() { kick_left } else { kick_right };
            if kick {
                self.player.y -= 0.8;
            }
        }
    }

    /// `runProp`
    pub(super) fn run_propeller(&mut self) {
        let lift = self.config.glider.prop_lift;
        if self.propeller.fuel >= 0.0 {
            self.propel(lift);
            self.propeller.fuel -= 1.0;
        } else if self.propeller.decay >= 0.0 {
            self.propel(lift * (self.propeller.decay / self.propeller.decay_max));
            self.propeller.decay -= 1.0;
        }
        self.glide.vx *= self.tuning.prop_resist_x;
    }

    fn propel(&mut self, power: f64) {
        let angle = (self.player.rotation - 90.0) * RADS;
        self.glide.vx += angle.cos() * power;
        self.glide.vy += angle.sin() * power;
        self.glide.vy *= self.config.glider.prop_resist_y;
        self.glide.gravity *= 0.99;
    }

    /// `runGlide`
    pub(super) fn run_glide(&mut self) {
        let glider = self.config.glider;
        let tuning = self.tuning;
        self.music.layers = music_layers(self.stats.speed);
        self.run_sea();

        let glide = &mut self.glide;
        let rotation = self.player.rotation;
        glide.direction = glide.vy.atan2(glide.vx) / RADS;
        glide.vmag = length(glide.vx, glide.vy).min(MAX_SPEED);
        glide.vmag *= pitch_factor(rotation, glider.catch, glider.upcatch);
        // `grav_vmag` in the script is a typo for `grav_mag`, so falling speed is not slowed here
        // nor reversed by a bounce.
        if self.stats.speed >= glider.red_zone + 0.1 {
            glide.vmag *= 1.0
                - tuning.red_zone_resistance * red_zone_excess(self.stats.speed, glider.red_zone);
        }
        // The comment says "CANNOT capture speed when underwater", the condition is the opposite.
        if self.old_sea_check && glide.gravity > 0.0 && (1.0..=90.0).contains(&rotation) {
            glide.vmag += glide.gravity * (rotation / 90.0 / 50.0) * glider.catch;
        }
        glide.vmag *= tuning.air_resistance;
        glide.gravity *= tuning.air_resistance;

        if (glide.direction - rotation).abs() >= 180.0 {
            let turn = if glide.direction >= 0.0 {
                -360.0
            } else {
                360.0
            };
            glide.direction -= ((glide.direction + turn) - rotation) * glider.control;
        } else {
            glide.direction -= (glide.direction - rotation) * glider.control;
        }
        glide.vx = (glide.direction * RADS).cos() * glide.vmag;
        glide.vy = (glide.direction * RADS).sin() * glide.vmag;

        glide.lift_ratio = lift_ratio(glide.vmag, glider.falling_speed, glider.gliding_speed);
        if glide.gravity > 0.0 && glide.lift_ratio > 0.0 {
            glide.gravity *= 1.0 - glide.lift_ratio / 50.0;
        }
        let lift = glider.lift_min + (tuning.lift_max - glider.lift_min) * glide.lift_ratio;
        glide.gravity += tuning.gravity - lift;

        self.player.y += glide.vy + glide.gravity;
        self.player.x += glide.vx;
        self.run_landing();
        self.check_mode_goal();
    }

    pub(super) fn check_mode_goal(&mut self) {
        if self.mode_goal_reached {
            return;
        }
        match self.config.mode {
            GameMode::Classic if self.stats.distance >= CLASSIC_GOAL => {
                self.mode_goal_reached = true;
                self.fade_to(Cutscene::ClassicOutro);
            }
            GameMode::Story
                if !self.config.pacifist_medal
                    && !self.day_is_over
                    && self.player.x >= self.obstacles[4].x + 1500.0
                    && !self.stats.destroyed[4] =>
            {
                self.mode_goal_reached = true;
                self.fade_to(Cutscene::Pacifist);
            }
            _ => {}
        }
    }

    /// `runLanding`
    pub(super) fn run_landing(&mut self) {
        if !self.above_ground() || !self.touches_ground_line() {
            return;
        }
        let ground = self.scenery.ground_y();
        self.push(Task::SnowPiling);
        let direction = self.stats.direction;
        // 0 when sliding along, 90 when falling straight down.
        let crash = 90.0 - (90.0 - direction).abs().min((-90.0 - direction).abs());
        let strength = self.stats.speed * self.config.payload.power * (crash / 90.0);
        self.stats.crash_strength = self.stats.crash_strength.max(strength);
        self.stats.best_crash = self.stats.best_crash.max(self.stats.crash_strength);
        let speed = length(self.glide.vx, self.glide.vy) * GROUND_FRICTION;
        if crash <= 10.0 || self.glide.vmag <= SNOW_BOOM_MIN_SPEED {
            self.glide.vmag = speed;
        } else {
            self.landing_effects(crash);
            self.glide.vmag = (1.0 - crash / 90.0) * speed;
        }

        let rotation = self.player.rotation;
        let forward = if (-10.0..=10.0).contains(&rotation) {
            true
        } else if rotation >= 170.0 || rotation <= -170.0 {
            // Sliding on the back wears the propeller down.
            if self.propeller.fuel_max >= 0.0 {
                self.propeller.fuel =
                    (self.propeller.fuel - self.propeller.fuel_max * 0.01).max(-1.0);
                self.glide.vmag *= GROUND_FRICTION;
            }
            false
        } else if self.stats.speed <= 7.0 {
            self.level()
        } else {
            (-90.0..=90.0).contains(&direction)
        };
        self.player.y = ground - GROUND_ADJUST;
        if !forward {
            self.player.y -= HITSPOT_HEIGHT.floor();
        }
        self.glide.direction = if forward { 0.0 } else { 180.0 };
        self.player.turn_to(self.glide.direction);
        self.glide.gravity = 0.0;
        self.glide.vmag = if self.glide.vmag >= 0.5 {
            (self.glide.vmag - GROUND_FIXED_FRICTION).max(0.0)
        } else {
            0.0
        };
        self.glide.vx = (self.glide.direction * RADS).cos() * self.glide.vmag;
        self.glide.vy = (self.glide.direction * RADS).sin() * self.glide.vmag;

        if self.stats.speed == 0.0 {
            if self.glide_end >= 1 {
                self.glide_end -= 1;
            } else {
                self.stage_finished(false);
            }
        } else {
            self.glide_end = GLIDE_END_TIMER;
        }
    }

    fn landing_effects(&mut self, crash: f64) {
        let power = crash / 90.0 * (self.glide.vmag / SNOW_BOOM_MAX_SPEED).min(1.0);
        self.events.push(Event::HardLanding { power });
        self.effects.snow_boom(
            Point::new(self.player.x, self.scenery.ground_y()),
            10.0 + 25.0 * power,
            (10.0 + 25.0 * power) / 10.0,
            (40.0 + 25.0 * power, 1.0),
            0.0,
        );
        for _ in 0..=(3.0 + 6.0 * power) as u32 {
            let rng = &mut self.rng;
            let snow = Thrown {
                kind: snow_part(rng),
                at: self.player.point(),
                scale: 30.0 + rng.random() * 40.0 * power,
                alpha: 50.0 + 50.0 * rng.random(),
                direction: -90.0 - (self.stats.direction - 90.0) - 25.0 + rng.random() * 50.0,
                speed: rng.random() * 15.0 + power * 30.0,
                spin: -5.0 + rng.random() * 10.0,
                resistance: 0.99,
                gravity: 0.4,
                life: 500.0,
                fade: 10.0,
            };
            self.effects.throw(snow);
        }
    }

    /// `snowPiling`
    pub(super) fn run_snow_piling(&mut self) {
        // The script's `a && b || c` lets the second case through above water, where the height
        // test cannot hold because the sea lies lower.
        let grounded = self.touches_ground_line() && (self.above_ground() || !self.level());
        if !grounded {
            self.effects.release_pile();
            self.clip(Task::SnowPiling);
            return;
        }
        let backward = !self.level();
        let offset = self.config.glider.pile_offset;
        let x = if backward {
            self.player.x - offset
        } else {
            self.player.x + offset
        };
        let end = self.scenery.ground_end.x + super::scenery::GROUND_END_WIDTH;
        self.glide.vx *=
            self.effects
                .push_pile(x, self.scenery.ground_y(), end, backward, self.glide.vmag);
    }

    /// `runSea`
    pub(super) fn run_sea(&mut self) {
        let sea = self.scenery.sea_y();
        self.sea_bounce_wait -= 1;
        if self.player.y < sea {
            self.boost.enabled = true;
            if self.old_sea_check {
                self.stage_finished(false);
            }
            self.old_sea_check = false;
            return;
        }
        self.boost.enabled = false;
        self.keys.boost = false;
        let direction = self.stats.direction;
        // The script also asks for `REF_SPEED >= 20`, but the variable is called `REF_speed`.
        // ActionScript 2 compiles `>=` to "not less than", and undefined is not less than 20, so
        // the player bounces at any speed.
        if !self.old_sea_check
            && self.sea_bounce_wait <= 0
            && (SEA_MIN_BOUNCE..=SEA_MAX_BOUNCE).contains(&direction)
        {
            self.stats.sea_bounces += 1;
            let share = (direction - SEA_MIN_BOUNCE).abs() / (SEA_MAX_BOUNCE - SEA_MIN_BOUNCE);
            self.player.turn_to(-45.0 + 30.0 * share);
            self.glide.vx *= SEA_BOUNCE_FRICTION;
            self.glide.vy *= -SEA_BOUNCE_FRICTION;
            self.sea_bounce_wait = SEA_BOUNCE_DELAY;
            self.player.y = sea - 3.0;
            self.splash();
            self.events.push(Event::SeaBounce);
        } else {
            let speed = self.stats.speed;
            if !self.old_sea_check {
                self.splash();
                self.events.push(Event::Dive);
                for _ in 0..=(speed * SEA_BUBBLE_DIVE / 25.0) as u32 {
                    self.bubble();
                }
            }
            self.bubble_count += (speed + 1.0) * SEA_BUBBLE_SPEED_USED;
            while self.bubble_count >= 25.0 {
                self.bubble();
                self.bubble_count -= 25.0;
            }
            if (self.stats.speed_y - self.stats.old_speed_y).abs() <= SEA_END_SPEED {
                self.day_is_over = true;
                self.sea_timer = SEA_END_TIMER;
                self.tasks.clear();
                self.push(Task::Camera);
                self.push(Task::SeaFinish);
                self.run_sea_finish();
                return;
            }
            self.sink();
        }
        self.old_sea_check = self.player.y >= sea;
    }

    fn sink(&mut self) {
        let resistance = SEA_RESISTANCE * self.config.payload.resist;
        self.glide.vx *= resistance;
        self.glide.vy *= resistance;
        self.glide.gravity *= resistance;
        self.glide.gravity -= SEA_FLOAT + self.config.glider.float;
    }

    fn splash(&mut self) {
        self.events.push(Event::Sound(Sound::Splash));
        let at = Point::new(self.player.x, self.scenery.sea_y());
        self.effects.splash(at, self.stats.speed);
    }

    fn bubble(&mut self) {
        self.effects.bubble(
            self.player.point(),
            self.stats.direction,
            self.stats.speed,
            &mut self.rng,
        );
    }

    /// `stageFinishedInSea`: drift up without control until the timer runs out.
    pub(super) fn run_sea_finish(&mut self) {
        let catch = self.config.glider.catch;
        self.sea_timer -= 1;
        if self.sea_timer <= 0 {
            self.end_day();
        }
        let rotation = self.player.rotation;
        let turn = if rotation > 90.0 {
            270.0 - rotation
        } else {
            -90.0 - rotation
        };
        self.player.turn_to(rotation + turn / 20.0);
        self.sink();
        let glide = &mut self.glide;
        glide.direction = glide.vy.atan2(glide.vx) / RADS;
        glide.vmag = length(glide.vx, glide.vy);
        glide.vmag *= pitch_factor(self.player.rotation, catch, 0.7 * catch);
        let red_zone = self.config.glider.red_zone;
        if glide.vmag >= red_zone + 0.1 {
            glide.vmag *=
                1.0 - self.tuning.red_zone_resistance * red_zone_excess(glide.vmag, red_zone);
        }
        glide.vmag *= self.tuning.air_resistance;
        glide.vx = (glide.direction * RADS).cos() * glide.vmag;
        glide.vy = (glide.direction * RADS).sin() * glide.vmag;
        let fall = glide.vy + glide.gravity;
        if self.player.y + fall <= self.scenery.sea_y() {
            self.player.y = self.scenery.sea_y();
            self.sea_timer -= 1;
            if self.sea_timer <= 0 {
                self.end_day();
            }
        }
        self.player.y += fall;
        self.player.x += self.glide.vx;
    }
}
