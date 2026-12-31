//! Sky, clouds, ground, sea, ramp, obstacles and effects.
use game_core::flight::{
    Effect, EffectKind, Flight, ObstacleFrame, Point, Stage, effects::PILE_FRAMES,
    effects::PUFF_FRAMES, scenery::Cloud, scenery::Tile,
};

use super::{
    paint::Paint,
    view::{View, mix, mix_degrees, vec},
};
use crate::kit::{art::info, prelude::*};

/// z of everything outside, from back to front.
pub mod depth {
    pub const SKY: f32 = 0.0;
    pub const CLOUDS: f32 = 5.0;
    pub const HILLS: f32 = 10.0;
    pub const SEA: f32 = 15.0;
    pub const RAMP_BEHIND: f32 = 20.0;
    pub const PLAYER: f32 = 25.0;
    pub const RAMP: f32 = 30.0;
    /// In front of the player, who gets stuck in them.
    pub const OBSTACLES: f32 = 35.0;
    pub const WATER: f32 = 40.0;
    /// In front of the water: it hides what lies below the land.
    pub const GROUND: f32 = 45.0;
    pub const EFFECTS: f32 = 50.0;
    pub const CLOUD_ABOVE: f32 = 55.0;
    /// Falls "over the whole screen".
    pub const WALL_PIECES: f32 = 60.0;
}

/// The camera moves the hills at this share of its speed (`pushCam(ground_holder, 0.25)`).
const HILLS_SPEED: f32 = 0.25;
/// `depth.png` starts this far below sea level and is this tall on stage.
const DEPTH_TOP: f32 = 60.0;
const DEPTH_HEIGHT: f32 = 3000.0;
/// The first and last rows of `depth.png`.
const SHALLOWS: Srgba = Srgba::rgb(47.0 / 255.0, 127.0 / 255.0, 180.0 / 255.0);
const ABYSS: Srgba = Srgba::rgb(4.0 / 255.0, 19.0 / 255.0, 31.0 / 255.0);
/// How much the water hides of what floats in it: `surface-front.png`, and deeper down.
const FRONT_VEIL: f32 = 0.549;
const VEIL: f32 = 0.32;

/// `haze`: how far the haze has moved, see [`haze_step`].
pub fn paint(paint: &mut Paint, view: View, lip: &str, haze: f64) {
    sky(paint, view, haze);
    clouds(paint, view);
    hills(paint, view);
    sea(paint, view);
    ramp(paint, view, lip);
    obstacles(paint, view);
    ground(paint, view);
    effects(paint, view);
}

/// How far the haze moved between the two ticks. The core starts over after [`STAGE.x`](STAGE) pixels.
pub fn haze_step(view: View) -> f64 {
    let (from, to) = (
        view.prev.scenery().sky_shade_x,
        view.now.scenery().sky_shade_x,
    );
    (to - from + 320.0).rem_euclid(640.0) - 320.0
}

fn sky(paint: &mut Paint, view: View, haze: f64) {
    let scenery = view.now.scenery();
    paint.layer(depth::SKY);
    // One column of the table, stretched over the stage. The rest of the picture would lie left and
    // right of it.
    let column = scenery.sky_frame.clamp(1, 400) as f32 - 1.0;
    paint
        .picture("sky/altitude.png", Vec2::new(-column * STAGE.x, 0.0))
        .crop(Rect::new(column, 0.0, column + 1.0, STAGE.y))
        .size(Vec2::new(400.0 * STAGE.x, STAGE.y));

    let space = spaceness(view);
    if space > 0.0 {
        paint.picture("sky/stars.png", Vec2::ZERO).alpha(space);
    }

    // It is white: on a dark sky a trace of it is as visible as all of it on a bright one.
    let altitude = altitude(view);
    let thickness = (1.0 - altitude / 800.0).clamp(0.0, 1.0).powi(2);
    if thickness <= 0.0 {
        return;
    }
    // Every second copy is mirrored, so that the haze has no seams.
    let x = (haze - haze_step(view) * f64::from(1.0 - view.t)).rem_euclid(1280.0) as f32;
    for left in [x - 1280.0, x] {
        paint
            .picture("sky/shade.png", Vec2::new(left, 0.0))
            .alpha(thickness);
        paint
            .picture("sky/shade.png", Vec2::new(left + 1280.0, 0.0))
            .scale(Vec2::new(-1.0, 1.0))
            .alpha(thickness);
    }
}

