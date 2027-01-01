//! The five Story obstacles, hits, explosions and the cutscenes they start (L6142-L6766).

use super::config::GameMode;
use super::effects::{Boom, Thrown, snow_part};
use super::events::{Cutscene, Event};
use super::hud::{DestructionMeter, nearest};
use super::math::Point;
use super::placement::{OBSTACLES, hitspot_on_stage, player_width};
use super::scenery::FOOT;
use super::{EffectKind, Flight, Task};
use serde::{Deserialize, Serialize};

/// `OBSTACLE_DISTANCE`, in feet from the end of the ramp.
pub const DISTANCE: [f64; 5] = [90.0, 400.0, 1000.0, 2200.0, 4500.0];
/// `OBSTACLE_HEALTH` before the Bonus Shop.
pub const HEALTH: [f64; 5] = [60.0, 250.0, 750.0, 2000.0, 7000.0];
/// `OBSTACLE_BOUNTY`
pub const BOUNTY: [f64; 5] = [40.0, 150.0, 1000.0, 2500.0, 10000.0];
const BOUNTY_UNDER: f64 = 0.45;
const BOUNTY_OVER: f64 = 1.25;
/// Share of the health left over, plus one, from which a kill counts as overkill.
const OVERKILL: [f64; 5] = [3.0, 2.0, 2.0, 1.8, 1.7];
/// `AFTER_COLLISION_TIMEOUT`
const AFTER_COLLISION: f64 = 45.0;

/// Which drawing of the obstacle to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObstacleFrame {
    Idle,
    /// The snowman without its hat.
    NoHat,
    Kill,
    /// Snow Hill only: between a kill and an overkill.
    OverkillSmall,
    Overkill,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Obstacle {
    /// Centre of its base on the ground line; see [`super::placement::OBSTACLES`] for the bounds.
    pub x: f64,
    pub y: f64,
    pub frame: ObstacleFrame,
    /// `obstacle_health_left`
    pub health: f64,
    /// `OBSTACLE_HEALTH` after the Bonus Shop.
    pub health_max: f64,
}

impl Obstacle {
    pub fn point(&self) -> Point {
        Point::new(self.x, self.y)
    }
}

/// `hit_speedLoss`: share of the speed left after breaking through.
pub fn speed_kept(hit_ratio: f64) -> f64 {
    0.98 - 0.5 * (4.0 - (hit_ratio - 1.0)).max(0.0) / 4.0
}

impl Flight {
    /// `checkCollideTarget` and `runCollide`: only the nearest obstacle is tested.
    pub(super) fn collide(&mut self) {
        if self.config.mode != GameMode::Story {
            return;
        }
        let target = nearest(self.player.x, &self.obstacles);
        if self.stats.direction >= 1.0 && target <= 2 {
            self.stats.direction *= -1.0;
        }
        // The broken drawings have no hit area.
        if self.stats.destroyed[target] {
            return;
        }
        let shape = &OBSTACLES[target];
        let place = self.obstacles[target].point();
        let area = hitspot_on_stage(
            self.player.point(),
            self.player.rotation,
            self.player.hitspot_frame,
        );
        if !shape.hits_body(place, &area) {
            return;
        }

        let power = self.stats.speed * self.config.payload.power;
        self.hit_ratio = (power / self.obstacles[target].health_max).min(6.0);
        self.touched_obstacle = true;
        self.obstacles[target].health -= power;
        self.show_destruction_meter(target);
        self.events.push(Event::ObstacleHit {
            obstacle: target,
            damage: power,
        });
        if self.obstacles[target].health <= 0.0 {
            self.destroy_obstacle(target, false);
            self.events.push(Event::Flash([1, 1, 2, 3, 4][target]));
            let kept = speed_kept(self.hit_ratio);
            self.glide.vx *= kept;
            self.glide.vy *= kept;
        } else {
            if target == 0 && shape.hits_hat(place, &area) {
                self.throw_hat(self.hit_ratio);
                self.obstacles[0].frame = ObstacleFrame::NoHat;
            }
            self.get_stuck(target);
        }
    }

