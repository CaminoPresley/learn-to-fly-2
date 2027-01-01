//! Shape and placement of the ramp.
//!
//! The collision shapes (`hotspot`) were drawn in Flash and are not in the source release, so this
//! is a reconstruction from the art pack and the offsets in the code:
//!
//! - The ramp is three pieces of snow: the *fall* (top platform, curving down until it is
//!   vertical), the *slope* (a quarter curve from vertical to flat, one per ramp frame) and the
//!   *lip*. Between fall and slope lies a vertical wall as long as `test_upg_length`. In
//!   `assets/art/ramps/length-NN.png` fall and lip have one fixed size, which gives every picture's
//!   scale relative to the first, and with it the size of each slope.
//! - Absolute scale: `debug_ramp_height` (L5805) raises the ramp by `5 * level^2` px. Measured in
//!   units of one pixel of `length-01.png`, the ten slopes deepen by 0.667 units per such pixel. At
//!   1.5 px per unit the flat therefore stays 166 to 193 px above ground for every frame, which must
//!   be what the term is for. Two other numbers agree: the top of the ramp then sits at stage
//!   y = 208 (the camera aims at 240), and the slide meter's window of `700 + 30 * level^2` px
//!   (L7436) opens just as the player goes over the edge of the shortest ramp.
//! - The outlines follow quarter ellipses closely; the lip is a parabola that ends at the takeoff
//!   angle. It follows the stock lip art within 9 px and the two extreme ones within 18 px.

use super::config::RampConfig;
use super::math::{Point, RADS};
use serde::{Deserialize, Serialize};

/// Stage pixels per pixel of `length-01.png`.
pub const PX_PER_UNIT: f64 = 1.5;

/// `ramp._x` at the start of a run.
pub const RAMP_START_X: f64 = 380.0;

/// Width and height of the curve at the end of the top platform.
const FALL_CURVE: (f64, f64) = (300.0, 172.0);
/// Where the visible platform begins, left of the wall.
const FALL_WIDTH: f64 = 638.0;
/// `hotspot1.startTarget`: distance from the wall to the player's first position.
const START_FROM_WALL: f64 = 260.0;

const LIP_WIDTH: f64 = 320.0;

/// Width and depth of the slope for ramp frames 1 to 10.
const SLOPES: [(f64, f64); 10] = [
    (286.0, 162.0),
    (360.0, 187.0),
    (454.0, 219.0),
    (562.0, 258.0),
    (711.0, 309.0),
    (874.0, 364.0),
    (1054.0, 427.0),
    (1255.0, 493.0),
    (1480.0, 574.0),
    (1728.0, 657.0),
];

/// Scale of each `length-NN.png` relative to the first.
const ART_SCALE: [f64; 10] = [
    1.0, 0.944, 0.881, 0.819, 0.746, 0.680, 0.619, 0.563, 0.511, 0.464,
];
/// Top edge of the visible art in each `length-NN.png`; the left edge is always 96.
const ART_TOP: [f64; 10] = [
    342.0, 350.0, 352.0, 346.0, 355.0, 359.0, 365.0, 361.0, 361.0, 358.0,
];
const ART_BOTTOM: [f64; 10] = [
    682.0, 673.0, 671.0, 677.0, 668.0, 664.0, 658.0, 661.0, 662.0, 665.0,
];
const ART_LEFT: f64 = 96.0;
const ART_RIGHT: f64 = 928.0;
/// Wall and joint of the two snow pieces in units of `length-01.png`, from the art's top left.
const ART_WALL: f64 = 428.0;
const ART_JOINT: f64 = 120.0;

/// Axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A piece of a 1024x1024 picture and where it goes, relative to the ramp's origin.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtPiece {
    /// Pixels of the source picture.
    pub source: Rect,
    /// Stage pixels, relative to [`super::Flight::ramp`].
    pub target: Rect,
}

/// The surface the sleigh slides on. All coordinates are relative to the ramp's origin, which is
/// where the vertical wall meets the slope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RampProfile {
    /// `ramp._currentframe`, 1 to 10. Also the number in `length-NN.png`.
    pub frame: usize,
    /// `ramp_fall._y`: negative; the wall spans from here to 0.
    pub wall_top: f64,
    pub slope_width: f64,
    pub slope_depth: f64,
    /// `RAMP_JUMP_ANGLE`
    pub jump_angle: f64,
}

impl RampProfile {
    pub fn new(config: &RampConfig) -> Self {
        // Level 0 shares frame 1 with level 1 (L4514).
        let frame = (config.length_level as usize).clamp(1, SLOPES.len());
        let (slope_width, slope_depth) = SLOPES[frame - 1];
        Self {
            frame,
            wall_top: config.length,
            slope_width,
            slope_depth,
            jump_angle: config.jump_angle,
        }
    }

    /// `ramp._y` at the start of a run (L4513): keeps the top of the wall at y = 380.
    pub fn start_y(&self) -> f64 {
        380.0 - self.wall_top
    }

    /// `hotspot3._x + hotspot3._width`: distance is measured from here.
    pub fn end_x(&self) -> f64 {
        self.slope_width + LIP_WIDTH
    }

    /// Left edge of the lip piece (`hotspot3._x`).
    pub fn lip_x(&self) -> f64 {
        self.slope_width
    }

    /// `meterTarget`: tip of the lip, where the ramp throws the player.
    pub fn target(&self) -> Point {
        let x = self.end_x();
        Point::new(x, self.surface(x))
    }