/// In feet.
fn altitude(view: View) -> f32 {
    mix(
        view.prev.stats().altitude,
        view.now.stats().altitude,
        view.t,
    )
}

/// 0 where the sky is blue, 1 where it is black.
fn spaceness(view: View) -> f32 {
    ((altitude(view) - 500.0) / 500.0).clamp(0.0, 1.0)
}

fn clouds(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.scenery(), view.now.scenery());
    // The original has clouds at every height. On black they would be glaring, so they turn into
    // blue wisps.
    let space = spaceness(view);
    let light = Color::srgba(
        1.0 - 0.45 * space,
        1.0 - 0.3 * space,
        1.0,
        1.0 - 0.8 * space,
    );
    paint.layer(depth::CLOUDS);
    for (prev, now) in prev.clouds.iter().zip(&now.clouds) {
        cloud(paint, prev, now, view.t, light);
    }
    paint.layer(depth::CLOUD_ABOVE);
    cloud(paint, &prev.cloud_above, &now.cloud_above, view.t, light);
}

fn cloud(paint: &mut Paint, prev: &Cloud, now: &Cloud, t: f32, light: Color) {
    // A cloud that left the screen comes back as another one.
    let same = prev.scale == now.scale;
    let t = if same { t } else { 1.0 };
    let at = Vec2::new(mix(prev.x, now.x, t), mix(prev.y, now.y, t));
    paint
        .picture(format!("clouds/cloud-{}.png", now.variant.clamp(1, 4)), at)
        .frame((now.blur.saturating_sub(1) / 100).min(3) as usize)
        .scale(Vec2::splat(now.scale as f32))
        .tint(light.with_alpha(now.alpha.min(1.0) as f32 * light.alpha()));
}

/// The tiles of both ticks. During a fast flight those of one tick leave a gap at the screen's edge
/// for a frame, as they have already been moved ahead.
fn tiles(prev: &[Tile], now: &[Tile], shift: Vec2, t: f32) -> Vec<(Vec2, u32)> {
    let place = |tile: &Tile, by: Vec2| {
        let at = vec(Point::new(tile.x, tile.y)) + by;
        (at, tile.variant)
    };
    let mut all: Vec<_> = now
        .iter()
        .map(|tile| place(tile, -shift * (1.0 - t)))
        .collect();
    for tile in prev {
        let moved = place(tile, shift * t);
        if all.iter().all(|(at, _)| (at.x - moved.0.x).abs() > 1.0) {
            all.push(moved);
        }
    }
    all
}

/// Continues a tile down to the edge of the stage.
fn fill_below(paint: &mut Paint, name: &str, at: Vec2, width: f32) {
    let art = info(name);
    let top = at.y + art.size.y - art.anchor.y;
    if top < STAGE.y
        && let Some(color) = art.fill_below
    {
        // The overlap hides the seam.
        paint.fill(Rect::new(at.x, top - 1.0, at.x + width, STAGE.y), color);
    }
}

fn hills(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.scenery(), view.now.scenery());
    // Their height depends on the altitude, not on the camera.
    let rise = (now.ground_behind[0].y - prev.ground_behind[0].y) as f32;
    let shift = Vec2::new(view.shift().x * HILLS_SPEED, rise);
    paint.layer(depth::HILLS);
    for (at, variant) in tiles(&prev.ground_behind, &now.ground_behind, shift, view.t) {
        let name = format!("ground/back-{}.png", 1 + variant.saturating_sub(1) % 6);
        fill_below(paint, &name, at, 500.5);
        paint.picture(&name, at);
    }
    let end = &now.ground_behind_end;
    let at = vec(Point::new(end.x, end.y)) - shift * (1.0 - view.t);
    fill_below(paint, "ground/back-coast.png", at, 240.0);
    paint.picture("ground/back-coast.png", at);
}

