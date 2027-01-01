//! Particles and splashes (layer "Effects", L7008-L7370), simulated here so that the game only has
//! to draw them.

use super::math::Point;
use super::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Frames `explosion_puff_1..3` play before they remove themselves.
pub const PUFF_FRAMES: u32 = 60;
/// Frames `snow_piling` has.
pub const PILE_FRAMES: u32 = 1500;
const PILE_LIFE: f64 = 500.0;
const PILE_DELAY: f64 = 100.0;
/// `_height` of `snow_part` at 100 %, a choice.
const SNOW_PART_HEIGHT: f64 = 24.0;
const BOOM_POWER_VAR: f64 = 0.35;

/// What to draw for an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectKind {
    /// `snow_part`, variant 1 to 5.
    SnowPart(u8),
    RockPart,
    SnowmanHat,
    SnowmanCarrot,
    /// `player_boost6_pin`: the Canned Air's safety pin.
    CanPin,
    /// `player_boost11_partN`: a spent "Lift-Off" stage, 1 to 4.
    LiftOffPart(u8),
    Bubble,
    /// `snow_boom`: burst of snow, origin at its base, growing towards -y of its rotation.
    SnowBoom,
    /// `splash`: water column, origin at its base.
    Splash,
    /// `explosion_puff_1`: orange fire.
    Fire,
    /// `explosion_puff_2`: yellow smoke.
    YellowSmoke,
    /// `explosion_puff_3`: white smoke.
    WhiteSmoke,
    /// `snow_piling`: the heap pushed along by a sliding player, frame 1 to [`PILE_FRAMES`].
    SnowPile {
        frame: u32,
        backward: bool,
    },
    /// Falling chunk of The Wall, variant 1 to 5. Drawn over the whole screen.
    WallPiece(u8),
}

/// One drawn effect in stage coordinates. Scales and alpha are 1 for 100 %.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub kind: EffectKind,
    pub x: f64,
    pub y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    /// Degrees, clockwise.
    pub rotation: f64,
    pub alpha: f64,
    /// Ticks since it appeared.
    pub age: u32,
    vx: f64,
    vy: f64,
    spin: f64,
    motion: Motion,
    in_camera: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Motion {
    /// `generateParticle`
    Thrown {
        resistance: f64,
        gravity: f64,
        life: f64,
        fade: f64,
    },
    Bubble {
        life: f64,
    },
    /// Snow bursts and splashes: they shoot up, then sink back.
    Burst {
        power: f64,
        fade: f64,
        widen: f64,
    },
    Fire,
    Smoke,
    /// The pile is still being pushed.
    Pushed,
    Pile {
        life: f64,
    },
    WallPiece {
        life: i32,
    },
}

/// Invisible emitter that leaves fire behind.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Trail {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    count: f64,
    scale: f64,
    fade: f64,
    rate: f64,
}

/// Arguments of `generateParticle`; scale and alpha in percent as in the script.
#[derive(Clone, Copy, Debug)]
pub(super) struct Thrown {
    pub kind: EffectKind,
    pub at: Point,
    pub scale: f64,
    pub alpha: f64,
    pub direction: f64,
    pub speed: f64,
    pub spin: f64,
    pub resistance: f64,
    pub gravity: f64,
    pub life: f64,
    pub fade: f64,
}

/// Arguments of `boom`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Boom {
    pub direction: f64,
    pub spread: f64,
    pub power: f64,
    pub scale: f64,
    pub fade: f64,
    pub rate: f64,
    pub trails: u32,
    pub smoke: u32,
}

/// The snow heap in front of a sliding player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Piling {
    count: f64,
    started: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Effects {
    items: Vec<Effect>,
    trails: Vec<Trail>,
    piling: Piling,
    wall_death: Option<u32>,
}

/// `Math.ceil(Math.random()*4.9+0.1)`: one of the five snow drawings.
fn snow_variant(rng: &mut Rng) -> u8 {
    (rng.random() * 4.9 + 0.1).ceil() as u8
}

