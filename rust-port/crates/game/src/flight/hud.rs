//! Instruments, bonus HUD, slide meter, obstacle indicator and destruction meter.
use game_core::flight::{DestructionMeter, Flight, JumpTier, Rng, slide::MeterAnimation};
use serde_json::Value;

use super::{
    paint::Paint,
    view::{View, ease, mix, mix_degrees},
};
use crate::kit::{
    art::{ArtInfo, info},
    prelude::*,
};

const NAMES: [&str; 5] = ["Snowman", "Snowpile", "Snow Hill", "Iceberg", "The Wall"];

/// Ticks the panels take to slide in.
const SLIDE_IN: f32 = 12.0;
/// Ticks from the hit to the end of the `destroyed` animation, and the last ones, in which it fades.
const DESTROYED: f32 = 80.0;
const FADE: f32 = 12.0;

/// What the HUD's clips do by themselves (`destruction_meter.as`, the `in` animations).
#[derive(Default)]
pub struct Extras {
    /// Ticks since the panels came up.
    shown: Option<u32>,
    /// The obstacle indicator was up at least once. In Classic and Arcade it never is.
    indicated: bool,
    chips: Vec<Chip>,
}

/// Ice or smoke bursting out of the destruction meter.
#[derive(Clone, Copy)]
struct Chip {
    art: &'static str,
    frame: usize,
    at: Vec2,
    old_at: Vec2,
    speed: Vec2,
    scale: f32,
    alpha: f32,
    degrees: f32,
    spin: f32,
}

impl Extras {
    /// Call it after every tick of the flight.
    pub fn tick(&mut self, flight: &Flight, rng: &mut Rng) {
        if flight.hud().visible {
            self.shown = Some(self.shown.map_or(0, |age| age + 1));
        }
        self.indicated |= flight.indicator().active;
        self.chips.retain_mut(Chip::step);
        match flight.destruction_meter() {
            Some(meter) if meter.age == 0 => {
                self.chips.clear();
                self.burst(rng, 10, 18.0, 0.0);
            }
            Some(meter) if meter.destroyed && meter.age == 5 => {
                self.chips.clear();
                self.burst(rng, 35, 35.0, -80.0);
            }
            _ => {}
        }
    }

    fn burst(&mut self, rng: &mut Rng, chips: u32, power: f32, top: f32) {
        let mut random = |from: f32, range: f32| from + range * rng.random() as f32;
        for i in 0..5 {
            self.chips.push(Chip {
                art: "effects/white-smoke.png",
                frame: 5,
                at: Vec2::new(30.0 + 80.0 * i as f32, random(top * 0.5 - 20.0, 40.0)),
                old_at: Vec2::ZERO,
                speed: Vec2::new(random(3.0, 4.0), random(-3.0, -5.0)),
                scale: random(0.5, 0.5),
                alpha: random(0.6, 0.4),
                degrees: random(0.0, 360.0),
                spin: random(-8.0, 16.0),
            });
        }
        for _ in 0..chips {
            self.chips.push(Chip {
                art: "effects/ice-chip.png",
                frame: random(0.0, 2.99) as usize,
                at: Vec2::new(random(0.0, 380.0), random(top, 10.0 - top * 0.6)),
                old_at: Vec2::ZERO,
                speed: Vec2::new(random(-3.0, 13.0), random(-6.0, -power)),
                scale: random(0.3, 0.45),
                alpha: 1.0,
                degrees: random(0.0, 360.0),
                spin: random(-25.0, 60.0),
            });
        }
        for chip in &mut self.chips {
            chip.old_at = chip.at;
        }
    }
}

impl Chip {
    fn is_smoke(&self) -> bool {
        self.art.ends_with("smoke.png")
    }

    fn step(&mut self) -> bool {
        self.old_at = self.at;
        if self.is_smoke() {
            self.speed *= Vec2::new(0.98, 0.95);
            self.scale += 0.05;
            self.alpha -= 0.07;
        } else {
            self.speed = self.speed * 0.98 + Vec2::Y;
        }
        self.spin *= 0.98;
        self.at += self.speed;
        self.degrees += self.spin;
        self.alpha > 0.0 && self.at.y < 480.0
    }
}