    /// The obstacle held: the player is stuck in it until the timer or the explosive goes off.
    fn get_stuck(&mut self, target: usize) {
        let place = self.obstacles[target].point();
        let shape = &OBSTACLES[target];
        if target == 0 {
            let width = player_width(self.player.rotation, self.player.hitspot_frame);
            self.player.x = if self.glide.vx >= 0.0 {
                place.x - width / 2.0 + 30.0
            } else {
                place.x + width / 2.0 - 30.0
            };
        } else {
            let (left, right) = shape.reach(place, self.player.y).unwrap_or((0.0, 0.0));
            self.player.x = if self.stats.old_x <= place.x {
                place.x - left
            } else {
                place.x + right
            };
        }
        self.freeze_player();
        self.stuck_effects(target);
        if self.has_explosive() {
            self.push(Task::DelayedBoom);
            self.exploding_on = target;
        } else {
            self.stats.destruction += BOUNTY[target] * BOUNTY_UNDER * self.hit_ratio;
            self.set_timer_out(AFTER_COLLISION);
        }
    }

    fn stuck_effects(&mut self, target: usize) {
        let place = self.obstacles[target].point();
        let speed = self.glide.vmag;
        let direction = self.stats.direction;
        let power = if target == 0 {
            15.0
        } else {
            15.0 + speed / 5.0
        };
        self.effects.snow_boom(
            Point::new(place.x, self.player.y),
            power,
            1.3,
            (30.0, 1.0),
            direction - 90.0,
        );
        // The snow hill's cap starts 290 px up, below that it is rock.
        let rock = target == 2 && place.y - self.player.y < 290.0;
        let count = match target {
            0 => 8.0,
            _ if rock => 6.0 + speed / 14.0,
            _ => 8.0 + speed / 20.0,
        };
        for _ in 0..=count as u32 {
            let rng = &mut self.rng;
            let at = if target == 0 {
                Point::new(place.x, self.player.y)
            } else {
                Point::new(
                    self.player.x + rng.random() * 30.0 - 15.0,
                    self.player.y + rng.random() * 30.0 - 15.0,
                )
            };
            let (kind, spread) = if rock {
                (EffectKind::RockPart, 60.0)
            } else {
                (snow_part(rng), 30.0)
            };
            let thrown = Thrown {
                kind,
                at,
                scale: 10.0 + rng.random() * spread,
                alpha: 50.0 + 50.0 * rng.random(),
                direction: direction - 180.0 - 40.0 + rng.random() * 80.0,
                speed: rng.random() * 10.0,
                spin: -5.0 + rng.random() * 10.0,
                resistance: 0.99,
                gravity: 0.4,
                life: 300.0,
                fade: 10.0,
            };
            self.effects.throw(thrown);
        }
    }

    fn throw_hat(&mut self, ratio: f64) {
        let place = self.obstacles[0].point();
        let rng = &mut self.rng;
        let hat = Thrown {
            kind: EffectKind::SnowmanHat,
            at: Point::new(place.x, place.y - 40.0),
            scale: 100.0,
            alpha: 100.0,
            direction: self.stats.direction - 20.0 + 40.0 * rng.random(),
            speed: rng.random() * 40.0 * ratio + (40.0 * ratio - 1.0),
            spin: -rng.random() * 16.0 - 8.0,
            resistance: 0.9,
            gravity: 0.4,
            life: 500.0,
            fade: 10.0,
        };
        self.effects.throw(hat);
    }

    /// `damageMeterSet`
    fn show_destruction_meter(&mut self, target: usize) {
        let obstacle = &self.obstacles[target];
        self.destruction_meter = Some(DestructionMeter::new(
            target,
            obstacle.health,
            obstacle.health_max,
        ));
    }

