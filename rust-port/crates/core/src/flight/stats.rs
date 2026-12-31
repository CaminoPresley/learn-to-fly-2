//! `runStatsReturn` (L7730) and what a finished flight hands over.

use super::events::Cutscene;
use serde::{Deserialize, Serialize};

/// The `REF_*` variables and the counters challenges and medals look at. All distances are in feet,
/// speeds in pixels per frame, as shown to the player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlightStats {
    pub altitude: f64,
    pub speed: f64,
    pub speed_x: f64,
    pub speed_y: f64,
    pub old_speed_x: f64,
    pub old_speed_y: f64,
    pub distance: f64,
    /// Direction of travel in degrees, measured from the last two positions on screen.
    pub direction: f64,
    /// Seconds in the air since takeoff, counted as 0.035 per frame.
    pub duration: f64,
    pub old_x: f64,
    pub old_y: f64,
    pub max_altitude: f64,
    /// Lowest altitude, zero or below.
    pub max_depth: f64,
    pub max_speed: f64,
    pub max_distance: f64,
    pub min_distance: f64,
    /// `REF_destruction`: bounty earned.
    pub destruction: f64,
    /// `obstacleDestroyed`: which obstacles broke in this flight.
    pub destroyed: [bool; 5],
    /// `obstacleDestroyedToday`
    pub destroyed_count: u32,
    /// `seaBounces`
    pub sea_bounces: u32,
    /// `crashStrength`: hardest impact so far; the Planet Crusher cutscene resets it.
    pub crash_strength: f64,
    /// `bestCrash` of this flight.
    pub best_crash: f64,
}

/// Why the flight stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    /// The day is over: show the results.
    Results,
    /// Play this cutscene. The original goes to the end screen afterwards, except for the
    /// Pacifist one, which goes to the results.
    Cutscene(Cutscene),
}

/// Everything `meta` needs to settle the day.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlightResult {
    pub ending: Ending,
    pub stats: FlightStats,
    /// `obstacle_health_left` for the next day. Zero or less for a destroyed obstacle.
    pub obstacle_health: [f64; 5],
    /// `destroyedObstacles`: destroyed today or on an earlier day.
    pub obstacle_ever_destroyed: [bool; 5],
    /// The player touched an obstacle, which ends the pacifist streak (`pacifistDays = -1`).
    pub touched_obstacle: bool,
    /// `classicModeGoalBool` after the flight.
    pub mode_goal_reached: bool,
}