/// `snow_part` with a random drawing.
pub(super) fn snow_part(rng: &mut Rng) -> EffectKind {
    EffectKind::SnowPart(snow_variant(rng))
}

/// Width of the drawn heap; only its growth is known from the script.
fn pile_width(frame: u32) -> f64 {
    30.0 + 0.12 * f64::from(frame)
}

impl Effects {
    /// Everything to draw, oldest (lowest) first.
    pub fn items(&self) -> &[Effect] {
        &self.items
    }

    fn add(&mut self, kind: EffectKind, at: Point, motion: Motion) -> &mut Effect {
        let index = self.items.len();
        self.items.push(Effect {
            kind,
            x: at.x,
            y: at.y,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            alpha: 1.0,
            age: 0,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
            motion,
            in_camera: true,
        });
        &mut self.items[index]
    }

    pub(super) fn throw(&mut self, thrown: Thrown) {
        let motion = Motion::Thrown {
            resistance: thrown.resistance,
            gravity: thrown.gravity,
            life: thrown.life,
            fade: thrown.fade / 100.0,
        };
        let effect = self.add(thrown.kind, thrown.at, motion);
        effect.scale_x = thrown.scale / 100.0;
        effect.scale_y = effect.scale_x;
        effect.alpha = thrown.alpha / 100.0;
        effect.vx = thrown.speed * (thrown.direction / 57.3).cos();
        effect.vy = thrown.speed * (thrown.direction / 57.3).sin();
        effect.spin = thrown.spin;
    }

    /// `generateBubble`
    pub(super) fn bubble(&mut self, player: Point, direction: f64, speed: f64, rng: &mut Rng) {
        let at = Point::new(
            player.x - 35.0 + rng.random() * 70.0,
            player.y - 35.0 + rng.random() * 70.0,
        );
        let life = 75.0 + rng.random() * 50.0;
        let effect = self.add(EffectKind::Bubble, at, Motion::Bubble { life });
        effect.scale_x = 0.5 + rng.random() * 0.7;
        effect.scale_y = effect.scale_x;
        effect.alpha = 0.3 + rng.random() * 0.7;
        let angle = |rng: &mut Rng| (direction - 10.0 + 20.0 * rng.random()) * PI / 180.0;
        effect.vx = angle(rng).cos() * speed;
        effect.vy = angle(rng).sin() * speed;
    }

    /// `snowBoom`; scales in percent.
    pub(super) fn snow_boom(
        &mut self,
        at: Point,
        power: f64,
        fade: f64,
        scale: (f64, f64),
        rotation: f64,
    ) {
        let motion = Motion::Burst {
            power,
            fade,
            widen: 0.6,
        };
        let effect = self.add(EffectKind::SnowBoom, at, motion);
        effect.scale_x = scale.0 / 100.0;
        effect.scale_y = scale.1 / 100.0;
        effect.rotation = rotation;
    }

    /// `waterSplash`: a high splash and a flat one.
    pub(super) fn splash(&mut self, at: Point, power: f64) {
        let high = Motion::Burst {
            power: 16.0 + power,
            fade: power / 15.0,
            widen: 0.6,
        };
        let effect = self.add(EffectKind::Splash, at, high);
        effect.scale_x = (30.0 + power / 10.0) / 100.0;
        effect.scale_y = 0.01;
        let flat = Motion::Burst {
            power: 2.0 + power * 0.5,
            fade: power / 20.0,
            widen: 1.0,
        };
        let effect = self.add(EffectKind::Splash, at, flat);
        effect.scale_x = (140.0 + power / 6.0) / 100.0;
        effect.scale_y = 0.01;
    }

