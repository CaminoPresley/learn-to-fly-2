//! The 35 challenges of one game: goals, difficulty, rewards and the check done during a flight.
//!
//! Goals and difficulties from `scripts/Main timeline.as` L1193-L1452, checks from L1455-L1510.
//! Descriptions and difficulty names were drawn on the challenge board; they are quoted from the
//! Learn To Fly Wiki.

use crate::flight::FlightStats;
use crate::flight::config::GameMode;

pub const CHALLENGE_COUNT: usize = 35;

/// What a challenge compares its goal with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChallengeRule {
    Distance,
    Altitude,
    Speed,
    Duration,
    /// Destroy the obstacle with this index, 0 to 4.
    Destroy(usize),
    /// Obstacles destroyed today.
    Combo,
    /// Bounces on water today.
    Bounces,
    /// Distance at or below the (negative) goal.
    Reverse,
    /// Altitude at or below the (negative) goal.
    Dive,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Challenge {
    pub index: usize,
    pub name: &'static str,
    pub description: &'static str,
    pub rule: ChallengeRule,
    pub goal: f64,
    /// 1 to 6; picks the reward.
    pub difficulty: u8,
}

/// Difficulty names with the number of stars drawn next to them.
pub const DIFFICULTIES: [(&str, u8); 6] = [
    ("Child's play", 1),
    ("Piece of cake", 2),
    ("Not so tough", 3),
    ("Not so easy", 4),
    ("Difficult", 5),
    ("Impossible", 7),
];

/// `challengeRewards` and `challengeRewardsClassic` (L1513), by difficulty.
const REWARDS: [i64; 6] = [30, 75, 350, 800, 1500, 2500];
const REWARDS_CLASSIC: [i64; 6] = [45, 90, 450, 1000, 2000, 3500];

const fn challenge(
    index: usize,
    name: &'static str,
    description: &'static str,
    rule: ChallengeRule,
    goal: f64,
    difficulty: u8,
) -> Challenge {
    Challenge {
        index,
        name,
        description,
        rule,
        goal,
        difficulty,
    }
}

use ChallengeRule::{Altitude, Bounces, Combo, Destroy, Distance, Dive, Duration, Reverse, Speed};

