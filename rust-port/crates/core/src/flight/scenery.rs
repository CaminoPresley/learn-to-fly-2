//! Ground, sea, clouds and sky (layers "Landscape", "Clouds" and "Sky").

use super::config::GameMode;
use super::math::{Point, clip_frame};
use super::rng::Rng;
use serde::{Deserialize, Serialize};

/// `FOOT_RATIO`: pixels per foot.
pub const FOOT: f64 = 60.0;
/// Number of different ground tiles; [`Tile::variant`] is 1 to this.
pub const GROUND_VARIANTS: u32 = 47;
/// Width of a ground tile in both layers. Tiles are placed 500 px apart (L5828).
pub const GROUND_TILE_WIDTH: f64 = 500.0;
pub const SEA_TILE_WIDTH: f64 = 800.0;
/// Width of the piece that ends the land. It was only drawn, so the size is a choice.
pub const GROUND_END_WIDTH: f64 = 250.0;
const GROUND_BEHIND_SPEED: f64 = 0.25;
const GROUND_BEHIND_SETBACK: f64 = 240.0;
const MAX_LOOPS: u32 = 3;
const SEA_Y_OFFSET: f64 = 60.0;

const CLOUD_COUNT: usize = 3;
const CLOUD_BUFFER: f64 = 50.0;
const CLOUD_ABOVE_BUFFER: f64 = 500.0;
const CLOUD_BLUR_SPEED: f64 = 250.0;
const CLOUD_WIND: f64 = -2.0;
/// Size of the four cloud drawings at 100 %; not in the source, so these are the sizes to draw.
pub const CLOUD_SIZES: [(f64, f64); 4] =
    [(300.0, 110.0), (240.0, 90.0), (340.0, 120.0), (200.0, 80.0)];

const MAX_ALTITUDE: f64 = 1000.0;
/// Half of `shade._width`: the sky's haze repeats after this many pixels.
pub const SKY_SHADE_PERIOD: f64 = 640.0;

/// A repeating piece of ground or sea. `x` is its left edge, `y` its nominal surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub x: f64,
    pub y: f64,
    /// `_currentframe`, from 1.
    pub variant: u32,
}

/// `x` and `y` are the centre. `scale` and `alpha` are 1 for 100 %.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cloud {
    pub x: f64,
    pub y: f64,
    vx: f64,
    pub scale: f64,
    pub alpha: f64,
    /// Drawing, 1 to 4.
    pub variant: u32,
    /// Motion blur, 1 (sharp) to 400.
    pub blur: u32,
    camera_factor: f64,
}

impl Cloud {
    pub fn size(&self) -> (f64, f64) {
        let (width, height) = CLOUD_SIZES[self.variant.clamp(1, 4) as usize - 1];
        (width * self.scale, height * self.scale)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scenery {
    /// `ground_over_holder`: the ground the player lands on.
    pub ground: [Tile; 4],
    /// `ground_over_holder.ground_end`
    pub ground_end: Tile,
    /// `ground_holder`: hills behind it, at a quarter of the speed.
    pub ground_behind: [Tile; 4],
    pub ground_behind_end: Tile,
    pub sea: [Tile; 3],
    /// Behind the player.
    pub clouds: [Cloud; CLOUD_COUNT],
    /// One large, faint cloud in front of everything.
    pub cloud_above: Cloud,
    /// Sky gradient, 1 (ground level) to 400 (1,000 ft and up).
    pub sky_frame: u32,
    /// Offset of the sky's haze, 0 to [`SKY_SHADE_PERIOD`].
    pub sky_shade_x: f64,
    sea_distance: f64,
}

fn ground_variant(rng: &mut Rng) -> u32 {
    (rng.random() * f64::from(GROUND_VARIANTS)).ceil().max(1.0) as u32
}

fn cloud_variant(rng: &mut Rng) -> u32 {
    (rng.random() * 4.0 - 0.01).ceil().clamp(1.0, 4.0) as u32
}

fn wind(rng: &mut Rng) -> f64 {
    // `Math.random(skyCloudWind/2)` ignores its argument.
    CLOUD_WIND - rng.random()
}

fn rightmost(tiles: &[Tile]) -> f64 {
    tiles.iter().fold(-100_000.0, |x, tile| tile.x.max(x))
}

fn leftmost(tiles: &[Tile]) -> f64 {
    tiles.iter().fold(100_000.0, |x, tile| tile.x.min(x))
}

/// Which way a cloud left the screen.
#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
    Up,
    Down,
}

fn left_screen(cloud: &Cloud, buffer: f64) -> Option<Side> {
    let (width, height) = cloud.size();
    if cloud.x + width / 2.0 + buffer <= 0.0 {
        Some(Side::Left)
    } else if cloud.x - width / 2.0 - buffer >= 640.0 {
        Some(Side::Right)
    } else if cloud.y + height / 2.0 + buffer <= 0.0 {
        Some(Side::Up)
    } else if cloud.y - height / 2.0 - buffer >= 480.0 {
        Some(Side::Down)
    } else {
        None
    }
}

impl Scenery {
    /// `setupGround` and `resetClouds`.
    pub fn new(mode: GameMode, ground_y: f64, rng: &mut Rng) -> Self {
        let tile = |i: usize, width: f64, y: f64, variant: u32| Tile {
            x: i as f64 * width,
            y,
            variant,
        };
        let mut ground = [Tile::default(); 4];
        let mut ground_behind = [Tile::default(); 4];
        for i in 0..4 {
            ground_behind[i] = tile(i, 500.0, ground_y, ground_variant(rng));
            ground[i] = tile(i, 500.0, ground_y, ground_variant(rng));
        }
        let mut sea = [Tile::default(); 3];
        for (i, slot) in sea.iter_mut().enumerate() {
            *slot = tile(i, SEA_TILE_WIDTH, ground_y + SEA_Y_OFFSET, 1);
        }
        let mut clouds = [Cloud::default(); CLOUD_COUNT];
        for cloud in &mut clouds {
            let scale = 1.25 - rng.random() * 0.9;
            *cloud = Cloud {
                x: rng.random() * 840.0 - 100.0,
                y: rng.random() * 680.0 - 100.0,
                vx: wind(rng),
                scale,
                alpha: scale.min(1.0),
                variant: cloud_variant(rng),
                blur: 1,
                camera_factor: scale,
            };
        }
        let scale = 2.5 - rng.random() * 0.9;
        let cloud_above = Cloud {
            x: rng.random() * 1040.0 - 200.0,
            y: rng.random() * 880.0 - 200.0,
            vx: wind(rng),
            scale,
            alpha: (scale - 1.4).min(1.0),
            variant: cloud_variant(rng),
            blur: 1,
            camera_factor: scale - 0.9,
        };
        // The loop above leaves `i` at 4 after the sea tiles (L5841), so the ends start there.
        let end = tile(3, 500.0, ground_y, 1);
        Self {
            ground,
            ground_end: end,
            ground_behind,
            ground_behind_end: end,
            sea,
            clouds,
            cloud_above,
            sky_frame: 1,
            sky_shade_x: 0.0,
            sea_distance: if mode == GameMode::Classic {
                500.0
            } else {
                1200.0
            },
        }
    }