    /// `boom`: trails of fire and a cloud of smoke.
    pub(super) fn boom(&mut self, at: Point, boom: Boom, rng: &mut Rng) {
        let vary =
            |rng: &mut Rng, base: f64| base - BOOM_POWER_VAR * boom.power * (rng.random() - 0.5);
        for _ in 0..boom.trails {
            let count = rng.random() * 6.0;
            let angle =
                |rng: &mut Rng| ((rng.random() - 0.5) * boom.spread + boom.direction) * 0.01745;
            let vx = angle(rng).cos() * vary(rng, boom.power);
            let vy = angle(rng).sin() * vary(rng, boom.power);
            self.trails.push(Trail {
                x: at.x,
                y: at.y,
                vx,
                vy,
                count,
                scale: boom.scale,
                fade: boom.fade,
                rate: boom.rate,
            });
        }
        for _ in 0..boom.smoke {
            for kind in [EffectKind::YellowSmoke, EffectKind::WhiteSmoke] {
                let place = Point::new(
                    at.x + (rng.random() - 0.5) * 20.0,
                    at.y + (rng.random() - 0.5) * 20.0,
                );
                let scale = (boom.scale + boom.scale * (rng.random() - 0.5) * 0.5) / 100.0;
                let side = if rng.random() >= 0.5 { 90.0 } else { -90.0 };
                let angle = |rng: &mut Rng| {
                    ((rng.random() - 0.5) * boom.spread + boom.direction + side) * 0.01745
                };
                let vx = angle(rng).cos() * vary(rng, boom.power / 3.0);
                let vy = angle(rng).sin() * vary(rng, boom.power / 3.0);
                let effect = self.add(kind, place, Motion::Smoke);
                effect.scale_x = scale;
                effect.scale_y = scale;
                effect.vx = vx;
                effect.vy = vy;
            }
        }
    }

    /// `the_wall_death`: snow falls across the screen, starting 30 frames later.
    pub(super) fn wall_death(&mut self) {
        self.wall_death = Some(1);
    }

    /// `snowPiling` while the player touches the ground. Returns what is left of the horizontal
    /// speed after pushing the heap.
    pub(super) fn push_pile(
        &mut self,
        x: f64,
        ground_y: f64,
        ground_end: f64,
        backward: bool,
        speed: f64,
    ) -> f64 {
        self.piling.count += speed / 5.0;
        let count = self.piling.count;
        if count >= PILE_DELAY && !self.piling.started {
            self.piling.started = true;
            let kind = EffectKind::SnowPile { frame: 1, backward };
            self.add(kind, Point::new(x, ground_y), Motion::Pushed)
                .in_camera = false;
            return 1.0;
        }
        if count < PILE_DELAY + 1.0 {
            return 1.0;
        }
        let frame = ((count - PILE_DELAY).ceil() as u32).min(PILE_FRAMES);
        if let Some(pile) = self.pushed_pile() {
            pile.x = x.min(ground_end - pile_width(frame) * 1.3);
            pile.y = ground_y;
            if let EffectKind::SnowPile { frame: shown, .. } = &mut pile.kind {
                *shown = frame;
            }
        }
        (1.0 - 0.3 * ((count - PILE_DELAY) / f64::from(PILE_FRAMES))).max(0.7)
    }

    /// `snowPiling` once the player lifts off: leave the heap behind.
    pub(super) fn release_pile(&mut self) {
        if let Some(pile) = self.pushed_pile() {
            pile.motion = Motion::Pile { life: PILE_LIFE };
            pile.in_camera = true;
        }
        self.piling = Piling::default();
    }

    fn pushed_pile(&mut self) -> Option<&mut Effect> {
        self.items
            .iter_mut()
            .rev()
            .find(|effect| effect.motion == Motion::Pushed)
    }

    pub(super) fn shift(&mut self, by: Point) {
        for effect in self.items.iter_mut().filter(|effect| effect.in_camera) {
            effect.x += by.x;
            effect.y += by.y;
        }
        for trail in &mut self.trails {
            trail.x += by.x;
            trail.y += by.y;
        }
    }