fn sea(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.scenery(), view.now.scenery());
    let level = view.still(Point::new(0.0, now.sea_y())).y;
    if level > STAGE.y + 20.0 {
        return;
    }
    let wave = (view.time() / 6.0) as usize % 4;
    let depth = Rect::new(
        0.0,
        level + DEPTH_TOP,
        STAGE.x,
        level + DEPTH_TOP + DEPTH_HEIGHT,
    );
    let waves = tiles(&prev.sea, &now.sea, view.shift(), view.t);

    paint.layer(depth::SEA);
    let stage = Rect::from_corners(Vec2::ZERO, STAGE);
    let deepest = depth.max.y < STAGE.y;
    if deepest {
        paint.fill(stage, ABYSS.into());
    }
    paint.picture("sea/depth.png", depth.min).size(depth.size());
    for &(at, _) in &waves {
        paint.picture("sea/surface.png", at).frame(wave);
    }

    // The water in front has the colours of the water behind, so that only things in it show how
    // much it hides.
    paint.layer(depth::WATER);
    if deepest {
        let below = Rect::new(0.0, depth.max.y.max(0.0), STAGE.x, STAGE.y);
        paint.fill(below, ABYSS.with_alpha(VEIL).into());
    }
    if depth.min.y < STAGE.y {
        paint
            .picture("sea/depth.png", depth.min)
            .size(depth.size())
            .alpha(VEIL);
        for step in 0..12 {
            let veil = FRONT_VEIL + (VEIL - FRONT_VEIL) * (step as f32 + 0.5) / 12.0;
            let top = depth.min.y + 5.0 * step as f32;
            paint.fill(
                Rect::new(0.0, top, STAGE.x, top + 5.0),
                SHALLOWS
                    .with_alpha(1.0 - (1.0 - veil) / (1.0 - VEIL))
                    .into(),
            );
        }
    }
    for (at, _) in waves {
        paint.picture("sea/surface-front.png", at).frame(wave);
    }
    // Light from above, while the surface is near.
    let below = -level;
    let light = ((below + 60.0) / 160.0).min(1.0) * (1.0 - below / 1500.0);
    if light > 0.0 {
        paint.picture("sea/rays.png", Vec2::ZERO).alpha(light);
    }
}

fn ground(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.scenery(), view.now.scenery());
    let level = view.still(Point::new(0.0, now.ground_y())).y;
    if level > STAGE.y + 40.0 {
        return;
    }
    paint.layer(depth::GROUND);
    for (at, variant) in tiles(&prev.ground, &now.ground, view.shift(), view.t) {
        let name = format!(
            "ground/ground-{:02}.png",
            1 + variant.saturating_sub(1) % 10
        );
        fill_below(paint, &name, at, 500.5);
        paint.picture(&name, at);
    }
    let end = view.still(Point::new(now.ground_end.x, now.ground_end.y));
    let coast = info("ground/coast.png");
    paint.picture("ground/coast.png", end);
    let below = end + Vec2::Y * (coast.size.y - coast.anchor.y);
    let wall = Rect::new(
        below.x,
        below.y - 0.5,
        below.x + coast.size.x,
        below.y + 20_000.0,
    );
    paint.tiles("ground/coast-tile.png", below - Vec2::Y * 0.5, wall);
}

/// The picture of the take-off lip that comes closest to `RAMP_JUMP_ANGLE`.
pub fn lip_art(flight: &Flight) -> String {
    let wanted = flight.ramp_profile().jump_angle;
    let angle = |name: &str| info(name).value("/angle").and_then(|angle| angle.as_f64());
    std::iter::once(1)
        .chain((2..=102).step_by(2))
        .map(|frame| format!("ramps/lip-{frame:03}.png"))
        .min_by(|a, b| {
            let off = |name: &String| (angle(name).unwrap_or(f64::MAX) - wanted).abs();
            off(a).total_cmp(&off(b))
        })
        .unwrap_or_default()
}

/// The picture of the slope between the wall and the lip.
pub fn curve_art(flight: &Flight) -> String {
    format!("ramps/curve-{:02}.png", flight.ramp_profile().frame)
}