pub fn paint(paint: &mut Paint, view: View, extras: &Extras) {
    paint.layer(layer::HUD);
    slide_meter(paint, view);
    paint.layer(layer::HUD + 10.0);
    if extras.indicated {
        indicator(paint, view);
    }
    paint.layer(layer::HUD + 20.0);
    if let Some(meter) = view.now.destruction_meter() {
        destruction_meter(paint, view, meter, extras);
    }
    if let Some(age) = extras.shown {
        let entered = ease(view.age(age + 1), SLIDE_IN);
        paint.layer(layer::HUD + 30.0);
        panel(paint, view, (1.0 - entered) * 140.0);
        paint.layer(layer::HUD + 40.0);
        bonus_hud(paint, view, (1.0 - entered) * 130.0);
    }
}

/// Reads the live parts of a panel from the art index.
struct Part<'a>(&'a Value);

impl Part<'_> {
    fn pair(&self, name: &str) -> Vec2 {
        let axis = |index: usize| self.0.get(name)?.get(index)?.as_f64();
        Vec2::new(
            axis(0).unwrap_or_default() as f32,
            axis(1).unwrap_or_default() as f32,
        )
    }

    fn name(&self, name: &str) -> &str {
        self.0.get(name).and_then(Value::as_str).unwrap_or_default()
    }

    fn rect(&self) -> Rect {
        let side = |index: usize| {
            let side = self
                .0
                .get("rect")
                .and_then(|rect| rect.get(index)?.as_f64());
            side.unwrap_or_default() as f32
        };
        Rect::from_corners(
            Vec2::new(side(0), side(1)),
            Vec2::new(side(0) + side(2), side(1) + side(3)),
        )
    }

    /// Where `value` lies on the scale `range`, 0 to 1. A dial stops at its ends.
    fn share(&self, range: &str, value: f32) -> f32 {
        let range = self.pair(range);
        ((value - range.x) / (range.y - range.x).max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    fn angle(&self, range: &str, value: f32) -> f32 {
        let angles = self.pair("angles");
        angles.x.lerp(angles.y, self.share(range, value))
    }
}

pub fn panel_art(flight: &Flight) -> String {
    format!("hud/panel-{}.png", flight.hud().layout.clamp(1, 12))
}

fn panel(paint: &mut Paint, view: View, below: f32) {
    let (prev, now) = (view.prev.hud(), view.now.hud());
    let name = panel_art(view.now);
    let art = info(&name);
    let at = art.point("/stage").unwrap_or(Vec2::new(0.0, STAGE.y)) + Vec2::Y * below;
    let between = |prev: u32, now: u32| mix(prev.into(), now.into(), view.t);
    let part = |name: &str| art.value(name).map(Part);

    paint.picture(&name, at);
    if let Some(zone) = part("/red_zone") {
        paint
            .picture(zone.name("art"), at + zone.pair("pivot"))
            .turn(zone.angle("values", now.red_zone as f32));
    }
    for (dial, value) in [
        ("/speed", between(prev.speed, now.speed)),
        ("/altitude", between(prev.altitude, now.altitude)),
    ] {
        if let Some(dial) = part(dial) {
            paint
                .picture(dial.name("needle"), at + dial.pair("pivot"))
                .turn(dial.angle("frames", value));
        }
    }
    for (gauge, prev, now) in [
        ("/fuel", prev.fuel, now.fuel),
        ("/propeller", prev.propeller, now.propeller),
    ] {
        if let (Some(gauge), Some(now)) = (part(gauge), now) {
            let empty = (between(prev.unwrap_or(now), now) - 1.0) / 400.0;
            let slot = gauge.rect();
            let top = slot.height() * empty.clamp(0.0, 1.0);
            paint
                .picture(gauge.name("art"), at + slot.min)
                .crop(Rect::new(0.0, top, slot.width(), slot.height()));
        }
    }
    if let (Some(compass), Some(angle)) = (part("/compass"), now.compass) {
        let turn = mix_degrees(prev.compass.unwrap_or(angle), angle, view.t);
        paint
            .picture(compass.name("art"), at + compass.pair("pivot"))
            .turn(turn);
    }
    if let (Some(map), Some(frame)) = (part("/map"), now.map) {
        let place = map.share("frames", between(prev.map.unwrap_or(frame), frame));
        paint.picture(
            map.name("art"),
            at + map.pair("from").lerp(map.pair("to"), place),
        );
    }
    if let Some(fan) = part("/fan") {
        let turning = view.now.propeller().fuel >= 0.0;
        paint
            .picture(fan.name("art"), at + fan.pair("pivot"))
            .frame(if turning { view.time() as usize % 4 } else { 0 });
    }
    if let Some(meter) = part("/glideometer") {
        // The script reads `arcade_glide_meter` (L7704), which nothing ever sets. The share of the
        // possible lift is what a glideometer can sensibly show.
        let lift = mix(
            view.prev.glide().lift_ratio,
            view.now.glide().lift_ratio,
            view.t,
        );
        let slot = meter.rect();
        let fill = info(meter.name("art"));
        paint
            .picture(meter.name("art"), at + slot.min)
            .size(slot.size())
            .crop(Rect::new(
                0.0,
                0.0,
                fill.size.x * lift.clamp(0.0, 1.0),
                fill.size.y,
            ));
    }
    if let (Some(field), Some(speed)) = (art.text_box("/speed_text"), now.speed_text) {
        paint.text("speed", &field, at, speed.to_string());
    }
}

fn bonus_hud(paint: &mut Paint, view: View, aside: f32) {
    let hud = view.now.bonus_hud();
    if hud.level == 0 {
        return;
    }
    let name = format!("hud/bonus-{}.png", hud.level.min(3));
    let art = info(&name);
    let at = art.point("/stage").unwrap_or_default() + Vec2::X * aside;
    paint.picture(&name, at);
    for (key, field, value) in [
        ("bonus-distance", "/distance", Some(hud.distance)),
        ("bonus-resistance", "/resistance", hud.resistance),
        ("bonus-red-zone", "/red_zone", hud.red_zone),
    ] {
        if let (Some(field), Some(value)) = (art.text_box(field), value) {
            paint.text(key, &field, at, value.to_string());
        }
    }
}

fn slide_meter(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.slide_meter(), view.now.slide_meter());
    let age = view.age(now.age + 1);
    let at = Vec2::new(mix(prev.x, now.x, view.t), mix(prev.y, now.y, view.t));
    let (scale, alpha) = match now.animation {
        MeterAnimation::Hidden => return,
        MeterAnimation::In => (0.4 + 0.6 * ease(age, 10.0), age / 6.0),
        MeterAnimation::Meter => (1.0, 1.0),
        MeterAnimation::Out => (1.0 + age * 0.01, 1.0 - age / 13.0),
        MeterAnimation::Level(tier) => {
            praise(paint, tier, at, age);
            // The arc shows where the needle stopped, then makes room.
            (1.0 + age * 0.02, 1.0 - age / 12.0)
        }
    };
    if alpha <= 0.0 {
        return;
    }
    let art = info("hud/slide-meter.png");
    paint
        .picture("hud/slide-meter.png", at)
        .scale(Vec2::splat(scale))
        .alpha(alpha);
    if let Some(needle) = art.value("/needle").map(Part) {
        let value = mix(prev.value.into(), now.value.into(), view.t);
        paint
            .picture(needle.name("art"), at + needle.pair("pivot") * scale)
            .turn(needle.angle("frames", value))
            .scale(Vec2::splat(scale))
            .alpha(alpha);
    }
}

