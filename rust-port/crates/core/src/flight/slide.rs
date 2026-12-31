//! The ramp: sliding, the slide-meter jump, takeoff and the discarded sleigh
//! (layers "Slide", L4620-L4858, and "Slide Meter", L7432-L7543).

use super::effects::Boom;
use super::events::{Event, JumpTier, Sound};
use super::hud::{Hud, music_layers};
use super::math::{Point, RADS};
use super::{Flight, Task};
use serde::{Deserialize, Serialize};

/// `SLIDE_MIN_OBJX`: pixels to look ahead for the slope angle.
const LOOK_AHEAD: f64 = 9.0;
/// `SLIDE_METER_THRESHOLD_AFTER`
const WINDOW_AFTER: f64 = 100.0;
const TRIGGER_LOW: f64 = 64.0;
const TRIGGER_MED: f64 = 85.0;
const TRIGGER_HIGH: f64 = 94.0;

/// Where the player is, `state` in the script.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    /// 0: on the top platform.
    Platform,
    /// 1: falling along the wall.
    Wall,
    /// 2: on the slope and the lip.
    Slope,
    /// 3: off the ramp.
    Air,
}

/// `slide_*`
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slide {
    pub speed: f64,
    /// Slope under the player in degrees.
    pub direction: f64,
}

/// What the slide meter's clip is playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeterAnimation {
    Hidden,
    /// 14 frames.
    In,
    /// Showing [`SlideMeter::value`].
    Meter,
    /// 13 frames.
    Out,
    /// Feedback for a jump: 32, 39 and 54 frames.
    Level(JumpTier),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlideMeter {
    pub x: f64,
    pub y: f64,
    pub animation: MeterAnimation,
    /// Ticks since the animation started.
    pub age: u32,
    /// 1 to 100.
    pub value: u32,
    state: MeterState,
    key: MeterKey,
}

/// `slideMeterState`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum MeterState {
    /// 0
    Waiting,
    /// 0.5: sliding in, already accepts the key.
    Entering,
    /// 1
    Shown,
    /// 2 and 3
    Leaving,
}

/// `slideMeterKeyPushed`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum MeterKey {
    /// `""`
    Open,
    /// `1`
    Pushed,
    /// `null`
    Used,
}

impl SlideMeter {
    pub(super) fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            animation: MeterAnimation::Hidden,
            age: 0,
            value: 1,
            state: MeterState::Waiting,
            key: MeterKey::Open,
        }
    }

    pub(super) fn key_event(&mut self) {
        if self.key == MeterKey::Open {
            self.key = MeterKey::Pushed;
        }
    }

    fn play(&mut self, animation: MeterAnimation) {
        self.animation = animation;
        self.age = 0;
    }
}

/// The sleigh as drawn; it follows the player until takeoff.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sleigh {
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    /// Ticks since a jump sleigh fired its spring or charge; `None` before.
    pub sprung: Option<u32>,
    pub(super) vx: f64,
    pub(super) vy: f64,
    pub(super) vr: f64,
    pub(super) vr_change: f64,
}

impl Flight {
    /// `meterTarget` in stage coordinates.
    pub(super) fn lip(&self) -> Point {
        let target = self.profile.target();
        Point::new(self.ramp.x + target.x, self.ramp.y + target.y)
    }

    fn surface(&self, x: f64) -> f64 {
        self.ramp.y + self.profile.surface(x - self.ramp.x)
    }

