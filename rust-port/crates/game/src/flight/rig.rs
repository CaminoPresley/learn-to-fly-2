//! The player with sleigh, glider, boost and flames.
use game_core::flight::{Boost, ControlMode, Flight, GameMode, Jet, Stage};

use super::{
    paint::Paint,
    view::{View, mix, mix_degrees},
    world::depth,
};
use crate::kit::{art::info, prelude::*};

/// `players/` pictures by `playerPayload`.
const BODIES: [&str; 9] = [
    "snow",
    "sand",
    "iron-pellets",
    "cast-iron",
    "osmium",
    "dyna-might",
    "c4",
    "nuclear-warhead",
    "dark-matter",
];
/// By `playerSleigh`; 0 is the bare belly.
const SLEIGHS: [&str; 9] = [
    "the-plank",
    "the-plank-mark-ii",
    "good-ol-sled",
    "bobsleigh",
    "spring-box",
    "el-bouncy",
    "ka-boom-box",
    "superslide",
    "omega-coil",
];
/// By `playerGlider`.
const GLIDERS: [&str; 16] = [
    "kite",
    "old-glider",
    "hang-glider",
    "high-tech",
    "ultralight-trike",
    "ultralight-aircraft",
    "pingu-balloon",
    "umbrella",
    "parachute",
    "zeppelin",
    "old-fan",
    "propeller",
    "whirlybird-512",
    "the-brick",
    "omeglider",
    "the-chopper",
];
/// By `playerBoost`.
const BOOSTS: [&str; 14] = [
    "propulsor",
    "sugar-rocket",
    "pulse-jet",
    "thor-ramjet",
    "air-balloon",
    "canned-air",
    "rocket-firework",
    "cruise-missile",
    "whistle-rocket",
    "auxiliary-boosters",
    "lift-off",
    "omega-drive",
    "balloon-mkii",
    "solid-booster",
];

const TWO_PART_GLIDER: &str = "ultralight-aircraft";

fn body(flight: &Flight) -> String {
    let name = if flight.config().mode == GameMode::Story {
        BODIES[flight.config().payload.index.min(BODIES.len() - 1)]
    } else {
        "penguin"
    };
    format!("player/body/{name}.png")
}