fn praise(paint: &mut Paint, tier: JumpTier, at: Vec2, age: f32) {
    // The lengths of the clips `level1` to `level3`.
    let (level, length) = match tier {
        JumpTier::Miss => return,
        JumpTier::Level1 => (1, 32.0),
        JumpTier::Level2 => (2, 39.0),
        JumpTier::Level3 => (3, 54.0),
    };
    let pop = (age / 8.0).min(1.0);
    let bounce = pop + (pop * std::f32::consts::PI).sin() * 0.35;
    let place = at - Vec2::Y * (62.0 + age * 0.9);
    paint
        .picture(format!("hud/slide-level-{level}.png"), place)
        .scale(Vec2::splat(bounce * (0.9 + 0.12 * level as f32)))
        .alpha((length - age) / 10.0);
}

fn indicator(paint: &mut Paint, view: View) {
    let (prev, now) = (view.prev.indicator(), view.now.indicator());
    const LENGTH: f32 = 10.0;
    let age = view.age(now.age + 1);
    let aside = match now.active {
        true => 1.0 - ease(age, LENGTH),
        false if age >= LENGTH => return,
        false => (age / LENGTH).powi(2),
    };
    let name = format!("hud/indicator-{}.png", now.target + 1);
    let art = info(&name);
    let x = art
        .value("/stage_x")
        .and_then(Value::as_f64)
        .unwrap_or(535.0) as f32;
    let at = Vec2::new(x + aside * 170.0, mix(prev.y, now.y, view.t));
    let turn = mix_degrees(prev.rotation, now.rotation, view.t);
    // Pointing down it would hide behind the base of the globe.
    let out = Vec2::from_angle(turn.to_radians());
    paint
        .picture("hud/indicator-arrow.png", at + out * 20.0 * out.y.max(0.0))
        .turn(turn);
    paint.picture(&name, at);
    if let (Some(field), Some(feet)) = (art.text_box("/feet"), now.feet) {
        paint.text("feet", &field, at, format!("{feet} ft"));
    }
}