    /// `destroyObstacle`
    fn destroy_obstacle(&mut self, target: usize, by_explosion: bool) {
        let power = if by_explosion {
            self.config.payload.boom / 6.0
        } else {
            self.stats.speed
        };
        let obstacle = self.obstacles[target];
        let ratio = (obstacle.health.abs() / obstacle.health_max + 1.0).min(5.0);
        let overkill = ratio >= OVERKILL[target];

        if target == 4 && !self.config.story_completed {
            self.tasks.clear();
            self.fade_to(Cutscene::StoryOutro);
        }
        // For the snowman the flash comes from the hit alone.
        if target > 0 {
            self.events.push(Event::Flash(target as u8 + 1));
        }
        self.debris(target, ratio, power, by_explosion);

        self.obstacles[target].frame = if overkill {
            ObstacleFrame::Overkill
        } else if target == 2 && ratio >= 1.5 {
            ObstacleFrame::OverkillSmall
        } else {
            ObstacleFrame::Kill
        };
        self.stats.destruction += BOUNTY[target] * if overkill { BOUNTY_OVER } else { 1.0 };
        self.stats.destroyed[target] = true;
        self.stats.destroyed_count += 1;
        self.ever_destroyed[target] = true;
        self.events.push(Event::ObstacleDestroyed {
            obstacle: target,
            overkill,
            by_explosion,
        });
        self.check_planet_crusher();
    }

    fn debris(&mut self, target: usize, ratio: f64, power: f64, by_explosion: bool) {
        /// Loop bound per `ratio`, horizontal spread, scale base, scale per ratio, scale variation,
        /// alpha variation, thrown speed (base, variation, share of power), gravity.
        struct Shower {
            rock: bool,
            count: f64,
            x: (f64, f64),
            scale: (f64, f64, f64),
            alpha: f64,
            speed: (f64, f64, f64),
            gravity: f64,
        }
        const NORMAL: (f64, f64, f64) = (2.0, 5.0, 0.6);
        const LATE: (f64, f64, f64) = (1.0, 4.0, 0.4);
        let shower = |rock, count, x, scale, alpha| Shower {
            rock,
            count,
            x,
            scale,
            alpha,
            speed: NORMAL,
            gravity: 0.4,
        };
        let late = |shower: Shower| Shower {
            speed: LATE,
            gravity: 0.3,
            ..shower
        };
        let near = (-10.0, 20.0);
        let wide = (-200.0, 400.0);
        let big = (250.0, 25.0, 40.0);
        let mut showers = match target {
            0 => vec![shower(false, 10.0, near, (70.0, 15.0, 40.0), 50.0)],
            1 => vec![
                shower(false, 15.0, near, (60.0, 15.0, 40.0), 80.0),
                shower(false, 2.0, near, big, 80.0),
            ],
            2 => vec![
                shower(true, 6.0, wide, (120.0, 15.0, 40.0), 80.0),
                shower(true, 2.0, (-400.0, 400.0), big, 80.0),
                shower(false, 1.0, wide, big, 80.0),
            ],
            3 => vec![shower(
                false,
                10.0,
                (-400.0, 800.0),
                (250.0, 35.0, 150.0),
                80.0,
            )],
            _ => Vec::new(),
        };
        if target == 1 && ratio >= OVERKILL[1] {
            showers.push(late(shower(false, 3.0, near, big, 80.0)));
        }
        if target == 2 && ratio >= 1.5 {
            let x = if ratio >= OVERKILL[2] {
                wide
            } else {
                (-100.0, 200.0)
            };
            showers.push(late(shower(true, 1.0, x, big, 80.0)));
        }
        // Only the snowman's pieces fly slower in an explosion (L6505).
        let damp = if target == 0 && by_explosion {
            0.3
        } else {
            1.0
        };
        let place = self.obstacles[target].point();
        let direction = self.stats.direction;
        for shower in showers {
            for _ in 0..=(shower.count * ratio) as u32 {
                let rng = &mut self.rng;
                let kind = if shower.rock {
                    EffectKind::RockPart
                } else {
                    snow_part(rng)
                };
                let (base, vary, share) = shower.speed;
                let thrown = Thrown {
                    kind,
                    at: Point::new(
                        place.x + shower.x.0 + rng.random() * shower.x.1,
                        place.y - rng.random() * 40.0 - 5.0,
                    ),
                    scale: shower.scale.0 - shower.scale.1 * ratio + shower.scale.2 * rng.random(),
                    alpha: 140.0 - 10.0 * ratio - rng.random() * shower.alpha,
                    direction: direction - 40.0 + 80.0 * rng.random(),
                    speed: damp
                        * (base
                            + rng.random() * vary
                            + rng.random() * power * share
                            + power * 0.45),
                    spin: -12.0 + rng.random() * 24.0,
                    resistance: 0.985,
                    gravity: shower.gravity,
                    life: 500.0,
                    fade: 10.0,
                };
                self.effects.throw(thrown);
            }
        }
        if target == 0 {
            let rng = &mut self.rng;
            let carrot = Thrown {
                kind: EffectKind::SnowmanCarrot,
                at: Point::new(place.x, place.y - 30.0),
                scale: 100.0,
                alpha: 100.0,
                direction: direction - 10.0 + rng.random() * 20.0,
                speed: rng.random() * 30.0 * ratio + (25.0 * ratio - 1.0),
                spin: -rng.random() * 16.0 - 8.0,
                resistance: 0.99,
                gravity: 0.4,
                life: 500.0,
                fade: 10.0,
            };
            self.effects.throw(carrot);
            if self.obstacles[0].frame == ObstacleFrame::Idle {
                self.throw_hat(ratio);
            }
        }
        if target == 4 {
            self.effects.wall_death();
        }
    }