    /// `runSlide`
    pub(super) fn run_slide(&mut self) {
        let sleigh = self.config.sleigh;
        let bottom = self.sleigh_bottom();
        self.music.layers = [0.0; 3];
        if !self.slide_sound_started {
            self.events.push(Event::Sound(Sound::SlideLoop));
            self.slide_sound_started = true;
        }
        self.music.slide_factor =
            ((self.slide.speed - sleigh.speed * 4.0) / (sleigh.speed * 25.0)).clamp(0.0, 1.0);

        self.player.x += self.slide.speed * (self.slide.direction * RADS).cos();
        self.player.y += self.slide.speed * (self.slide.direction * RADS).sin();
        let lip = self.lip();
        if self.stage == Stage::Platform && self.player.x >= self.ramp.x - 10.0 {
            self.stage = Stage::Wall;
            self.player.x = self.ramp.x - 8.0;
        } else if self.stage < Stage::Slope && self.player.y >= self.ramp.y + 2.0 {
            self.stage = Stage::Slope;
            // The script also moves the player sideways here (L4684), but by an undefined amount,
            // and Flash ignores NaN positions.
        }

        match self.stage {
            Stage::Platform => {
                let surface = self.surface(self.player.x);
                let ahead = self.surface(self.player.x + LOOK_AHEAD + 1.0);
                self.slide.direction = slope_angle(surface, ahead).max(0.0);
                self.player.y = surface - bottom;
                self.slide.speed *= sleigh.friction;
                self.slide.speed += (sleigh.speed * self.slide.direction * RADS).max(0.0);
                let turn = (self.player.rotation - self.slide.direction) / 5.0;
                self.player.turn_to(self.player.rotation - turn);
            }
            Stage::Wall => {
                self.slide.direction += (90.0 - self.slide.direction) / 4.0;
                self.player.x += (self.ramp.x + bottom - self.player.x) / 4.0;
                self.slide.speed *= sleigh.friction;
                self.slide.speed += sleigh.speed * self.slide.direction / 57.3;
                self.player.turn_to(self.slide.direction);
            }
            Stage::Slope => {
                let surface = self.surface(self.player.x);
                let ahead = self.surface((lip.x - 3.0).min(self.player.x + LOOK_AHEAD));
                let y = self.ramp.y.min(lip.y).max(surface);
                self.slide.direction = self.slide.direction.min(slope_angle(y, ahead));
                self.player.y = y - bottom;
                self.slide.speed += (sleigh.speed * self.slide.direction * RADS).max(0.0);
                // "free acceleration!"
                self.slide.speed *= 1.01;
                self.player.turn_to(self.slide.direction);
                let next = self.slide.speed * 1.2 * (self.slide.direction * RADS).cos();
                if self.player.x + next >= lip.x - 4.0 {
                    self.jump(self.config.ramp.jump_angle, 0.0);
                    return;
                }
            }
            Stage::Air => {}
        }
        let lowest = self.config.ramp.jump_angle.min(0.0);
        self.player.turn_to(self.player.rotation.max(lowest));
    }

    /// `runJump`: takeoff, and the relaunch of the rise secret.
    pub(super) fn jump(&mut self, angle: f64, power: f64) {
        self.keys.boost = false;
        self.events.push(Event::StopSounds);
        self.slide.speed *=
            self.config.sleigh.takeoff_mult * self.slide.speed * self.slide.speed + 1.0;
        // Challenges and medals are checked by `meta` after every tick; only the medal with a
        // cutscene acts on the flight.
        self.push(Task::VerifyMedal);
        let first = self.stage != Stage::Air;
        if first {
            self.stage = Stage::Air;
            self.music.layers = music_layers(self.slide.speed);
            self.events.push(Event::StartMusic);
            self.stats.duration = 0.0;
            self.boost.enabled = true;
        }
        let speed = self.slide.speed;
        self.glide.direction = angle;
        self.glide.vmag = speed;
        self.glide.vx = (angle * RADS).cos() * speed;
        self.glide.vy = (angle * RADS).sin() * speed;
        if power > 0.0 {
            self.glide.vx += ((angle - 50.0) * RADS).cos() * power;
            self.glide.vy += ((angle - 50.0) * RADS).sin() * power;
            self.player
                .turn_to(self.glide.vy.atan2(self.glide.vx) / RADS);
        } else {
            self.player.turn_to(angle);
        }
        let stats = self.config.sleigh;
        self.sleigh.vx = self.glide.vx * stats.takeoff;
        self.sleigh.vy = self.glide.vy * 0.9;
        self.sleigh.vr = -stats.spin + self.rng.random() * stats.spin * 2.0;
        self.sleigh.vr_change = -0.5 * stats.spin + self.rng.random() * stats.spin;
        if first {
            self.clip(Task::Slide);
            self.push_front(Task::Rotate);
            self.push_front(Task::Glide);
            self.push_front(Task::Propeller);
            self.hud = Hud::show(&self.config);
            self.push(Task::Hud);
            if (1..=3).contains(&self.config.bonus.hud) {
                self.bonus_hud.level = self.config.bonus.hud;
                self.push(Task::BonusHud);
            }
            // `initBoost` turns the boost off again; the first glide tick turns it on.
            self.boost = Self::fresh_boost(&self.config);
            self.clip(Task::Boost);
            self.events.push(Event::Takeoff {
                speed: self.glide.vx.hypot(self.glide.vy),
            });
        }
    }

    /// `runSleigh`
    pub(super) fn run_sleigh(&mut self) {
        let sleigh = &mut self.sleigh;
        if self.stage != Stage::Air {
            sleigh.x = self.player.x;
            sleigh.y = self.player.y;
            sleigh.rotation = self.player.rotation;
            return;
        }
        sleigh.vx *= self.config.sleigh.resistance;
        sleigh.vy += self.config.sleigh.gravity;
        sleigh.rotation = super::math::wrap_degrees(sleigh.rotation + sleigh.vr);
        if sleigh.vr.abs() <= 12.0 {
            sleigh.vr += sleigh.vr_change;
        }
        sleigh.x += sleigh.vx;
        sleigh.y += sleigh.vy;
    }

