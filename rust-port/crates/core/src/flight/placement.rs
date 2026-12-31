//! Sizes that only existed as drawings: the player's hit area, the sleighs and the obstacles.
//!
//! Proportions come from the art pack. Absolute sizes are chosen from the hints left in the code,
//! which are listed next to each value.

use super::math::{Point, RADS};
use super::ramp::Rect;

/// `player.hitspot._height`. Landing upside down shifts the player by this much (L5128).
pub const HITSPOT_HEIGHT: f64 = 30.0;
/// Distance from the player's origin to the belly.
pub const BELLY: f64 = 5.0;
/// Length of the lying body, centred on the origin. The body art (`players/*.png`) is upright and
/// fits in this length and [`HITSPOT_HEIGHT`] once turned by 90 degrees, head towards +x.
pub const BODY_LENGTH: f64 = 44.0;
/// The visible snow lies this far below `ground1._y`: a player at rest has its origin 7 px below
/// it (`GROUND_COLLISION_ADJUST`) and its belly [`BELLY`] px further down.
pub const GROUND_SURFACE_OFFSET: f64 = 12.0;
/// Suggested length of a sleigh, centred on its origin.
pub const SLEIGH_LENGTH: f64 = 56.0;

/// `sleigh.tracer._y` per sleigh: distance from the player's origin to the sliding surface. Draw a
/// sleigh so that its runners are this far below its origin.
pub const SLEIGH_BOTTOM: [f64; 10] = [5.0, 9.0, 9.0, 14.0, 15.0, 20.0, 20.0, 20.0, 15.0, 20.0];

/// `player.hitspot` on a given frame, in the player's own unrotated coordinates.
///
/// `runStatsReturn` picks frame `1 + speed` out of 400 (L7747), so the area grows with speed. It
/// has to cover the distance of one tick or fast players would pass through a snowman, so it is
/// drawn out backwards by one pixel per frame.
pub fn hitspot(frame: u32) -> Rect {
    let trail = f64::from(frame.clamp(1, 400) - 1);
    Rect {
        x: -BODY_LENGTH / 2.0 - trail,
        y: BELLY - HITSPOT_HEIGHT,
        width: BODY_LENGTH + trail,
        height: HITSPOT_HEIGHT,
    }
}

/// Corners of the hit area on stage.
pub fn hitspot_on_stage(player: Point, rotation: f64, frame: u32) -> [Point; 4] {
    let area = hitspot(frame);
    let (sin, cos) = (rotation * RADS).sin_cos();
    let place =
        |x: f64, y: f64| Point::new(player.x + x * cos - y * sin, player.y + x * sin + y * cos);
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    [
        place(area.x, area.y),
        place(right, area.y),
        place(right, bottom),
        place(area.x, bottom),
    ]
}

/// `player._width`: width of the rotated hit area.
pub fn player_width(rotation: f64, frame: u32) -> f64 {
    let corners = hitspot_on_stage(Point::default(), rotation, frame);
    let xs = corners.map(|corner| corner.x);
    xs.iter().fold(f64::MIN, |a, &b| a.max(b)) - xs.iter().fold(f64::MAX, |a, &b| a.min(b))
}

/// Size and outline of one obstacle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstacleShape {
    /// File in `assets/art/obstacles` for the intact obstacle.
    pub art: &'static str,
    /// Bounds of the art in the 1024x1024 picture.
    pub art_bounds: Rect,
    /// Where those bounds go on stage, relative to the obstacle's position on the ground line.
    pub bounds: Rect,
    /// Outline as (height, left, right), each from 0 to 1 within the bounds, top to bottom.
    outline: &'static [(f64, f64, f64)],
    /// Rows of the outline that make up `hitspot1`; for the snowman the hat is left out.
    body_from: usize,
}

const fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// The five obstacles, Snowman to The Wall.
///
/// - Snowman: carrot and hat fly off 30 and 40 px above ground (L6509), its indicator aims at 55.
/// - Snowpile: the indicator aims at 100.
/// - Snow Hill: the snow cap starts 290 px up (L6348), at 62 % of the art's height.
/// - Iceberg: debris spreads 400 px to each side (L6608), the indicator aims at 400, half of what
///   is above ground level. The rest is under water.
/// - The Wall: the indicator aims at 1500, again taken as half, and the tinted lower 38 % of the
///   art is under water. 1500 px past its middle counts as having flown over it (L5012).
pub const OBSTACLES: [ObstacleShape; 5] = [
    ObstacleShape {
        art: "snowman",
        art_bounds: rect(250.0, 96.0, 523.0, 832.0),
        bounds: rect(-15.0, -36.0, 30.0, 48.0),
        outline: &[
            (0.0, 0.289, 0.423),
            (0.08, 0.233, 0.769),
            (0.17, 0.189, 0.924),
            (0.2, 0.199, 0.994),
            (0.24, 0.178, 0.799),
            (0.33, 0.27, 0.738),
            (0.42, 0.207, 0.797),
            (0.52, 0.157, 0.855),
            (0.6, 0.18, 0.828),
            (0.68, 0.117, 0.83),
            (0.8, 0.021, 0.948),
            (0.92, 0.071, 0.945),
            (1.0, 0.2, 0.8),
        ],
        body_from: 4,
    },
    ObstacleShape {
        art: "snowpile",
        art_bounds: rect(96.0, 281.0, 831.0, 460.0),
        bounds: rect(-135.0, -138.0, 271.0, 150.0),
        outline: &[
            (0.0, 0.355, 0.41),
            (0.03, 0.325, 0.491),
            (0.1, 0.272, 0.576),
            (0.2, 0.243, 0.694),
            (0.3, 0.219, 0.787),
            (0.4, 0.196, 0.823),
            (0.5, 0.171, 0.846),
            (0.6, 0.147, 0.857),
            (0.7, 0.122, 0.875),
            (0.8, 0.046, 0.912),
            (0.9, 0.013, 0.969),
            (1.0, 0.0, 1.0),
        ],
        body_from: 0,
    },
    ObstacleShape {
        art: "snow-hill",
        art_bounds: rect(96.0, 191.0, 832.0, 642.0),
        bounds: rect(-303.0, -456.0, 606.0, 468.0),
        outline: &[
            (0.0, 0.458, 0.468),
            (0.03, 0.435, 0.493),
            (0.1, 0.401, 0.605),
            (0.2, 0.347, 0.653),
            (0.3, 0.276, 0.724),
            (0.4, 0.228, 0.778),
            (0.5, 0.188, 0.832),
            (0.6, 0.148, 0.865),
            (0.7, 0.117, 0.894),
            (0.8, 0.077, 0.938),
            (0.9, 0.034, 0.969),
            (1.0, 0.0, 1.0),
        ],
        body_from: 0,
    },
    ObstacleShape {
        art: "iceberg",
        art_bounds: rect(172.0, 96.0, 680.0, 832.0),
        bounds: rect(-400.0, -800.0, 800.0, 979.0),
        outline: &[
            (0.0, 0.488, 0.51),
            (0.03, 0.412, 0.6),
            (0.1, 0.307, 0.666),
            (0.2, 0.225, 0.76),
            (0.3, 0.122, 0.831),
            (0.4, 0.054, 0.882),
            (0.5, 0.015, 0.938),
            (0.6, 0.01, 0.976),
            (0.7, 0.003, 0.993),
            (0.8, 0.031, 0.999),
            (0.9, 0.085, 0.969),
            (1.0, 0.321, 0.446),
        ],
        body_from: 0,
    },
    ObstacleShape {
        art: "the-wall",
        art_bounds: rect(275.0, 96.0, 473.0, 832.0),
        bounds: rect(-1376.0, -3000.0, 2752.0, 4840.0),
        outline: &[
            (0.0, 0.395, 0.412),
            (0.03, 0.323, 0.516),
            (0.1, 0.268, 0.569),
            (0.2, 0.22, 0.698),
            (0.3, 0.171, 0.708),
            (0.4, 0.163, 0.738),
            (0.5, 0.127, 0.789),
            (0.6, 0.135, 0.841),
            (0.7, 0.091, 0.886),
            (0.8, 0.04, 0.979),
            (0.9, 0.002, 0.97),
            (1.0, 0.268, 0.882),
        ],
        body_from: 0,
    },
];

