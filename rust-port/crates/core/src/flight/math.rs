//! Flash conventions shared by the flight modules.

use serde::{Deserialize, Serialize};

/// `rads`: degrees to radians.
pub const RADS: f64 = std::f64::consts::PI / 180.0;

/// A point on the 640x480 stage, y down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: Point) -> f64 {
        length(self.x - other.x, self.y - other.y)
    }
}

/// `Math.sqrt(x * x + y * y)`. Not `f64::hypot`: that rounds differently, and a speed of exactly 49
/// would be reported as 49.1.
pub fn length(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// What reading `_rotation` back gives: Flash keeps it within half a turn.
pub fn wrap_degrees(degrees: f64) -> f64 {
    if degrees > -180.0 && degrees <= 180.0 {
        return degrees;
    }
    let wrapped = (degrees + 180.0).rem_euclid(360.0) - 180.0;
    if wrapped == -180.0 { 180.0 } else { wrapped }
}

/// The timeline frame that `gotoAndStop(frame)` ends up on.
pub fn clip_frame(frame: f64, last: u32) -> u32 {
    if frame.is_nan() {
        1
    } else {
        frame.clamp(1.0, f64::from(last)) as u32
    }
}

/// `Math.ceil(value * 10) / 10`, used by every reported stat.
pub fn ceil_tenth(value: f64) -> f64 {
    (value * 10.0).ceil() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_wraps_like_a_movie_clip() {
        assert_eq!(wrap_degrees(180.0), 180.0);
        assert_eq!(wrap_degrees(-180.0), 180.0);
        assert_eq!(wrap_degrees(190.0), -170.0);
        assert_eq!(wrap_degrees(-190.0), 170.0);
        assert_eq!(wrap_degrees(-725.0), -5.0);
    }
}
