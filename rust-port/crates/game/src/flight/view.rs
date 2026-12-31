//! A moment between two ticks of the core.
use game_core::flight::{Flight, Point};

use crate::kit::prelude::*;

pub fn vec(point: Point) -> Vec2 {
    Vec2::new(point.x as f32, point.y as f32)
}

pub fn mix(from: f64, to: f64, t: f32) -> f32 {
    (from + (to - from) * f64::from(t)) as f32
}

/// Between two angles in degrees, the short way round.
pub fn mix_degrees(from: f64, to: f64, t: f32) -> f32 {
    let turn = (to - from + 180.0).rem_euclid(360.0) - 180.0;
    (from + turn * f64::from(t)) as f32
}

/// 0 to 1 while `time` runs from 0 to `length`, fast at first.
pub fn ease(time: f32, length: f32) -> f32 {
    1.0 - (1.0 - (time / length).clamp(0.0, 1.0)).powi(3)
}

/// `t` is 0 at the tick before `now` and 1 at `now`.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub prev: &'a Flight,
    pub now: &'a Flight,
    pub t: f32,
}

impl View<'_> {
    /// How far the camera moved the stage between the two ticks. The ramp stands still, so it shows.
    pub fn shift(&self) -> Vec2 {
        vec(self.now.ramp()) - vec(self.prev.ramp())
    }

    /// Where something that stands still is now. Unlike two mixed positions this also works for
    /// scenery that the core has just moved to the other side of the screen.
    pub fn still(&self, place: Point) -> Vec2 {
        vec(place) - self.shift() * (1.0 - self.t)
    }

    /// Ticks since the flight began.
    pub fn time(&self) -> f32 {
        self.now.ticks() as f32 - 1.0 + self.t
    }

    /// The time an animation of the core has been running, from its age in ticks.
    pub fn age(&self, ticks: u32) -> f32 {
        (ticks as f32 - 1.0 + self.t).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_take_the_short_way() {
        assert_eq!(mix_degrees(170.0, -170.0, 0.5), 180.0);
        assert_eq!(mix_degrees(-10.0, 20.0, 0.5), 5.0);
    }
}