impl ObstacleShape {
    /// Pixels per art pixel for the other pictures of the same obstacle, so that a base or a
    /// boulder keeps its size when the picture changes.
    pub fn art_scale(&self) -> f64 {
        self.bounds.width / self.art_bounds.width
    }

    /// `getX` (L6742): how far the obstacle reaches to the left and right of its position at stage
    /// height `y`. `None` above and below it.
    pub fn reach(&self, position: Point, y: f64) -> Option<(f64, f64)> {
        let t = (y - position.y - self.bounds.y) / self.bounds.height;
        let row = self
            .outline
            .windows(2)
            .find(|pair| pair[0].0 <= t && t <= pair[1].0)?;
        let mix = (t - row[0].0) / (row[1].0 - row[0].0);
        let left = row[0].1 + (row[1].1 - row[0].1) * mix;
        let right = row[0].2 + (row[1].2 - row[0].2) * mix;
        Some((
            -(self.bounds.x + left * self.bounds.width),
            self.bounds.x + right * self.bounds.width,
        ))
    }

    /// `checkForCollision(player.hitspot, hitspot1)`
    pub fn hits_body(&self, position: Point, area: &[Point; 4]) -> bool {
        polygons_touch(
            &self.polygon(position, &self.outline[self.body_from..]),
            area,
        )
    }

    /// `checkForCollision(player.hitspot, hitspot2)`: the snowman's hat.
    pub fn hits_hat(&self, position: Point, area: &[Point; 4]) -> bool {
        self.body_from > 0
            && polygons_touch(
                &self.polygon(position, &self.outline[..=self.body_from]),
                area,
            )
    }

    fn polygon(&self, position: Point, rows: &[(f64, f64, f64)]) -> Vec<Point> {
        let place = |x: f64, y: f64| {
            Point::new(
                position.x + self.bounds.x + x * self.bounds.width,
                position.y + self.bounds.y + y * self.bounds.height,
            )
        };
        let left = rows.iter().map(|&(y, left, _)| place(left, y));
        let right = rows.iter().rev().map(|&(y, _, right)| place(right, y));
        left.chain(right).collect()
    }
}

fn polygons_touch(a: &[Point], b: &[Point]) -> bool {
    let bounds = |points: &[Point]| {
        points.iter().fold(
            (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
            |(x0, y0, x1, y1), p| (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)),
        )
    };
    let (a0, a1, a2, a3) = bounds(a);
    let (b0, b1, b2, b3) = bounds(b);
    if a2 < b0 || b2 < a0 || a3 < b1 || b3 < a1 {
        return false;
    }
    contains(a, b[0])
        || contains(b, a[0])
        || edges(a).any(|(p, q)| edges(b).any(|(r, s)| segments_cross(p, q, r, s)))
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()]))
}

fn contains(polygon: &[Point], p: Point) -> bool {
    edges(polygon)
        .filter(|(a, b)| {
            (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
        })
        .count()
        % 2
        == 1
}

fn segments_cross(p: Point, q: Point, r: Point, s: Point) -> bool {
    let side = |a: Point, b: Point, c: Point| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    // For segments on one line every side is 0; only their extent tells whether they meet.
    let overlap = |a: f64, b: f64, c: f64, d: f64| a.min(b) <= c.max(d) && c.min(d) <= a.max(b);
    overlap(p.x, q.x, r.x, s.x)
        && overlap(p.y, q.y, r.y, s.y)
        && side(p, q, r) * side(p, q, s) <= 0.0
        && side(r, s, p) * side(r, s, q) <= 0.0
}