    /// `startTarget`, on the surface.
    pub fn start(&self) -> Point {
        Point::new(-START_FROM_WALL, self.surface(-START_FROM_WALL))
    }

    /// Left end of the visible platform.
    pub fn left_x(&self) -> f64 {
        -FALL_WIDTH
    }

    /// Height of the surface at `x`, as the pixel test in `checkForTop` (L6087) would find it.
    /// Right of the wall this is the slope, so looking ahead over the edge gives a steep angle.
    pub fn surface(&self, x: f64) -> f64 {
        if x < 0.0 {
            let (width, height) = FALL_CURVE;
            let along = ((x + width) / width).max(0.0);
            return self.wall_top - height * (1.0 - along * along).max(0.0).sqrt();
        }
        let left = (1.0 - x / self.slope_width).max(0.0);
        let slope = self.slope_depth * (1.0 - left * left).max(0.0).sqrt();
        let length = self.lip_bend();
        let bend = (x - self.end_x() + length).clamp(0.0, length);
        slope + bend * bend / (2.0 * length) * (self.jump_angle * RADS).tan()
    }

    /// Horizontal length of the lip's bend; the rest of the lip is flat.
    fn lip_bend(&self) -> f64 {
        190.0 + (self.jump_angle.abs() - 40.0).max(0.0) * 5.0 / 3.0
    }

    /// The whole outline from the platform's left end to the tip of the lip, wall included. Build
    /// the drawn ramp from this and it lines up by definition.
    pub fn outline(&self) -> Vec<Point> {
        const STEPS: u32 = 24;
        // Evenly spaced x would leave long straight pieces where the curves get steep.
        let quarter = |i: u32| 90.0 * RADS * f64::from(i) / f64::from(STEPS);
        let mut points = vec![Point::new(-FALL_WIDTH, self.surface(-FALL_WIDTH))];
        points.extend((0..=STEPS).map(|i| {
            let (sin, cos) = quarter(i).sin_cos();
            let (width, height) = FALL_CURVE;
            Point::new(-width * (1.0 - sin), self.wall_top - height * cos)
        }));
        let slope = (0..STEPS).map(|i| self.slope_width * (1.0 - quarter(i).cos()));
        let lip = (0..=STEPS).map(|i| self.lip_x() + LIP_WIDTH * f64::from(i) / f64::from(STEPS));
        points.extend(slope.chain(lip).map(|x| Point::new(x, self.surface(x))));
        points
    }

    /// The top platform in `length-NN.png`. Goes to `wall_top`, so it moves up as the wall grows.
    pub fn fall_art(&self) -> ArtPiece {
        let scale = ART_SCALE[self.frame - 1];
        // A few units past the joint, so that the icicles are not cut off.
        let (width, height) = (ART_WALL + 4.0, ART_JOINT + 4.0);
        ArtPiece {
            source: Rect {
                x: ART_LEFT,
                y: ART_TOP[self.frame - 1],
                width: width * scale,
                height: height * scale,
            },
            target: Rect {
                x: -ART_WALL * PX_PER_UNIT,
                y: self.wall_top - ART_JOINT * PX_PER_UNIT,
                width: width * PX_PER_UNIT,
                height: height * PX_PER_UNIT,
            },
        }
    }

    /// The slope in `length-NN.png`, including the stock lip. With another takeoff angle stop at
    /// [`Self::lip_x`] and draw the lip from [`Self::outline`] or with
    /// [`Self::lip_art`].
    pub fn slope_art(&self) -> ArtPiece {
        let index = self.frame - 1;
        let scale = ART_SCALE[index];
        let (left, top) = (ART_WALL - 34.0, ART_JOINT - 14.0);
        let x = ART_LEFT + left * scale;
        let y = ART_TOP[index] + top * scale;
        let (width, height) = (ART_RIGHT - x, ART_BOTTOM[index] - y);
        ArtPiece {
            source: Rect {
                x,
                y,
                width,
                height,
            },
            target: Rect {
                x: (left - ART_WALL) * PX_PER_UNIT,
                y: (top - ART_JOINT) * PX_PER_UNIT,
                width: width / scale * PX_PER_UNIT,
                height: height / scale * PX_PER_UNIT,
            },
        }
    }

    /// One of the three pictures in `assets/art/ramp-lips`, which exist for the stock lip, the
    /// steepest one (-58 degrees) and the lowest one (40 degrees).
    pub fn lip_art(&self, lip: LipArt) -> ArtPiece {
        // Art bounds in the picture, and the surface height at the piece's left end.
        let (top, bottom, surface) = match lip {
            LipArt::Default => (317.0, 706.0, 503.0),
            LipArt::Up => (161.0, 862.0, 584.0),
            LipArt::Down => (211.0, 812.0, 221.0),
        };
        let scale = LIP_WIDTH / (ART_RIGHT - ART_LEFT);
        ArtPiece {
            source: Rect {
                x: ART_LEFT,
                y: top,
                width: ART_RIGHT - ART_LEFT,
                height: bottom - top,
            },
            target: Rect {
                x: self.lip_x(),
                y: self.slope_depth - (surface - top) * scale,
                width: LIP_WIDTH,
                height: (bottom - top) * scale,
            },
        }
    }
}

/// The pictures in `assets/art/ramp-lips`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LipArt {
    Default,
    Up,
    Down,
}

/// `debug_ramp_height` (L5805): ground level below the ramp's origin.
pub fn ground_below_ramp(config: &RampConfig) -> f64 {
    let level = f64::from(config.length_level);
    config.height + level * level * 5.0
}