fn ramp(paint: &mut Paint, view: View, lip: &str) {
    let profile = view.now.ramp_profile();
    let origin = view.still(view.now.ramp());
    let left = origin.x + profile.left_x() as f32;
    let right = origin.x + profile.end_x() as f32 + 20.0;
    if right < 0.0 || left > STAGE.x {
        return;
    }
    let ground = view.still(Point::new(0.0, view.now.scenery().ground_y())).y + 20.0;
    let slab = info("ramps/slab.png");
    let top = origin.y + profile.wall_top as f32;
    let curve_name = curve_art(view.now);
    let curve = info(&curve_name);
    let number = |art: &art::ArtInfo, name: &str| {
        art.value(name)
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as f32
    };

    paint.layer(if view.now.stage() < Stage::Air {
        depth::RAMP
    } else {
        depth::RAMP_BEHIND
    });
    const ICE: &str = "ramps/ice-tile.png";
    let slab_bottom = top + number(slab, "/ice_bottom");
    let slab_right = origin.x + number(slab, "/ice_right");
    paint.tiles(
        ICE,
        origin,
        Rect::new(left, slab_bottom - 0.5, slab_right, ground),
    );
    let curve_bottom = origin.y + number(curve, "/ice_bottom");
    let curve_left = origin.x + number(curve, "/ice_left");
    let curve_right = origin.x + number(curve, "/ice_right");
    let below = Rect::new(curve_left, curve_bottom - 0.5, curve_right, ground);
    paint.tiles(ICE, origin, below);
    const EDGE: &str = "ramps/ice-edge.png";
    let edge = info(EDGE);
    let from = Vec2::new(curve_right - edge.size.x, below.min.y);
    paint.tiles(EDGE, from, Rect::new(from.x, from.y, curve_right, ground));

    paint.picture("ramps/slab.png", Vec2::new(origin.x, top));
    const CLIFF: &str = "ramps/cliff-snow.png";
    let cliff = info(CLIFF);
    let from = Vec2::new(origin.x - cliff.anchor.x, top);
    let face = Rect::new(from.x, top, from.x + cliff.size.x, origin.y);
    paint.tiles(CLIFF, from, face);
    paint.picture(&curve_name, origin);
    let lip_at = curve.point("/lip_at").unwrap_or_default();
    // Without the outline at its left end the snow runs through.
    let size = info(lip).size;
    paint
        .picture(lip, origin + lip_at)
        .crop(Rect::new(1.5, 0.0, size.x, size.y));
}

/// Files of the five obstacles, also in the order of `obstacle1` to `obstacle5`.
const OBSTACLES: [&str; 5] = ["snowman", "snowpile", "snow-hill", "iceberg", "the-wall"];

fn obstacles(paint: &mut Paint, view: View) {
    paint.layer(depth::OBSTACLES);
    for (index, (obstacle, name)) in view.now.obstacles().iter().zip(OBSTACLES).enumerate() {
        let state = match obstacle.frame {
            ObstacleFrame::Idle => "",
            ObstacleFrame::NoHat => "-special",
            ObstacleFrame::Kill => "-kill",
            ObstacleFrame::OverkillSmall => "-overkillsmall",
            ObstacleFrame::Overkill => "-overkill",
        };
        let file = format!("obstacles/{name}{state}.png");
        let art = info(&file);
        let at = view.still(obstacle.point());
        let bounds = Rect::from_corners(at - art.anchor, at - art.anchor + art.size);
        if bounds
            .intersect(Rect::from_corners(Vec2::ZERO, STAGE))
            .is_empty()
        {
            continue;
        }
        paint.picture(&file, at);
        // The original shows only the meter. Cracks tell the same story when the player comes back
        // the next day.
        let lost = 1.0 - obstacle.health / obstacle.health_max;
        if index > 0 && obstacle.frame == ObstacleFrame::Idle && lost >= 0.25 {
            paint
                .picture(format!("obstacles/damage/{name}.png"), at)
                .frame((lost * 4.0) as usize - 1);
        }
    }
}