fn destruction_meter(paint: &mut Paint, view: View, meter: &DestructionMeter, extras: &Extras) {
    const NAME: &str = "hud/destruction-meter.png";
    let age = view.age(meter.age + 1);
    // It stays for the rest of the day unless the obstacle is gone.
    let alpha = if meter.destroyed {
        ((DESTROYED - age) / FADE).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if alpha > 0.0 {
        let art: &ArtInfo = info(NAME);
        let hidden = 1.0 - ease(age, 8.0);
        let at = art.point("/stage").unwrap_or_default() - Vec2::Y * hidden * 80.0;
        paint.picture(NAME, at).alpha(alpha);
        if let Some(fill) = art.value("/fill").map(Part) {
            let slot = fill.rect();
            let left = 1.0 - (meter.frame as f32 - 1.0) / 399.0;
            if left > 0.0 {
                paint
                    .picture(fill.name("art"), at + slot.min)
                    .crop(Rect::new(0.0, 0.0, slot.width() * left, slot.height()))
                    .alpha(alpha);
            }
        }
        if let Some(field) = art.text_box("/name") {
            paint.text("obstacle", &field, at, NAMES[meter.obstacle.min(4)]);
            paint.fade_text(alpha);
        }
        let shown = age - 5.0;
        if meter.destroyed && shown > 0.0 {
            // Slams down from close to the viewer.
            let slam = 1.0 + 1.6 * (1.0 - (shown / 6.0).min(1.0)).powi(2);
            // The banner of a challenge often comes at the same moment and takes up the left half.
            let label = info("hud/destroyed.png")
                .point("/stage")
                .unwrap_or_default();
            paint.layer(layer::HUD + 25.0);
            paint
                .picture("hud/destroyed.png", label + Vec2::X * 108.0)
                .scale(Vec2::splat(slam))
                .alpha(alpha.min(shown / 4.0));
        }
    }
    paint.layer(layer::HUD + 22.0);
    let origin = info(NAME).point("/stage").unwrap_or_default();
    for chip in &extras.chips {
        paint
            .picture(chip.art, origin + chip.old_at.lerp(chip.at, view.t))
            .frame(chip.frame)
            .scale(Vec2::splat(chip.scale))
            .turn(chip.degrees)
            .alpha(chip.alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dev::{SceneArgs, demo};
    use game_core::flight::{GameMode, Input};

    /// The core leaves the indicator at its default outside of Story, which is no place on stage.
    #[test]
    fn only_a_story_has_the_indicator() {
        for (mode, wanted) in [(GameMode::Story, true), (GameMode::Classic, false)] {
            let mut config = demo(&SceneArgs::default()).flight_config();
            config.mode = mode;
            let (mut flight, mut rng) = (Flight::new(config, 1), Rng::new(1));
            let mut extras = Extras::default();
            for _ in 0..600 {
                flight.tick(&Input {
                    boost: true,
                    boost_pressed: true,
                    ..default()
                });
                extras.tick(&flight, &mut rng);
                let y = flight.indicator().y;
                assert!(!extras.indicated || (75.0..=300.0).contains(&y), "{y}");
            }
            assert_eq!(extras.indicated, wanted, "{mode:?}");
        }
    }

    #[test]
    fn needles_stop_at_the_ends_of_the_dial() {
        let dial = serde_json::json!({"frames": [1, 401], "angles": [-135, 135]});
        let dial = Part(&dial);
        assert_eq!(dial.angle("frames", 1.0), -135.0);
        assert_eq!(dial.angle("frames", 201.0), 0.0);
        assert_eq!(dial.angle("frames", 9000.0), 135.0);
    }
}