/// The name of item `index`, where 0 stands for nothing.
fn item(names: &[&'static str], index: usize) -> Option<&'static str> {
    names.get(index.checked_sub(1)?).copied()
}

/// What of `assets/art/player` this flight shows.
pub fn art_prefixes(flight: &Flight) -> Vec<String> {
    let config = flight.config();
    let gear = [
        ("sleigh", item(&SLEIGHS, config.sleigh.index)),
        ("glider", item(&GLIDERS, config.glider.index)),
        ("boost", item(&BOOSTS, config.boost.index)),
    ];
    let gear = gear
        .into_iter()
        .filter_map(|(slot, name)| Some(format!("player/{slot}/{}", name?)));
    gear.chain([body(flight)]).collect()
}

/// `pointer`: the mouse on stage, when it steers.
pub fn paint(paint: &mut Paint, view: View, pointer: Option<Vec2>) {
    let (prev, now) = (view.prev.player(), view.now.player());
    let config = view.now.config();
    paint.layer(depth::PLAYER);

    if let Some(name) = item(&SLEIGHS, config.sleigh.index) {
        let (from, to) = (view.prev.sleigh(), view.now.sleigh());
        let at = Vec2::new(mix(from.x, to.x, view.t), mix(from.y, to.y, view.t));
        // The five frames after the release play once, two ticks each.
        let frame = to.sprung.map_or(0, |age| 1 + (age / 2).min(4) as usize);
        paint
            .picture(format!("player/sleigh/{name}.png"), at)
            .frame(frame)
            .turn(mix_degrees(from.rotation, to.rotation, view.t));
    }

    if let Some(supply) = view.now.supply_box() {
        let from = view.prev.supply_box().unwrap_or(supply);
        let at = Vec2::new(mix(from.x, supply.x, view.t), mix(from.y, supply.y, view.t));
        let sway = (view.time() * 0.12).sin() * 6.0;
        paint.picture("effects/supply-box.png", at).turn(sway);
    }

    if !now.visible {
        return;
    }
    let at = Vec2::new(mix(prev.x, now.x, view.t), mix(prev.y, now.y, view.t));
    let turn = mix_degrees(prev.rotation, now.rotation, view.t);
    let glider = item(&GLIDERS, config.glider.index);
    if glider == Some(TWO_PART_GLIDER) {
        let far = format!("player/glider/{TWO_PART_GLIDER}.png");
        paint.picture(far, at).turn(turn);
    }
    paint.picture(body(view.now), at).turn(turn);
    if let Some(name) = item(&BOOSTS, config.boost.index) {
        boost(paint, view, name, at, turn);
    }
    match glider {
        Some(TWO_PART_GLIDER) => {
            let near = format!("player/glider/{TWO_PART_GLIDER}-front.png");
            paint.picture(near, at).turn(turn);
        }
        Some(name) => {
            let file = format!("player/glider/{name}.png");
            let blades = info(&file).frames;
            let frame = if blades > 1 { propeller_frame(view) } else { 0 };
            paint.picture(file, at).frame(frame).turn(turn);
        }
        None => {}
    }

    if config.control == ControlMode::Mouse
        && view.now.stage() == Stage::Air
        && let Some(pointer) = pointer
    {
        let to = pointer - at;
        // `_alpha = Math.abs(rotationTarget)`: one percent per degree, nothing when on course.
        let off = to.y.atan2(to.x).to_degrees() - turn;
        let off = (off + 180.0).rem_euclid(360.0) - 180.0;
        paint
            .picture("effects/mouse-guide.png", at)
            .scale(Vec2::new(to.length() / 100.0, 1.0))
            .turn(to.y.atan2(to.x).to_degrees())
            .alpha(off.abs() / 100.0);
    }
}

/// Frames 0 to 3 are the turning blades, 4 is at rest.
fn propeller_frame(view: View) -> usize {
    let propeller = view.now.propeller();
    if propeller.fuel >= 0.0 {
        view.time() as usize % 4
    } else if propeller.decay >= 0.0 {
        (view.time() / 3.0) as usize % 4
    } else {
        4
    }
}

/// Which frame of a boost's picture belongs to the clip's frame in the core.
fn boost_frame(kind: usize, boost: &Boost) -> usize {
    let clip = boost.frame as usize;
    match kind {
        1 => match clip {
            1 => 4,
            2..=5 => clip - 2,
            // Winding down.
            _ => (clip - 6) / 2 % 4,
        },
        5 | 13 => (clip - 1) / 80,
        // The fuse burns from frame 2 to 85.
        7 => match clip {
            1 if boost.fuel < 0.0 => 4,
            1 => 0,
            _ => (clip - 2) / 17,
        },
        9 | 10 | 11 | 14 => match clip {
            // The burning stage is still there.
            6.. => clip - 6,
            _ => clip - 1,
        },
        _ => 0,
    }
}

/// A flame in the art: its picture and the `_yscale` and `_xscale` of the jet at which it has its
/// drawn size, which is about the middle of what the script sets.
struct Flame {
    art: &'static str,
    length: f64,
    width: f64,
    /// Highest alpha in the script; the art is as clear as it should be there.
    alpha: f64,
}

const fn flame(art: &'static str, length: f64, width: f64) -> Flame {
    Flame {
        art,
        length,
        width,
        alpha: 1.0,
    }
}

fn flames(kind: usize) -> [Option<Flame>; 2] {
    let air = |length, width, alpha| {
        let jet = flame("air-jet", length, width);
        [Some(Flame { alpha, ..jet }), None]
    };
    match kind {
        2 => [Some(flame("flame-sugar", 1.8, 1.0)), None],
        3 => [Some(flame("flame-pulse", 3.3, 1.0)), None],
        // A core of 60 % in the big flame.
        4 => [
            Some(flame("flame-ramjet", 6.2, 2.45)),
            Some(flame("flame-ramjet", 7.25, 3.47)),
        ],
        5 => air(2.7, 0.95, 0.3),
        6 => air(4.1, 1.74, 0.35),
        7 => [Some(flame("flame-firework", 5.5, 0.89)), None],
        8 => [
            Some(flame("flame-missile", 8.0, 1.0)),
            Some(flame("flame-missile", 6.0, 1.85)),
        ],
        9 => [Some(flame("flame-stage", 2.3, 0.84)), None],
        10 => [Some(flame("flame-stage", 3.0, 0.34)), None],
        11 => [Some(flame("flame-stage", 3.5, 0.54)), None],
        12 => [
            Some(flame("flame-omega", 8.8, 3.0)),
            Some(flame("flame-omega", 10.0, 4.5)),
        ],
        13 => air(4.8, 1.17, 0.6),
        14 => [Some(flame("flame-stage", 3.8, 0.6)), None],
        _ => [None, None],
    }
}

fn boost(paint: &mut Paint, view: View, name: &str, at: Vec2, turn: f32) {
    let kind = view.now.config().boost.index;
    let boost = view.now.boost();
    let file = format!("player/boost/{name}.png");
    let art = info(&file);
    let frame = boost_frame(kind, boost).min(art.frames.saturating_sub(1));
    let place = |local: Vec2| at + Vec2::from_angle(turn.to_radians()).rotate(local);

    let draw_boost = |paint: &mut Paint| {
        paint.picture(&file, at).frame(frame).turn(turn);
    };
    // The flames come out from behind.
    if boost.firing {
        let mut nozzle = art.point("/jet").unwrap_or_default();
        if let Some(stages) = art.value("/jets") {
            let burning = (boost.stage - 1).clamp(0, 3);
            nozzle = stages
                .get(burning as usize)
                .and_then(|place| {
                    let axis = |index: usize| place.get(index)?.as_f64();
                    Some(Vec2::new(axis(0)? as f32, axis(1)? as f32))
                })
                .unwrap_or(nozzle);
        }
        if matches!(kind, 5 | 13) {
            // The balloon's neck follows its shrinking skin (`jet._x`).
            nozzle.x += frame as f32 * 2.0;
        }
        let [inner, outer] = flames(kind);
        let pairs = [
            outer.zip(Some(boost.jets[1])),
            inner.zip(Some(boost.jets[0])),
        ];
        for (flame, jet) in pairs.into_iter().flatten() {
            draw_flame(paint, &flame, &jet, place(nozzle), turn, view.time());
        }
    }
    draw_boost(paint);
    if kind == 7 && (2..=85).contains(&boost.frame) {
        // Along the points of the fuse, frame by frame.
        let burnt = (boost.frame as f32 - 2.0) / 17.0;
        let tip = |index: usize| {
            let axis = |axis: usize| art.value(&format!("/fuse_tip/{index}/{axis}"))?.as_f64();
            Some(Vec2::new(axis(0)? as f32, axis(1)? as f32))
        };
        let index = burnt as usize;
        if let Some(from) = tip(index) {
            let to = tip(index + 1).unwrap_or(from);
            paint
                .picture(
                    "effects/fuse-spark.png",
                    place(from.lerp(to, burnt.fract())),
                )
                .frame(view.time() as usize % 4);
        }
    }
}

fn draw_flame(paint: &mut Paint, flame: &Flame, jet: &Jet, at: Vec2, turn: f32, time: f32) {
    let scale = Vec2::new(
        (jet.scale_y / flame.length) as f32,
        (jet.scale_x / flame.width) as f32,
    );
    paint
        .picture(format!("effects/{}.png", flame.art), at)
        .frame(time as usize % 4)
        .scale(scale)
        .turn(turn)
        .alpha((jet.alpha / flame.alpha) as f32);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::art::find;

    #[test]
    fn every_item_has_its_picture() {
        let slots: [(&str, &[&str]); 4] = [
            ("body", &BODIES),
            ("sleigh", &SLEIGHS),
            ("glider", &GLIDERS),
            ("boost", &BOOSTS),
        ];
        for (slot, names) in slots {
            for name in names {
                let file = format!("player/{slot}/{name}.png");
                assert!(find(&file).is_some(), "{file}");
            }
        }
        for kind in 0..=BOOSTS.len() {
            for flame in flames(kind).into_iter().flatten() {
                assert!(find(&format!("effects/{}.png", flame.art)).is_some());
            }
        }
    }
}