/// Pairs the effects of two ticks. The core keeps their order and drops those that are over, but
/// they have no names.
fn pair<'a>(prev: &'a [Effect], now: &'a [Effect], shift: Vec2) -> Vec<Option<&'a Effect>> {
    let mut from = 0;
    let mut gone = prev
        .len()
        .saturating_sub(now.iter().filter(|effect| effect.age > 0).count());
    now.iter()
        .map(|effect| {
            if effect.age == 0 {
                return None;
            }
            let before = |other: &Effect| {
                other.age + 1 == effect.age
                    && std::mem::discriminant(&other.kind) == std::mem::discriminant(&effect.kind)
            };
            let distance = |other: &Effect| {
                let moved = Vec2::new((effect.x - other.x) as f32, (effect.y - other.y) as f32);
                moved.length().min((moved - shift).length())
            };
            let (index, found) = prev
                .iter()
                .enumerate()
                .skip(from)
                .take(gone + 1)
                .filter(|(_, other)| before(other))
                .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))?;
            gone -= index - from;
            from = index + 1;
            Some(found)
        })
        .collect()
}

fn effects(paint: &mut Paint, view: View) {
    let now = view.now.effects();
    for (effect, prev) in now.iter().zip(pair(view.prev.effects(), now, view.shift())) {
        // It appears at `now`, not before.
        let Some(prev) = prev.or((view.t >= 1.0).then_some(effect)) else {
            continue;
        };
        // A piece of The Wall that fell off the stage starts again at the top.
        let again = matches!(effect.kind, EffectKind::WallPiece(_)) && effect.y < prev.y;
        let t = if again { 1.0 } else { view.t };
        let at = Vec2::new(mix(prev.x, effect.x, t), mix(prev.y, effect.y, t));
        let puff = (effect.age * 12 / PUFF_FRAMES) as usize;
        let (name, frame) = match effect.kind {
            EffectKind::SnowPart(variant) | EffectKind::WallPiece(variant) => {
                ("snow-part", usize::from(variant).saturating_sub(1))
            }
            EffectKind::RockPart => ("rock-part", 0),
            EffectKind::SnowmanHat => ("snowman-hat", 0),
            EffectKind::SnowmanCarrot => ("snowman-carrot", 0),
            EffectKind::CanPin => ("can-pin", 0),
            EffectKind::LiftOffPart(stage) => {
                ("liftoff-part", usize::from(stage).saturating_sub(1))
            }
            EffectKind::Bubble => ("bubble", 0),
            EffectKind::SnowBoom => ("snow-boom", 0),
            EffectKind::Splash => ("splash", 0),
            EffectKind::Fire => ("fire", puff),
            EffectKind::YellowSmoke => ("yellow-smoke", puff),
            EffectKind::WhiteSmoke => ("white-smoke", puff),
            EffectKind::SnowPile { frame, backward } => (
                if backward {
                    "snow-piling-backward"
                } else {
                    "snow-piling"
                },
                (frame * 7 / PILE_FRAMES) as usize,
            ),
        };
        paint.layer(if matches!(effect.kind, EffectKind::WallPiece(_)) {
            depth::WALL_PIECES
        } else {
            depth::EFFECTS
        });
        paint
            .picture(format!("effects/{name}.png"), at)
            .frame(frame)
            .scale(Vec2::new(
                mix(prev.scale_x, effect.scale_x, t),
                mix(prev.scale_y, effect.scale_y, t),
            ))
            .turn(mix_degrees(prev.rotation, effect.rotation, t))
            .alpha(mix(prev.alpha, effect.alpha, t));
    }
}

/// The art a flight needs, so that it is there when the curtain opens.
pub fn art_prefixes(flight: &Flight, lip: &str) -> Vec<String> {
    let mut names: Vec<String> = [
        "sky/",
        "clouds/",
        "ground/",
        "sea/",
        "ramps/slab",
        "ramps/cliff",
        "ramps/ice",
    ]
    .map(str::to_owned)
    .into();
    names.extend([curve_art(flight), lip.to_owned()]);
    if !flight.obstacles().is_empty() {
        names.push("obstacles/".to_owned());
    }
    names
}