    /// The slide meter clip's own timeline (`slider_jump.as`).
    pub(super) fn step_slide_meter_clip(&mut self) {
        if let Some(age) = &mut self.sleigh.sprung {
            *age += 1;
        }
        self.slide_meter.age += 1;
        let age = self.slide_meter.age;
        match self.slide_meter.animation {
            MeterAnimation::In if age >= 14 => {
                self.slide_meter.play(MeterAnimation::Meter);
                self.slide_meter.state = MeterState::Shown;
            }
            MeterAnimation::Out if age >= 13 => {
                self.slide_meter.play(MeterAnimation::Hidden);
                self.slide_meter.state = MeterState::Leaving;
                self.clip(Task::SlideMeter);
            }
            MeterAnimation::Level(tier) => {
                let length = match tier {
                    JumpTier::Level3 => 54,
                    JumpTier::Level2 => 39,
                    _ => 32,
                };
                if age >= length {
                    self.slide_meter.play(MeterAnimation::Hidden);
                }
            }
            _ => {}
        }
    }

    /// `runSlideMeter`
    pub(super) fn run_slide_meter(&mut self) {
        let lip = self.lip();
        let level = f64::from(self.config.ramp.length_level);
        let window = 30.0 * level * level + 700.0;
        let meter = &mut self.slide_meter;
        meter.x = self.player.x;
        meter.y = self.player.y;
        let distance = lip.distance(self.player.point());
        let value = |window: f64| (100.0 - (distance / window * 100.0).ceil()).clamp(1.0, 100.0);
        let value = if distance <= window && self.player.x <= lip.x {
            if meter.state == MeterState::Waiting {
                meter.play(MeterAnimation::In);
                meter.state = MeterState::Entering;
                meter.key = MeterKey::Open;
            }
            value(window)
        } else if self.player.x >= lip.x {
            let value = value(WINDOW_AFTER);
            if meter.state == MeterState::Shown {
                meter.state = MeterState::Leaving;
                meter.play(MeterAnimation::Out);
            }
            if value <= 1.0 {
                meter.value = 1;
                meter.play(MeterAnimation::Out);
                self.jump_pending = false;
                self.clip(Task::SlideMeter);
                return;
            }
            value
        } else {
            1.0
        };
        meter.value = value as u32;
        if meter.key == MeterKey::Pushed && meter.state != MeterState::Waiting {
            meter.key = MeterKey::Used;
            let tier = if value >= TRIGGER_HIGH {
                JumpTier::Level3
            } else if value >= TRIGGER_MED {
                JumpTier::Level2
            } else if value >= TRIGGER_LOW {
                JumpTier::Level1
            } else {
                JumpTier::Miss
            };
            meter.play(if tier == JumpTier::Miss {
                MeterAnimation::Out
            } else {
                MeterAnimation::Level(tier)
            });
            self.events.push(Event::SlideJump {
                meter: value as u32,
                tier,
            });
            self.clip(Task::SlideMeter);
            self.slide_jump(value);
        }
    }

    /// `runSlideJump`
    pub(super) fn slide_jump(&mut self, meter: f64) {
        if !self.jump_pending {
            return;
        }
        self.jump_pending = false;
        let power = self.config.sleigh.jump * meter.max(20.0) / 100.0;
        if self.stage == Stage::Air {
            let angle = (self.glide.direction - 35.0) * RADS;
            self.glide.vx += angle.cos() * power;
            self.glide.vy += angle.sin() * power;
            self.player
                .turn_to(self.glide.vy.atan2(self.glide.vx) / RADS);
        } else {
            let angle = (self.config.ramp.jump_angle - 30.0).max(self.player.rotation);
            self.jump(angle, power);
        }
        self.sleigh.sprung = Some(0);
        // The (ka)Boom Box.
        if self.config.sleigh.index == 7 {
            let boom = Boom {
                direction: self.player.rotation,
                spread: 60.0,
                power: 45.0,
                scale: 90.0,
                fade: 6.0,
                rate: 2.0,
                trails: 6,
                smoke: 8,
            };
            self.effects.boom(self.player.point(), boom, &mut self.rng);
            self.events.push(Event::Explosion);
        }
    }
}

/// The slope between two surface heights, with the script's divisor of `SLIDE_MIN_OBJX + 2`.
fn slope_angle(y: f64, ahead: f64) -> f64 {
    ((ahead - y) / (LOOK_AHEAD + 2.0)).atan() / RADS
}
