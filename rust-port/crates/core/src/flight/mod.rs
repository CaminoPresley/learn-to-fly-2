//! One launch of Learn to Fly 2, frame by frame.
//!
//! Build a [`FlightConfig`], create a [`Flight`], call [`Flight::tick`] 30 times per second and
//! draw what the accessors return until [`Flight::result`] is `Some`.
//!
//! The original is a set of small functions in a global `main_array`; each one can add or remove
//! others while the list is running, and the order decides what a frame looks like. `Task` and
//! `run_main` keep that structure, so skipped and doubled steps (the camera runs twice on the
//! takeoff frame, for example) happen here too.
//!
//! Everything lives in stage coordinates: x and y as in Flash, 640x480, y down, with the camera
//! already applied. Two things are deliberately not copied: Flash rounds positions to 1/20 px, and
//! the ramp's surface is a curve here instead of a bitmap hit test.

pub mod boost;
pub mod camera;
pub mod config;
pub mod effects;
pub mod events;
pub mod glide;
pub mod hud;
pub mod math;
pub mod obstacles;
pub mod placement;
pub mod ramp;
pub mod rng;
pub mod scenery;
pub mod slide;
pub mod stats;

pub use boost::{Boost, Jet};
pub use camera::Camera;
pub use config::{ControlMode, FlightConfig, GameMode};
pub use effects::{Effect, EffectKind};
pub use events::{Cutscene, Event, JumpTier, Sound};
pub use glide::{Glide, Propeller};
pub use hud::{BonusHud, DestructionMeter, Hud, Indicator, Music};
pub use math::Point;
pub use obstacles::{Obstacle, ObstacleFrame};
pub use ramp::RampProfile;
pub use rng::Rng;
pub use scenery::Scenery;
pub use slide::{Sleigh, Slide, SlideMeter, Stage};
pub use stats::{Ending, FlightResult, FlightStats};

use effects::Effects;
use glide::Tuning;
use hud::Gauges;
use math::{RADS, ceil_tenth, length, wrap_degrees};
use placement::SLEIGH_BOTTOM;
use scenery::FOOT;
use serde::{Deserialize, Serialize};
use slide::SlideMeter as Meter;

#[cfg(test)]
mod tests;

/// Simulation rate.
pub const TICKS_PER_SECOND: u32 = 30;

/// Frames from `fadeTo` until the transition clears the main array (`trans.as`, frame 18).
const FADE_TICKS: u32 = 17;
/// The rise secret relaunches on frame 200, having started on frame 2; its sound is on frame 7.
const RISE_TICKS: u32 = 198;
const RISE_SOUND: u32 = 5;
const PLANET_CRUSHER_TICKS: u32 = 275;
const PLANET_CRUSHER_MEDAL: u32 = 210;
/// `medalGoals[45]`
const PLANET_CRUSHER_STRENGTH: f64 = 2500.0;
/// Frame 122 of `!rob64_com`.
const ROB_BOX_TICKS: u32 = 120;

/// What the player does during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Input {
    /// Steering keys, held. Ignored with mouse control.
    pub left: bool,
    pub right: bool,
    /// Boost key or, with mouse control, the mouse button: held.
    pub boost: bool,
    /// The boost key or button went down. The original also counts the keyboard's auto-repeat,
    /// which is why holding the key through takeoff ends up boosting; pass repeats on as well.
    pub boost_pressed: bool,
    /// Any key went down (repeats included): triggers the slide meter. Mouse buttons do not.
    pub key_pressed: bool,
    /// Mouse position on the 640x480 stage, for mouse control.
    pub mouse: Option<Point>,
}

impl Input {
    pub const IDLE: Input = Input {
        left: false,
        right: false,
        boost: false,
        boost_pressed: false,
        key_pressed: false,
        mouse: None,
    };
}

/// The functions that take turns in `main_array`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Task {
    Camera,
    Slide,
    Sleigh,
    Ground,
    Collide,
    MirrorClouds,
    BlurClouds,
    Sky,
    SlideMeter,
    Stats,
    Propeller,
    Glide,
    Rotate,
    VerifyChallenge,
    VerifyMedal,
    Hud,
    BonusHud,
    Boost,
    SnowPiling,
    DelayedBoom,
    TimerOut,
    SeaFinish,
}