    /// Every clip's `onEnterFrame`.
    pub(super) fn step(&mut self, ground_y: f64, sea_y: f64, rng: &mut Rng) {
        self.items
            .retain_mut(|effect| step_effect(effect, ground_y, sea_y, rng));

        let mut fires = Vec::new();
        self.trails.retain_mut(|trail| {
            trail.x += trail.vx;
            trail.y += trail.vy;
            trail.vx *= 0.96;
            trail.vy = trail.vy * 0.97 + 0.7;
            trail.scale -= trail.fade;
            if trail.scale <= 30.0 {
                return false;
            }
            trail.count -= 1.0;
            if trail.count <= 0.0 {
                let scale = trail.scale + 0.2 * trail.scale * (rng.random() - 0.65);
                let spin = 50.0 * (rng.random() - 0.5);
                fires.push((Point::new(trail.x, trail.y), scale / 100.0, spin));
                trail.count = trail.rate;
            }
            true
        });
        for (at, scale, spin) in fires {
            let effect = self.add(EffectKind::Fire, at, Motion::Fire);
            effect.scale_x = scale;
            effect.scale_y = scale;
            effect.spin = spin;
            // The script never hands these puffs to the camera (L7311), so they stay on screen.
            effect.in_camera = false;
        }

        if let Some(frame) = &mut self.wall_death {
            *frame += 1;
            let pieces = match *frame {
                30 | 79 => 4,
                98 | 119 | 142 | 167 => 1,
                _ => 0,
            };
            if *frame >= 527 {
                self.wall_death = None;
                self.items
                    .retain(|effect| !matches!(effect.kind, EffectKind::WallPiece(_)));
            }
            for _ in 0..pieces {
                let motion = Motion::WallPiece { life: 135 };
                let effect = self.add(EffectKind::WallPiece(1), Point::default(), motion);
                effect.in_camera = false;
                drop_wall_piece(effect, 200.0, rng);
            }
        }
    }
}

fn drop_wall_piece(effect: &mut Effect, spread: f64, rng: &mut Rng) {
    let scale = 50.0 + rng.random() * 250.0;
    effect.scale_x = scale / 100.0;
    effect.scale_y = effect.scale_x;
    effect.kind = EffectKind::WallPiece((4.99 * rng.random() + 0.01).ceil() as u8);
    effect.alpha = 0.5 + rng.random() * 0.7;
    effect.x = 740.0 * rng.random() - 50.0;
    effect.y = -SNOW_PART_HEIGHT * effect.scale_y - rng.random() * spread;
    effect.vy = 10.0 + rng.random() * 35.0 + scale / 15.0;
}