    pub fn ground_y(&self) -> f64 {
        self.ground[0].y
    }

    pub fn sea_y(&self) -> f64 {
        self.sea[0].y
    }

    /// `checkAboveGround`
    pub fn above_ground(&self, player_x: f64) -> bool {
        player_x <= self.ground_end.x + GROUND_END_WIDTH
    }

    pub(super) fn shift(&mut self, by: Point) {
        let near = self
            .ground
            .iter_mut()
            .chain(self.sea.iter_mut())
            .chain([&mut self.ground_end]);
        for tile in near {
            tile.x += by.x;
            tile.y += by.y;
        }
        let behind = self
            .ground_behind
            .iter_mut()
            .chain([&mut self.ground_behind_end]);
        for tile in behind {
            tile.x += by.x * GROUND_BEHIND_SPEED;
            tile.y += by.y;
        }
        for cloud in self.clouds.iter_mut().chain([&mut self.cloud_above]) {
            cloud.x += by.x * cloud.camera_factor;
            cloud.y += by.y;
        }
    }

    /// `runGround`: parallax, then move tiles that left the screen to the other side.
    pub(super) fn run_ground(&mut self, altitude: f64, ramp_end_x: f64, rng: &mut Rng) {
        let behind_y = self.ground_y() - (altitude + 3.0) * 6.0;
        for tile in &mut self.ground_behind {
            tile.y = behind_y;
        }
        self.ground_behind_end.y = behind_y;

        let feet = |x: f64| ((ramp_end_x - x) / FOOT).abs();
        let mut count = 0;
        loop {
            let mut moved = false;
            for i in 0..4 {
                if self.ground_behind[i].x <= -1000.1 {
                    if feet(self.ground_behind[i].x) <= self.sea_distance - GROUND_BEHIND_SETBACK {
                        moved = true;
                        count += 1;
                        self.ground_behind[i].x =
                            rightmost(&self.ground_behind) + GROUND_TILE_WIDTH;
                        self.ground_behind[i].variant = ground_variant(rng);
                        self.ground_behind_end.x = self.ground_behind[i].x + GROUND_TILE_WIDTH;
                    }
                } else if self.ground_behind[i].x >= 1000.1 {
                    moved = true;
                    count += 1;
                    self.ground_behind[i].x = leftmost(&self.ground_behind) - GROUND_TILE_WIDTH;
                    self.ground_behind[i].variant = ground_variant(rng);
                }
                if self.ground[i].x <= -1000.1 {
                    if feet(self.ground[i].x) <= self.sea_distance {
                        moved = true;
                        count += 1;
                        self.ground[i].x = rightmost(&self.ground) + GROUND_TILE_WIDTH;
                        self.ground[i].variant = ground_variant(rng);
                        self.ground_end.x = self.ground[i].x + GROUND_TILE_WIDTH;
                    }
                } else if self.ground[i].x >= 1000.1 {
                    moved = true;
                    count += 1;
                    self.ground[i].x = leftmost(&self.ground) - GROUND_TILE_WIDTH;
                    self.ground[i].variant = ground_variant(rng);
                }
            }
            if count >= MAX_LOOPS || !moved {
                break;
            }
        }

        let mut count = 0;
        loop {
            let mut moved = false;
            for i in 0..3 {
                if self.sea[i].x <= -1000.1 {
                    moved = true;
                    count += 1;
                    self.sea[i].x = rightmost(&self.sea) + SEA_TILE_WIDTH;
                } else if self.sea[i].x >= 1000.1 {
                    moved = true;
                    count += 1;
                    self.sea[i].x = leftmost(&self.sea) - SEA_TILE_WIDTH;
                }
            }
            if count >= MAX_LOOPS || !moved {
                break;
            }
        }
    }