#[rustfmt::skip]
pub static CHALLENGES: [Challenge; CHALLENGE_COUNT] = [
    challenge(0, "Distance 1", "Fly for a distance of 100 feet", Distance, 100.0, 1),
    challenge(1, "Distance 2", "Fly for a distance of 350 feet", Distance, 350.0, 2),
    challenge(2, "Distance 3", "Fly for a distance of 1000 feet", Distance, 1000.0, 3),
    challenge(3, "Distance 4", "Fly for a distance of 2000 feet", Distance, 2000.0, 4),
    challenge(4, "Distance 5", "Fly for a distance of 4000 feet", Distance, 4000.0, 5),
    challenge(5, "Altitude 1", "Reach an altitude of 10 feet", Altitude, 10.0, 1),
    challenge(6, "Altitude 2", "Reach an altitude of 35 feet", Altitude, 35.0, 2),
    challenge(7, "Altitude 3", "Reach an altitude of 100 feet", Altitude, 100.0, 3),
    challenge(8, "Altitude 4", "Reach an altitude of 200 feet", Altitude, 200.0, 4),
    challenge(9, "Altitude 5", "Reach an altitude of 400 feet", Altitude, 400.0, 5),
    challenge(10, "Speed 1", "Reach a speed of 35 mph", Speed, 35.0, 1),
    challenge(11, "Speed 2", "Reach a speed of 75 mph", Speed, 75.0, 2),
    challenge(12, "Speed 3", "Reach a speed of 125 mph", Speed, 125.0, 3),
    challenge(13, "Speed 4", "Reach a speed of 250 mph", Speed, 250.0, 4),
    challenge(14, "Speed 5", "Reach a speed of 450 mph", Speed, 450.0, 5),
    challenge(15, "Duration 1", "Fly for a duration of 10 seconds", Duration, 10.0, 1),
    challenge(16, "Duration 2", "Fly for a duration of 25 seconds", Duration, 25.0, 2),
    challenge(17, "Duration 3", "Fly for a duration of 40 seconds", Duration, 40.0, 3),
    challenge(18, "Duration 4", "Fly for a duration of 60 seconds", Duration, 60.0, 4),
    challenge(19, "Duration 5", "Fly for a duration of 90 seconds", Duration, 90.0, 5),
    challenge(20, "Destruction 1", "Destroy the 1st obstacle, the snowman", Destroy(0), 1.0, 2),
    challenge(21, "Destruction 2", "Destroy the 2nd obstacle, the snowmound", Destroy(1), 1.0, 3),
    challenge(22, "Destruction 3", "Destroy the 3rd obstacle, the rocky hill", Destroy(2), 1.0, 4),
    challenge(23, "Destruction 4", "Destroy the 4th obstacle, the iceberg", Destroy(3), 1.0, 5),
    challenge(24, "Destruction 5", "Destroy the final obstacle, The Wall", Destroy(4), 1.0, 6),
    challenge(25, "2-Hit Combo", "Destroy 2 obstacles in a single run", Combo, 2.0, 3),
    challenge(26, "3-Hit Combo", "Destroy 3 obstacles in a single run", Combo, 3.0, 4),
    challenge(27, "4-Hit Combo", "Destroy 4 obstacles in a single run", Combo, 4.0, 5),
    challenge(28, "5-Hit Combo", "Destroy every obstacle in a single run", Combo, 5.0, 6),
    challenge(29, "Bounce 1", "Bounce on water twice in a single day", Bounces, 2.0, 2),
    challenge(30, "Bounce 2", "Bounce on water 10 times in a single day", Bounces, 10.0, 4),
    challenge(31, "Reverse 1", "Fly the wrong way for 100 feet", Reverse, -100.0, 2),
    challenge(32, "Reverse 2", "Fly the wrong way for 2500 feet", Reverse, -2500.0, 5),
    challenge(33, "Dive 1", "Dive into the sea to a depth of 15 feet", Dive, -15.0, 2),
    challenge(34, "Dive 2", "Dive into the sea to a depth of 50 feet", Dive, -50.0, 5),
];

impl Challenge {
    /// Classic has no obstacles, so its board leaves these nine out. (The script gives them the
    /// unreachable goal 99999, L1393-L1413.)
    pub fn available_in(&self, mode: GameMode) -> bool {
        match mode {
            GameMode::Story => true,
            GameMode::Classic => !matches!(self.rule, Destroy(_) | Combo),
            GameMode::Arcade => false,
        }
    }

    pub fn reward(&self, mode: GameMode) -> i64 {
        let table = if mode == GameMode::Story {
            &REWARDS
        } else {
            &REWARDS_CLASSIC
        };
        table[usize::from(self.difficulty - 1)]
    }

    /// What the board prints. Quirk: it always shows the Story amount, although Classic pays more
    /// (L8071).
    pub fn board_reward(&self) -> i64 {
        self.reward(GameMode::Story)
    }

    pub fn difficulty_name(&self) -> &'static str {
        DIFFICULTIES[usize::from(self.difficulty - 1)].0
    }

    pub fn stars(&self) -> u8 {
        DIFFICULTIES[usize::from(self.difficulty - 1)].1
    }

    pub(super) fn is_met(&self, now: &FlightStats) -> bool {
        match self.rule {
            Distance => now.distance >= self.goal,
            Altitude => now.altitude >= self.goal,
            Speed => now.speed >= self.goal,
            Duration => now.duration >= self.goal,
            Destroy(obstacle) => now.destroyed[obstacle],
            Combo => f64::from(now.destroyed_count) >= self.goal,
            Bounces => f64::from(now.sea_bounces) >= self.goal,
            Reverse => now.distance <= self.goal,
            Dive => now.altitude <= self.goal,
        }
    }
}