/// Advances one effect; false removes it.
fn step_effect(effect: &mut Effect, ground_y: f64, sea_y: f64, rng: &mut Rng) -> bool {
    effect.age += 1;
    match &mut effect.motion {
        Motion::Thrown {
            resistance,
            gravity,
            life,
            fade,
        } => {
            *life -= 1.0;
            if *life <= 0.0 {
                effect.alpha -= *fade;
                if *fade <= 0.0 || effect.alpha <= 0.0 {
                    return false;
                }
            }
            effect.x += effect.vx;
            effect.y += effect.vy;
            effect.rotation += effect.spin;
            effect.vx *= *resistance;
            effect.vy = effect.vy * *resistance + *gravity;
        }
        Motion::Bubble { life } => {
            *life -= 1.0;
            if *life <= 0.0 {
                if effect.scale_x < 0.05 {
                    return false;
                }
                effect.scale_x -= 0.02;
                effect.scale_y = effect.scale_x;
            }
            effect.x += effect.vx;
            effect.y += effect.vy;
            effect.vx *= 0.83;
            effect.vy = effect.vy * 0.83 - 1.4;
            // Meant to fade out near the surface, but `this.alpha` (L7115) is undefined, and
            // `undefined <= 3` is true in ActionScript 2: the bubble is gone at once.
            if effect.y <= sea_y + 50.0 {
                return false;
            }
        }
        Motion::Burst { power, fade, widen } => {
            effect.scale_y += (*power - *fade) / 100.0;
            effect.scale_x += *fade * *widen / 100.0;
            *power = (*power * 0.9 - 1.0).max(0.0);
            if *power <= 1.0 {
                effect.alpha = (effect.alpha - 0.03).max(0.0);
            }
            if effect.scale_y <= 0.0 {
                return false;
            }
            // Without speed nothing ever pulls the burst down again; drop it once it is invisible.
            if effect.alpha <= 0.0 {
                return false;
            }
        }
        Motion::Fire => {
            effect.rotation += effect.spin;
            effect.spin *= 0.95;
            return effect.age < PUFF_FRAMES;
        }
        Motion::Smoke => {
            effect.x += effect.vx;
            effect.y += effect.vy;
            effect.vx *= 0.92;
            effect.vy *= 0.92;
            return effect.age < PUFF_FRAMES;
        }
        Motion::Pushed => {}
        Motion::Pile { life } => {
            effect.y = ground_y;
            *life -= 1.0;
            if *life <= 0.0 {
                effect.alpha -= 0.01;
                return effect.alpha > 0.0;
            }
        }
        Motion::WallPiece { life } => {
            *life -= 1;
            let life = *life;
            effect.y += effect.vy;
            if effect.y >= SNOW_PART_HEIGHT * effect.scale_y + 480.0 {
                if life < 1 {
                    return false;
                }
                drop_wall_piece(effect, 50.0, rng);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thrown_particles_move_before_they_slow_down() {
        let mut effects = Effects::default();
        effects.throw(Thrown {
            kind: EffectKind::RockPart,
            at: Point::new(10.0, 20.0),
            scale: 50.0,
            alpha: 100.0,
            direction: 0.0,
            speed: 10.0,
            spin: 3.0,
            resistance: 0.5,
            gravity: 0.4,
            life: 2.0,
            fade: 60.0,
        });
        let mut rng = Rng::new(1);
        effects.step(0.0, 0.0, &mut rng);
        effects.step(0.0, 0.0, &mut rng);
        let rock = effects.items()[0];
        assert_eq!((rock.x, rock.rotation), (25.0, 6.0));
        assert!((rock.y - 20.4).abs() < 1e-12);
        assert!((rock.alpha - 0.4).abs() < 1e-12);
        effects.step(0.0, 0.0, &mut rng);
        assert!(effects.items().is_empty());
    }

    #[test]
    fn explosions_leave_fire_and_clean_up() {
        let mut effects = Effects::default();
        let mut rng = Rng::new(3);
        let boom = Boom {
            direction: 0.0,
            spread: 60.0,
            power: 45.0,
            scale: 90.0,
            fade: 6.0,
            rate: 2.0,
            trails: 6,
            smoke: 8,
        };
        effects.boom(Point::new(320.0, 240.0), boom, &mut rng);
        assert_eq!(effects.items().len(), 16);
        for _ in 0..10 {
            effects.step(0.0, 0.0, &mut rng);
        }
        assert!(
            effects
                .items()
                .iter()
                .any(|effect| effect.kind == EffectKind::Fire)
        );
        for _ in 0..80 {
            effects.step(0.0, 0.0, &mut rng);
        }
        assert!(effects.items().is_empty() && effects.trails.is_empty());
    }

    #[test]
    fn pile_slows_the_player_by_up_to_thirty_percent() {
        let mut effects = Effects::default();
        assert_eq!(effects.push_pile(0.0, 0.0, 1e6, false, 500.0), 1.0);
        // The next push reaches a count of 850, half of the 1500 frames.
        let kept = effects.push_pile(0.0, 0.0, 1e6, false, 3750.0);
        assert!((kept - 0.85).abs() < 1e-12);
        assert_eq!(effects.push_pile(0.0, 0.0, 1e6, false, 1e6), 0.7);
        effects.release_pile();
        assert!(effects.pushed_pile().is_none());
    }
}