    pub(super) fn has_explosive(&self) -> bool {
        (5..=7).contains(&self.config.payload.index)
    }

    /// `delayedBoom` and `destroyBoom`
    pub(super) fn run_delayed_boom(&mut self) {
        self.boom_count -= 1;
        if self.boom_count > 0 {
            return;
        }
        let (spread, power, scale, fade, rate, trails, smoke, flash) =
            match self.config.payload.index {
                5 => (40.0, 25.0, 90.0, 6.0, 2.0, 5, 5, 3),
                6 => (90.0, 35.0, 100.0, 5.0, 2.0, 3, 7, 4),
                _ => (140.0, 30.0, 130.0, 7.0, 4.0, 4, 6, 5),
            };
        let boom = Boom {
            direction: self.player.rotation - 180.0,
            spread,
            power,
            scale,
            fade,
            rate,
            trails,
            smoke,
        };
        self.effects.boom(self.player.point(), boom, &mut self.rng);
        self.events.push(Event::Explosion);
        self.events.push(Event::Flash(flash));
        self.set_timer_out(self.config.payload.boom_out);
        self.player.visible = false;

        let target = self.exploding_on;
        let damage = self.config.payload.boom;
        let ratio = (damage / self.obstacles[target].health).min(6.0);
        self.obstacles[target].health -= damage;
        self.show_destruction_meter(target);
        if self.obstacles[target].health <= 0.0 {
            self.stats.direction = -90.0;
            self.destroy_obstacle(target, true);
        } else {
            self.stats.destruction += BOUNTY[target] * BOUNTY_UNDER * (self.hit_ratio + ratio);
        }
        self.clip(Task::DelayedBoom);
    }

    /// `freezePlayer`
    pub(super) fn freeze_player(&mut self) {
        self.stats.speed_x = 0.0;
        self.keys.boost = false;
        self.run_boost();
        self.boost.enabled = false;
        self.clip(Task::Glide);
        self.clip(Task::Collide);
        self.clip(Task::Rotate);
        self.clip(Task::VerifyChallenge);
    }

    /// `setTimerOut` with the default action "end".
    pub(super) fn set_timer_out(&mut self, frames: f64) {
        self.timer_out = frames;
        self.clip(Task::Glide);
        self.clip(Task::Rotate);
        self.push(Task::TimerOut);
    }

    /// Where obstacle `index` stands, in feet times [`FOOT`] from the end of the ramp.
    pub(super) fn obstacle_offset(index: usize) -> f64 {
        DISTANCE[index] * FOOT
    }
}