/// `player`: origin at the belly, rotation 0 facing right.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub x: f64,
    pub y: f64,
    /// Degrees, clockwise, within (-180, 180].
    pub rotation: f64,
    /// False after the payload exploded.
    pub visible: bool,
    /// See [`placement::hitspot`].
    pub hitspot_frame: u32,
}

impl Player {
    pub fn point(&self) -> Point {
        Point::new(self.x, self.y)
    }

    fn turn_to(&mut self, rotation: f64) {
        self.rotation = wrap_degrees(rotation);
    }
}

/// Supply box of the ROB secret.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupplyBox {
    pub x: f64,
    pub y: f64,
}

/// Overlays with their own timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Overlay {
    /// "Rise from your grave!"
    Rise,
    PlanetCrusher,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Keys {
    /// `keydown_array[KEY_BOOST]`, which the script also clears by itself.
    boost: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Flight {
    config: FlightConfig,
    tuning: Tuning,
    profile: RampProfile,
    rng: Rng,
    tasks: Vec<Task>,
    events: Vec<Event>,
    ticks: u32,

    player: Player,
    sleigh: Sleigh,
    ramp: Point,
    camera: Camera,
    scenery: Scenery,
    obstacles: Vec<Obstacle>,
    effects: Effects,

    stage: Stage,
    slide: Slide,
    slide_sound_started: bool,
    slide_meter: Meter,
    /// `runSlideJumpBool`: the slide-meter jump is still to come and blocks the boost.
    jump_pending: bool,
    glide: Glide,
    propeller: Propeller,
    boost: Boost,
    keys: Keys,
    mouse_target: f64,

    stats: FlightStats,
    hud: Hud,
    bonus_hud: BonusHud,
    music: Music,
    indicator: Indicator,
    destruction_meter: Option<DestructionMeter>,

    glide_end: i32,
    old_sea_check: bool,
    sea_bounce_wait: i32,
    bubble_count: f64,
    sea_timer: i32,
    timer_out: f64,
    boom_count: i32,
    exploding_on: usize,
    hit_ratio: f64,
    touched_obstacle: bool,
    ever_destroyed: [bool; 5],
    day_is_over: bool,
    mode_goal_reached: bool,
    secret_triggered: bool,
    planet_crushed: bool,
    /// `stopMainArray`, with the clip that will release it and its age.
    overlay: Option<(Overlay, u32)>,
    rob_ticks: Option<u32>,
    supply_box: Option<SupplyBox>,
    fade: Option<(Cutscene, u32)>,
    ending: Option<Ending>,
}

impl Flight {
    pub fn new(config: FlightConfig, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let profile = RampProfile::new(&config.ramp);
        let ramp = Point::new(ramp::RAMP_START_X, profile.start_y());
        let start = profile.start();
        let player = Player {
            x: ramp.x + start.x,
            // On the surface itself: the first slide update lifts the player by the sleigh's height,
            // after the camera has moved for the first time (L4531, L4704).
            y: ramp.y + start.y,
            rotation: 0.0,
            visible: true,
            hitspot_frame: 1,
        };
        let ground_y = ramp.y + ramp::ground_below_ramp(&config.ramp);
        let scenery = Scenery::new(config.mode, ground_y, &mut rng);
        let weakened = 1.0 - 0.15 * f64::from(config.bonus.obstacle_health);
        let obstacles = if config.mode == GameMode::Story {
            (0..5)
                .map(|i| {
                    let health_max = obstacles::HEALTH[i] * weakened;
                    let left = config.obstacles[i].health_left;
                    Obstacle {
                        x: ramp.x + profile.end_x() + Self::obstacle_offset(i),
                        y: ground_y,
                        frame: ObstacleFrame::Idle,
                        health: if left <= 0.0 { health_max } else { left },
                        health_max,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let jump_pending = config.sleigh.jump > 0.0;
        let mut tasks = vec![
            Task::Camera,
            Task::Slide,
            Task::Sleigh,
            Task::Ground,
            Task::Collide,
            Task::MirrorClouds,
            Task::BlurClouds,
            Task::Sky,
        ];
        if jump_pending {
            tasks.push(Task::SlideMeter);
        }
        tasks.push(Task::Stats);
        Self {
            tuning: Tuning::new(&config),
            propeller: Propeller::new(&config),
            boost: Self::fresh_boost(&config),
            sleigh: Sleigh {
                x: player.x,
                y: player.y,
                rotation: 0.0,
                sprung: None,
                vx: 0.0,
                vy: 0.0,
                vr: 0.0,
                vr_change: 0.0,
            },
            profile,
            rng,
            tasks,
            events: Vec::new(),
            ticks: 0,
            player,
            ramp,
            camera: Camera::default(),
            scenery,
            obstacles,
            effects: Effects::default(),
            stage: Stage::Platform,
            slide: Slide {
                speed: 1.5,
                direction: 0.0,
            },
            slide_sound_started: false,
            slide_meter: Meter::new(),
            jump_pending,
            glide: Glide::default(),
            keys: Keys::default(),
            mouse_target: 0.0,
            stats: FlightStats::default(),
            hud: Hud::default(),
            bonus_hud: BonusHud::default(),
            music: Music::default(),
            indicator: Indicator::default(),
            destruction_meter: None,
            glide_end: 30,
            old_sea_check: false,
            sea_bounce_wait: 0,
            bubble_count: 0.0,
            sea_timer: 0,
            timer_out: 0.0,
            boom_count: 30,
            exploding_on: 0,
            hit_ratio: 0.0,
            touched_obstacle: false,
            ever_destroyed: config.obstacles.map(|obstacle| obstacle.destroyed_before),
            day_is_over: false,
            mode_goal_reached: config.mode_goal_reached,
            secret_triggered: false,
            planet_crushed: config.planet_crusher_medal,
            overlay: None,
            rob_ticks: None,
            supply_box: None,
            fade: None,
            ending: None,
            config,
        }
    }

    fn fresh_boost(config: &FlightConfig) -> Boost {
        Boost::new(
            config.fuel,
            config.boost.thrust,
            config.boost.kind,
            config.bonus.fuel,
            config.bonus.boost_power,
        )
    }

    /// Advance one frame (1/30 s). Does nothing once [`Self::result`] is `Some`. While a tutorial
    /// is open the original freezes the flight: just do not call this.
    pub fn tick(&mut self, input: &Input) {
        self.events.clear();
        if self.ending.is_some() {
            return;
        }
        self.ticks += 1;
        self.boost.firing = false;
        self.handle_keys(input);
        self.step_clips();
        if self.overlay.is_none() {
            self.run_main(input);
        }
        self.step_overlay();
        self.step_fade();
        if !self.obstacles.is_empty() {
            self.indicator.update(
                self.config.mode,
                self.player.point(),
                &self.obstacles,
                &self.stats.destroyed,
            );
        }
        if self.ending.is_some() {
            self.events.push(Event::DayOver);
        }
    }

    /// `keyListener`, and the mouse handlers of `refreshControlMode`.
    fn handle_keys(&mut self, input: &Input) {
        if input.boost_pressed {
            self.keys.boost = true;
            if self.boost.enabled && !self.jump_pending {
                self.push(Task::Boost);
            }
        }
        if !input.boost {
            self.keys.boost = false;
        }
        if input.key_pressed {
            self.slide_meter.key_event();
        }
        if let Some(mouse) = input.mouse {
            // Zero at the player's nose: the angle is measured in the rotated player clip.
            let angle = (mouse.y - self.player.y).atan2(mouse.x - self.player.x) / RADS;
            self.mouse_target = wrap_degrees(angle - self.player.rotation);
        }
    }

    /// The `onEnterFrame` handlers and timelines that run beside `main_array`.
    fn step_clips(&mut self) {
        self.scenery.drift_clouds();
        self.effects
            .step(self.scenery.ground_y(), self.scenery.sea_y(), &mut self.rng);
        self.boost.step_clip();
        self.step_slide_meter_clip();
        if let Some(meter) = &mut self.destruction_meter {
            meter.step();
        }
        self.step_rob();
    }

    /// `runMain`: tasks may change the list while it runs.
    fn run_main(&mut self, input: &Input) {
        let mut index = 0;
        while index < self.tasks.len() {
            match self.tasks[index] {
                Task::Camera => self.run_camera(),
                Task::Slide => self.run_slide(),
                Task::Sleigh => self.run_sleigh(),
                Task::Ground => {
                    let end = self.ramp_end();
                    self.scenery
                        .run_ground(self.stats.altitude, end, &mut self.rng);
                }
                Task::Collide => self.collide(),
                Task::MirrorClouds => self.scenery.mirror_clouds(&mut self.rng),
                Task::BlurClouds => self.scenery.blur_clouds(self.stats.speed_x),
                Task::Sky => self.scenery.run_sky(self.stats.altitude, self.camera.vx),
                Task::SlideMeter => self.run_slide_meter(),
                Task::Stats => self.run_stats(),
                Task::Propeller => self.run_propeller(),
                Task::Glide => self.run_glide(),
                Task::Rotate => self.run_rotate(input),
                // `meta` checks challenges and medals after every tick; only the medal with a
                // cutscene acts on the flight. The challenge check still takes its place in the
                // list, because removing it shifts everything behind it.
                Task::VerifyChallenge => {}
                Task::VerifyMedal => self.check_planet_crusher(),
                Task::Hud => self.run_hud(),
                Task::BonusHud => self.run_bonus_hud(),
                Task::Boost => self.run_boost(),
                Task::SnowPiling => self.run_snow_piling(),
                Task::DelayedBoom => self.run_delayed_boom(),
                Task::TimerOut => {
                    self.timer_out -= 1.0;
                    if self.timer_out <= 0.0 {
                        self.stage_finished(true);
                    }
                }
                Task::SeaFinish => self.run_sea_finish(),
            }
            index += 1;
        }
    }

    /// `push`
    fn push(&mut self, task: Task) {
        if !self.tasks.contains(&task) {
            self.tasks.push(task);
        }
    }

    /// `push` with `unShift`
    fn push_front(&mut self, task: Task) {
        if !self.tasks.contains(&task) {
            self.tasks.insert(0, task);
        }
    }

    /// `clip`
    fn clip(&mut self, task: Task) {
        if let Some(index) = self.tasks.iter().position(|&other| other == task) {
            self.tasks.remove(index);
        }
    }

    fn run_camera(&mut self) {
        let Some(shift) = self.camera.run(self.player.point()) else {
            return;
        };
        self.player.x += shift.x;
        self.player.y += shift.y;
        self.ramp.x += shift.x;
        self.ramp.y += shift.y;
        self.sleigh.x += shift.x;
        self.sleigh.y += shift.y;
        for obstacle in &mut self.obstacles {
            obstacle.x += shift.x;
            obstacle.y += shift.y;
        }
        self.scenery.shift(shift);
        self.effects.shift(shift);
    }

    /// `runStatsReturn`
    fn run_stats(&mut self) {
        let altitude = (self.scenery.ground_y() - self.player.y) / FOOT - 0.6;
        let distance = (self.player.x - self.ramp_end()) / FOOT;
        let grounded = self.touches_ground_line();
        let stats = &mut self.stats;
        stats.altitude = ceil_tenth(altitude);
        stats.speed = ceil_tenth(length(self.glide.vx, self.glide.vy + self.glide.gravity));
        stats.old_speed_x = stats.speed_x;
        stats.old_speed_y = stats.speed_y;
        stats.speed_x = self.glide.vx;
        stats.speed_y = self.glide.vy + self.glide.gravity;
        stats.distance = ceil_tenth(distance);
        // Only the true direction while the camera keeps up with the player; it adds the camera's
        // speed on top of a position that already contains it.
        stats.direction = (stats.old_y - (self.player.y + self.camera.vy))
            .atan2(stats.old_x - (self.player.x + self.camera.vx))
            / RADS;
        if !grounded {
            stats.duration += 0.035;
        }
        stats.old_x = self.player.x;
        stats.old_y = self.player.y;
        stats.max_altitude = stats.max_altitude.max(stats.altitude);
        stats.max_depth = stats.max_depth.min(stats.altitude);
        stats.max_speed = stats.max_speed.max(stats.speed);
        stats.max_distance = stats.max_distance.max(stats.distance);
        stats.min_distance = stats.min_distance.min(stats.distance);
        self.player.hitspot_frame = 1 + stats.speed.clamp(0.0, 399.0) as u32;
    }

    fn run_hud(&mut self) {
        let gauges = Gauges {
            fuel: self.boost.fuel,
            fuel_max: self.boost.fuel_max,
            propeller: self.propeller.fuel,
            propeller_max: self.propeller.fuel_max,
            rotation: self.player.rotation,
        };
        self.hud.update(&self.stats, &gauges);
    }

    fn run_bonus_hud(&mut self) {
        let glider = &self.config.glider;
        let factor = glide::pitch_factor(self.player.rotation, glider.catch, glider.upcatch);
        let excess = glide::red_zone_excess(self.stats.speed, glider.red_zone);
        let level = self.bonus_hud.level;
        self.bonus_hud.distance = self.stats.distance.floor() as i32;
        self.bonus_hud.resistance = (level >= 2).then(|| -((factor - 1.0) * 2000.0).floor() as i32);
        self.bonus_hud.red_zone = (level >= 3).then(|| (excess * 80.0).floor() as i32);
    }

    /// The one in-flight medal that interrupts the flight (L1838-L1855).
    fn check_planet_crusher(&mut self) {
        if self.planet_crushed || self.stats.crash_strength < PLANET_CRUSHER_STRENGTH {
            return;
        }
        self.planet_crushed = true;
        self.stats.destruction += 666.0;
        self.freeze_player();
        self.events.push(Event::StopSounds);
        self.set_timer_out(45.0);
        self.overlay = Some((Overlay::PlanetCrusher, 0));
        self.events.push(Event::PlanetCrusher);
        self.stats.crash_strength = 0.0;
    }

    /// `stageFinished`
    fn stage_finished(&mut self, by_timer: bool) {
        self.day_is_over = true;
        if !by_timer
            && self.config.mode != GameMode::Arcade
            && self.above_ground()
            && !self.secret_triggered
            && self.config.day >= 6
            && self.rng.random() <= self.config.secret_rise_odds
        {
            self.secret_triggered = true;
            self.overlay = Some((Overlay::Rise, 0));
            self.events.push(Event::SecretRise);
            return;
        }
        self.end_day();
    }

    /// `clearMain` and `gotoAndStop("result")`. A cutscene that is already on its way wins.
    fn end_day(&mut self) {
        self.tasks.clear();
        if self.fade.is_none() && self.ending.is_none() {
            self.ending = Some(Ending::Results);
        }
    }

    fn step_overlay(&mut self) {
        let Some((overlay, age)) = &mut self.overlay else {
            return;
        };
        let (overlay, now) = (*overlay, *age);
        *age += 1;
        match (overlay, now) {
            (Overlay::Rise, RISE_SOUND) => self.events.push(Event::Sound(Sound::Rise)),
            (Overlay::Rise, RISE_TICKS) => {
                self.overlay = None;
                self.events.push(Event::Flash(2));
                self.camera.delay(0, 65, 0.0);
                self.player.y = self.scenery.ground_behind[0].y - 7000.0;
                self.jump(-20.0, 200.0);
                self.events.push(Event::SecretRiseLaunch);
            }
            (Overlay::PlanetCrusher, PLANET_CRUSHER_MEDAL) => {
                self.events.push(Event::PlanetCrusherMedal);
            }
            (Overlay::PlanetCrusher, PLANET_CRUSHER_TICKS) => self.overlay = None,
            _ => {}
        }
    }

    /// `fadeTo`
    fn fade_to(&mut self, cutscene: Cutscene) {
        self.events.push(Event::StopSounds);
        if !self.config.transitions {
            self.ending = Some(Ending::Cutscene(cutscene));
            return;
        }
        self.events.push(Event::FadeTo(cutscene));
        self.fade = Some((cutscene, 0));
    }

    fn step_fade(&mut self) {
        if let Some((cutscene, age)) = &mut self.fade {
            *age += 1;
            if *age > FADE_TICKS {
                self.ending = Some(Ending::Cutscene(*cutscene));
                self.tasks.clear();
            }
        }
    }

    /// The end of `runBoost`'s fuel: a small chance for fresh supplies.
    fn try_secret_rob(&mut self) {
        if self.config.mode != GameMode::Arcade
            && !self.secret_triggered
            && self.stats.altitude >= 80.0
            && self.rng.random() <= self.config.secret_rob_odds
        {
            self.secret_triggered = true;
            self.rob_ticks = Some(0);
            self.events.push(Event::SecretRob);
        }
    }

    fn step_rob(&mut self) {
        if let Some(supply) = &mut self.supply_box {
            supply.x -= (supply.x - self.player.x) / 12.0;
            supply.y -= (supply.y - self.player.y) / 16.0;
            if Point::new(supply.x, supply.y).distance(self.player.point()) <= 70.0 {
                self.supply_box = None;
                self.refill_boost();
            }
        }
        let Some(age) = &mut self.rob_ticks else {
            return;
        };
        *age += 1;
        match *age {
            9 => self.events.push(Event::Sound(Sound::RobRadioStart)),
            40 => self.events.push(Event::Sound(Sound::RobMessage)),
            ROB_BOX_TICKS => {
                self.supply_box = Some(SupplyBox {
                    x: 520.0,
                    y: -100.0,
                });
            }
            140 => {
                self.events.push(Event::Sound(Sound::RobRadioEnd));
                self.rob_ticks = None;
            }
            _ => {}
        }
    }

    fn sleigh_bottom(&self) -> f64 {
        SLEIGH_BOTTOM[self.config.sleigh.index.min(SLEIGH_BOTTOM.len() - 1)]
    }

    /// Stage x of the end of the ramp, where distance is measured from.
    pub fn ramp_end(&self) -> f64 {
        self.ramp.x + self.profile.end_x()
    }
}

/// Everything the game needs to draw and play a frame.
impl Flight {
    pub fn config(&self) -> &FlightConfig {
        &self.config
    }

    /// The player switched between keys and mouse in the options, which works at once
    /// (`refreshControlMode`).
    pub fn set_control(&mut self, control: ControlMode) {
        self.config.control = control;
    }

    /// What happened during the last tick, in order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// `Some` once the flight is over.
    pub fn result(&self) -> Option<FlightResult> {
        let ending = self.ending?;
        let mut obstacle_health = self.config.obstacles.map(|obstacle| obstacle.health_left);
        for (health, obstacle) in obstacle_health.iter_mut().zip(&self.obstacles) {
            *health = obstacle.health;
        }
        Some(FlightResult {
            ending,
            stats: self.stats,
            obstacle_health,
            obstacle_ever_destroyed: self.ever_destroyed,
            touched_obstacle: self.touched_obstacle,
            mode_goal_reached: self.mode_goal_reached,
        })
    }

    pub fn stats(&self) -> &FlightStats {
        &self.stats
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    /// Where the player is. Until [`Stage::Air`] the ramp is drawn in front of the player,
    /// afterwards behind (`swapDepths`, L4781).
    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn sleigh(&self) -> &Sleigh {
        &self.sleigh
    }

    pub fn slide(&self) -> &Slide {
        &self.slide
    }

    pub fn glide(&self) -> &Glide {
        &self.glide
    }

    /// The ramp's origin on stage; everything in [`RampProfile`] is relative to it.
    pub fn ramp(&self) -> Point {
        self.ramp
    }

    pub fn ramp_profile(&self) -> &RampProfile {
        &self.profile
    }

    /// Speed of the camera, for extra parallax layers.
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn scenery(&self) -> &Scenery {
        &self.scenery
    }

    /// Snowman to The Wall in Story, empty otherwise.
    pub fn obstacles(&self) -> &[Obstacle] {
        &self.obstacles
    }

    pub fn effects(&self) -> &[Effect] {
        self.effects.items()
    }

    pub fn boost(&self) -> &Boost {
        &self.boost
    }

    pub fn propeller(&self) -> &Propeller {
        &self.propeller
    }

    pub fn slide_meter(&self) -> &SlideMeter {
        &self.slide_meter
    }

    pub fn hud(&self) -> &Hud {
        &self.hud
    }

    pub fn bonus_hud(&self) -> &BonusHud {
        &self.bonus_hud
    }

    pub fn music(&self) -> &Music {
        &self.music
    }

    pub fn indicator(&self) -> &Indicator {
        &self.indicator
    }

    pub fn destruction_meter(&self) -> Option<&DestructionMeter> {
        self.destruction_meter.as_ref()
    }

    /// Angle from the player's nose to the mouse, in degrees: draws the guide line.
    pub fn mouse_target(&self) -> f64 {
        self.mouse_target
    }

    /// A cutscene that plays over the frozen flight, and its age in ticks.
    pub fn overlay(&self) -> Option<(Overlay, u32)> {
        self.overlay
    }

    /// Ticks since the ROB call started.
    pub fn rob_call(&self) -> Option<u32> {
        self.rob_ticks
    }

    pub fn supply_box(&self) -> Option<SupplyBox> {
        self.supply_box
    }

    /// The transition out of the flight: its target and age in ticks. Stays `None` when transitions
    /// are turned off.
    pub fn fade(&self) -> Option<(Cutscene, u32)> {
        self.fade
    }
}