    /// The clouds' own `onEnterFrame`.
    pub(super) fn drift_clouds(&mut self) {
        for cloud in self.clouds.iter_mut().chain([&mut self.cloud_above]) {
            cloud.x += cloud.vx;
        }
    }

    /// `mirrorClouds`: bring clouds that left the screen back in on the other side.
    pub(super) fn mirror_clouds(&mut self, rng: &mut Rng) {
        let sea_y = self.sea_y();
        // "No clouds under the sea"
        let keep_above_sea = |cloud: &mut Cloud, rng: &mut Rng| {
            if cloud.y >= sea_y - 70.0 {
                cloud.y = sea_y - 700.0 - rng.random() * CLOUD_BUFFER - cloud.size().1 / 2.0;
            }
        };
        for cloud in &mut self.clouds {
            let Some(side) = left_screen(cloud, CLOUD_BUFFER) else {
                continue;
            };
            cloud.variant = cloud_variant(rng);
            cloud.scale = 1.25 - rng.random() * 0.9;
            cloud.alpha = cloud.scale.min(1.0);
            cloud.vx = wind(rng);
            cloud.camera_factor = cloud.scale;
            let (width, height) = cloud.size();
            (cloud.x, cloud.y) = match side {
                Side::Left => (
                    rng.random() * CLOUD_BUFFER + 640.0 + width / 2.0,
                    rng.random() * 680.0 - 100.0,
                ),
                Side::Right => (
                    -rng.random() * CLOUD_BUFFER - width / 2.0,
                    rng.random() * 680.0 - 100.0,
                ),
                Side::Up => (
                    rng.random() * 840.0 - 100.0,
                    rng.random() * CLOUD_BUFFER + 480.0 + height / 2.0,
                ),
                Side::Down => (
                    rng.random() * 840.0 - 100.0,
                    -rng.random() * CLOUD_BUFFER - height / 2.0,
                ),
            };
            keep_above_sea(cloud, rng);
        }

        let cloud = &mut self.cloud_above;
        if let Some(side) = left_screen(cloud, CLOUD_ABOVE_BUFFER) {
            // `resetCloudAbove` updates the camera factor of a clip that does not exist (L6891), so
            // this cloud keeps the one it started with.
            cloud.variant = cloud_variant(rng);
            cloud.scale = 2.5 - rng.random() * 0.9;
            cloud.alpha = (cloud.scale - 1.4).min(1.0);
            cloud.vx = wind(rng);
            let (width, height) = cloud.size();
            (cloud.x, cloud.y) = match side {
                Side::Left => (
                    rng.random() * CLOUD_BUFFER + 1040.0 + width / 2.0,
                    rng.random() * 880.0 - 200.0,
                ),
                Side::Right => (
                    -rng.random() * CLOUD_BUFFER - width / 2.0,
                    rng.random() * 880.0 - 200.0,
                ),
                Side::Up => (
                    rng.random() * 1040.0 - 200.0,
                    rng.random() * CLOUD_BUFFER + 880.0 + height / 2.0,
                ),
                Side::Down => (
                    rng.random() * 1040.0 - 200.0,
                    -rng.random() * CLOUD_BUFFER - height / 2.0,
                ),
            };
            keep_above_sea(cloud, rng);
        }
    }

    /// `blurClouds`
    pub(super) fn blur_clouds(&mut self, speed_x: f64) {
        let frame = |amount: f64| {
            clip_frame(
                (speed_x.abs() * amount / CLOUD_BLUR_SPEED * 399.0).ceil() + 1.0,
                400,
            )
        };
        for cloud in &mut self.clouds {
            cloud.blur = frame(cloud.scale);
        }
        self.cloud_above.blur = frame(3.1 - self.cloud_above.scale);
    }

    /// `runSky`
    pub(super) fn run_sky(&mut self, altitude: f64, camera_vx: f64) {
        self.sky_frame = clip_frame((altitude / MAX_ALTITUDE * 400.0).ceil(), 400);
        self.sky_shade_x += camera_vx * 0.2;
        if self.sky_shade_x <= 0.0 {
            self.sky_shade_x += SKY_SHADE_PERIOD;
        } else if self.sky_shade_x >= SKY_SHADE_PERIOD {
            self.sky_shade_x -= SKY_SHADE_PERIOD;
        }
    }
}
