//! Everything one launch needs to know, fixed before the first frame.
//!
//! `meta` resolves equipment, upgrades and progress into this plain struct; `flight` never looks
//! anything up by itself. Values are the *raw* table values from `scripts/Main timeline.as`
//! (layer "Stats", L4019-L4089). Bonus Shop effects are given as levels in [`BonusLevels`] and
//! applied by the flight itself, because the original applies them in the flight code.

use serde::{Deserialize, Serialize};

/// `GAME_MODE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Story,
    Classic,
    Arcade,
}

/// `controlMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControlMode {
    #[default]
    Keyboard,
    Mouse,
}

/// One column of the `stat_sleigh_*` tables.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SleighStats {
    /// `playerSleigh`, 0 = none (sliding on the belly) to 9 = Omega Coil.
    pub index: usize,
    /// `stat_sleigh_speed`
    pub speed: f64,
    /// `stat_sleigh_friction`
    pub friction: f64,
    /// `stat_takeoff_mult`
    pub takeoff_mult: f64,
    /// `stat_sleigh_jump`; above zero enables the slide meter.
    pub jump: f64,
    /// `stat_sleigh_takeoff`
    pub takeoff: f64,
    /// `stat_sleigh_spin`
    pub spin: f64,
    /// `stat_sleigh_gravity`
    pub gravity: f64,
    /// `stat_sleigh_resistance`
    pub resistance: f64,
}

/// One column of the `stat_glider_*` tables.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GliderStats {
    /// `playerGlider`, 0 = none to 16 = The Chopper.
    pub index: usize,
    /// `stat_glider_speed`
    pub red_zone: f64,
    /// `stat_gliding_speed`: speed at which lift is highest.
    pub gliding_speed: f64,
    /// `stat_falling_speed`: speed at which lift is lowest.
    pub falling_speed: f64,
    /// `stat_glider_control`
    pub control: f64,
    /// `stat_glider_catch`
    pub catch: f64,
    /// `stat_glider_upcatch`
    pub upcatch: f64,
    /// `stat_glider_lift_max`
    pub lift_max: f64,
    /// `stat_glider_lift_min`
    pub lift_min: f64,
    /// `stat_glider_prop_lift`
    pub prop_lift: f64,
    /// `stat_glider_prop_resist_x`
    pub prop_resist_x: f64,
    /// `stat_glider_prop_resist_y`
    pub prop_resist_y: f64,
    /// `stat_glider_prop_fuel`, -1 when the glider has no propeller.
    pub prop_fuel: f64,
    /// `stat_glider_prop_decay`, -1 when the glider has no propeller.
    pub prop_decay: f64,
    /// `stat_glider_spin`
    pub spin: f64,
    /// `stat_glider_spin_red`
    pub spin_red_zone: f64,
    /// `stat_glider_gravity`
    pub gravity: f64,
    /// `stat_glider_float`
    pub float: f64,
    /// `stat_glider_pile_offset`
    pub pile_offset: f64,
    /// `stat_glider_hud`
    pub hud: u8,
}

/// One column of the `stat_boost_*` tables.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoostStats {
    /// `playerBoost`, 0 = none to 14 = Solid Booster.
    pub index: usize,
    /// `stat_boost_type`: 0 = held, 1 = single use, 4 = four stages.
    pub kind: u8,
    /// `stat_boost_thrust`
    pub thrust: f64,
    /// `stat_boost_economy`
    pub economy: f64,
}

/// One column of the `stat_payload_*` tables.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayloadStats {
    /// `playerPayload`, 0 = Snow to 8 = Dark Matter; 5 to 7 are the explosives.
    pub index: usize,
    /// `stat_payload_power`
    pub power: f64,
    /// `stat_payload_boom`
    pub boom: f64,
    /// `stat_payload_boom_out`: frames between the explosion and the results.
    pub boom_out: f64,
    /// `stat_payload_resist`: share of speed kept per frame under water.
    pub resist: f64,
}

/// The purchased ramp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RampConfig {
    /// `test_player_length`, 0 to 11. Also widens the slide-meter window and raises the ramp.
    pub length_level: u32,
    /// `test_upg_length[test_player_length]`: negative, the y of the ramp's top section.
    pub length: f64,
    /// `test_player_height`, 0 to 11.
    pub height_level: u32,
    /// `test_upg_height[test_player_height]`
    pub height: f64,
    /// `RAMP_JUMP_ANGLE` in degrees, -40 unless the Bonus Shop slider changed it.
    pub jump_angle: f64,
    /// `RAMP_JUMP_ANGLE_OVER`: 1 for the stock lip, 2 to 102 for the slider's lips.
    pub lip_frame: u32,
}

/// The `bonusItemOwn` entries that change a flight, as levels (0 = not owned).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BonusLevels {
    /// `bonusItemOwn[2]`: less air resistance.
    pub air_resistance: u32,
    /// `bonusItemOwn[3]`: more boost thrust.
    pub boost_power: u32,
    /// `bonusItemOwn[4]`: weaker obstacles.
    pub obstacle_health: u32,
    /// `bonusItemOwn[5]`: softer red zone.
    pub red_zone: u32,
    /// `bonusItemOwn[6]`: less gravity.
    pub gravity: u32,
    /// `bonusItemOwn[7]`: more boost and propeller fuel.
    pub fuel: u32,
    /// `bonusItemOwn[11]`: detail of the bonus HUD, 0 to 3.
    pub hud: u32,
}

/// What earlier days left of the five Story obstacles, in order from Snowman to The Wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObstacleState {
    /// `obstacle_health_left`. Zero or less means "rebuild at full health", as the original does at
    /// the start of a day, so a new game can simply pass 0.
    pub health_left: f64,
    /// `destroyedObstacles`: was it ever destroyed? Only reported back, it does not change physics.
    pub destroyed_before: bool,
}

/// All inputs of one launch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlightConfig {
    pub mode: GameMode,
    pub control: ControlMode,
    /// `enableTransitions`: without it a cutscene starts at once instead of after the fade.
    pub transitions: bool,
    /// `test_day`. The "rise" secret needs day 6 or later.
    pub day: i32,
    pub sleigh: SleighStats,
    pub glider: GliderStats,
    pub boost: BoostStats,
    pub payload: PayloadStats,
    pub ramp: RampConfig,
    /// `test_upg_fuel[test_player_fuel]`, before the Bonus Shop.
    pub fuel: f64,
    pub bonus: BonusLevels,
    /// Used in Story only; the other modes have no obstacles.
    pub obstacles: [ObstacleState; 5],
    /// `GAME_ID == "COMPLETED"`: destroying The Wall no longer plays the story ending.
    pub story_completed: bool,
    /// `classicModeGoalBool`: the Classic goal, or the Pacifist ending in Story, already played.
    pub mode_goal_reached: bool,
    /// `medalBool[31]`: the Pacifist medal is owned.
    pub pacifist_medal: bool,
    /// `medalBool[45]`: Planet Crusher is owned. Until then a crash of strength 2,500 or more stops
    /// the flight for its cutscene.
    pub planet_crusher_medal: bool,
    /// `SECRET_RISE_ODDS`, after the "never seen it" multiplier (L2414-L2430). 0 turns it off.
    pub secret_rise_odds: f64,
    /// `SECRET_ROB_ODDS`, likewise.
    pub secret_rob_odds: f64,
}
