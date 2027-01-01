//! `runCam` and `delayCam` (L4389-L4491).
//!
//! The camera never moves: it pushes everything on stage the other way. All positions in this
//! module tree are therefore stage positions, exactly as in the original, and every drawn thing
//! gets shifted by [`Camera::run`] once per tick.

use super::math::{Point, length};
use serde::{Deserialize, Serialize};

const CENTER: Point = Point::new(320.0, 240.0);
const BOUND_LIMIT: f64 = 80.0;
const ACCELERATION: f64 = 0.3;
const FRICTION: f64 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub vx: f64,
    pub vy: f64,
    frozen: u32,
    slowed: u32,
    slowed_max: u32,
}

impl Camera {
    /// Freeze for some frames, then ease back in over `slowed` frames.
    pub fn delay(&mut self, frozen: u32, slowed: u32, momentum: f64) {
        self.vx *= momentum;
        self.vy *= momentum;
        self.frozen = frozen;
        self.slowed = slowed;
        self.slowed_max = slowed;
    }

    /// Follow the player for one tick. Returns how far to move the stage, or `None` while frozen;
    /// background layers scale x, never y.
    pub fn run(&mut self, player: Point) -> Option<Point> {
        if self.frozen >= 1 {
            self.frozen -= 1;
            return None;
        }
        let dx = CENTER.x - player.x;
        let dy = CENTER.y - player.y;
        let ratio = 1.0 + (length(dx, dy) / 100.0).min(2.0);
        self.vx *= FRICTION;
        self.vy *= FRICTION;
        // Stop at once instead of drifting away from the player.
        if (self.vx >= 0.1 && dx <= -0.1) || (self.vx <= -0.1 && dx >= 0.1) {
            self.vx = 0.0;
        }
        if (self.vy >= 0.1 && dy <= -0.1) || (self.vy <= -0.1 && dy >= 0.1) {
            self.vy = 0.0;
        }
        if self.slowed >= 1 {
            self.slowed -= 1;
            let share = f64::from(self.slowed_max - self.slowed) / f64::from(self.slowed_max);
            self.vx += dx * ACCELERATION * share;
            self.vy += dy * ACCELERATION * share;
        } else {
            self.vx += dx * ACCELERATION * ratio;
            self.vy += dy * ACCELERATION * ratio;
            if dx.abs() >= BOUND_LIMIT || dy.abs() >= BOUND_LIMIT {
                let limit = |d: f64| (d.abs() / BOUND_LIMIT - 1.0).clamp(0.0, 3.0);
                self.vx += dx * ACCELERATION * ratio * limit(dx) * 0.3;
                self.vy += dy * ACCELERATION * ratio * limit(dy) * 0.3;
            }
        }
        Some(Point::new(self.vx, self.vy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulls_a_near_player_towards_the_centre() {
        let mut camera = Camera::default();
        // 60 px off: ratio 1.6, so 60 * 0.3 * 1.6.
        let shift = camera.run(Point::new(260.0, 240.0)).unwrap();
        assert!((shift.x - 28.8).abs() < 1e-9);
        assert_eq!(shift.y, 0.0);
        // The next tick keeps half the momentum: 14.4 + 31.2 * 0.3 * 1.312.
        let shift = camera.run(Point::new(288.8, 240.0)).unwrap();
        assert!((shift.x - (14.4 + 31.2 * 0.3 * 1.312)).abs() < 1e-9);
    }

    #[test]
    fn far_players_get_the_out_of_bounds_push() {
        let mut camera = Camera::default();
        // 160 px off: ratio 2.6, limit 1.
        let shift = camera.run(Point::new(480.0, 240.0)).unwrap();
        assert!((shift.x + 160.0 * 0.3 * 2.6 * 1.3).abs() < 1e-9);
    }

    #[test]
    fn delay_freezes_then_eases_in() {
        let mut camera = Camera {
            vx: 8.0,
            ..Camera::default()
        };
        camera.delay(1, 2, 0.5);
        assert_eq!(camera.vx, 4.0);
        let far = Point::new(300.0, 240.0);
        assert_eq!(camera.run(far), None);
        // 4 * 0.5 + 20 * 0.3 * 1/2, then half of that plus the full 6.
        assert_eq!(camera.run(far).unwrap().x, 5.0);
        assert_eq!(camera.run(far).unwrap().x, 8.5);
    }
}
