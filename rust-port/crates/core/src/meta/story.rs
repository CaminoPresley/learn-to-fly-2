//! Cutscenes, the goals on the map and the ending.

use serde::{Deserialize, Serialize};

use super::text::{CLASSIC_COMMENTS, STORY_COMMENTS};
use super::whole;
use crate::flight::config::GameMode;

/// The five movies, in the order of the VHS screen (`movieUnlocked`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Cutscene {
    Intro,
    StoryIntro,
    StoryOutro,
    Pacifist,
    ClassicOutro,
}

pub const CUTSCENE_COUNT: usize = 5;

impl Cutscene {
    pub const ALL: [Cutscene; CUTSCENE_COUNT] = [
        Cutscene::Intro,
        Cutscene::StoryIntro,
        Cutscene::StoryOutro,
        Cutscene::Pacifist,
        Cutscene::ClassicOutro,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Length in ticks.
    pub fn length(self) -> u32 {
        [1488, 1247, 1782, 1628, 1656][self.index()]
    }

    /// A click skips the movie once more than this many ticks have passed (L487-L621).
    pub fn skippable_after(self) -> u32 {
        [15, 15, 35, 35, 65][self.index()]
    }

    /// `SFX_MULT` while the movie runs. The product with the volume is still capped at 100%.
    pub fn sfx_boost(self) -> f64 {
        [2.0, 2.5, 4.0, 2.0, 1.7][self.index()]
    }
}

/// One obstacle on the way, as the map and the HUD name it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstacleInfo {
    pub name: &'static str,
    /// Feet from the ramp.
    pub distance: f64,
    /// `OBSTACLE_HEALTH`, before Global Warming.
    pub health: f64,
    /// Text on the "next target" poster. New, as the original is part of the artwork.
    pub description: &'static str,
}

pub static OBSTACLES: [ObstacleInfo; 5] = [
    ObstacleInfo {
        name: "Snowman",
        distance: 90.0,
        health: 60.0,
        description: "Three balls of snow and a carrot. He laughed first.",
    },
    ObstacleInfo {
        name: "Snowmound",
        distance: 400.0,
        health: 250.0,
        description: "Somebody shoveled this here on purpose. Return the favor.",
    },
    ObstacleInfo {
        name: "Rocky Hill",
        distance: 1000.0,
        health: 750.0,
        description: "Looks soft and white. Is not. Bring something heavy.",
    },
    ObstacleInfo {
        name: "Iceberg",
        distance: 2200.0,
        health: 2000.0,
        description: "We meet again. This one's personal.",
    },
    ObstacleInfo {
        name: "The Wall",
        distance: 4500.0,
        health: 7000.0,
        description: "The end of the road. Nobody has ever gone through it. Yet.",
    },
];

/// Distance that wins Classic mode, in feet.
pub const CLASSIC_GOAL: f64 = 6000.0;

/// The screen after a story or classic outro (L416-L485).
#[derive(Clone, Debug, PartialEq)]
pub struct Ending {
    pub mode: GameMode,
    /// `test_day`: the day of the winning flight.
    pub days: i32,
    /// Bonus Points for being quick.
    pub days_reward: i64,
    /// Bonus Points for challenges.
    pub challenges_reward: i64,
    /// 1 (best) to 8.
    pub grade: u8,
    pub comment: &'static str,
    /// Show the "Classic and Arcade unlocked" steps.
    pub unlocks_modes: bool,
    /// The points are paid.
    pub claimed: bool,
}

impl Ending {
    pub(super) fn new(mode: GameMode, days: i32, challenges: u32, unlocks_modes: bool) -> Self {
        let grade = grade(mode, days);
        let comments = if mode == GameMode::Classic {
            &CLASSIC_COMMENTS
        } else {
            &STORY_COMMENTS
        };
        Self {
            mode,
            days,
            days_reward: days_reward(mode, days),
            challenges_reward: challenges_reward(mode, challenges),
            grade,
            comment: comments[usize::from(grade - 1)],
            unlocks_modes,
            claimed: false,
        }
    }

    pub fn mode_title(&self) -> &'static str {
        if self.mode == GameMode::Story {
            "Story Mode"
        } else {
            "Classic Mode"
        }
    }

    /// E.g. "23 days"; also "1 days", as in the original.
    pub fn days_text(&self) -> String {
        format!("{} days", self.days)
    }

    pub fn total_reward(&self) -> i64 {
        self.days_reward + self.challenges_reward
    }
}

/// 500 points for a quick game down to 50, in steps of 10.
pub fn days_reward(mode: GameMode, days: i32) -> i64 {
    let (head_start, base) = if mode == GameMode::Classic {
        (0, 750.0)
    } else {
        (5, 850.0)
    };
    // The logarithm of 0 is minus infinity, which ends up at the maximum.
    let days = f64::from((days - head_start).max(0));
    let points = ((-150.0 * days.ln() + base) / 10.0).ceil() * 10.0;
    whole(points.clamp(50.0, 500.0))
}

/// Up to 50 points for challenges done in this game.
pub fn challenges_reward(mode: GameMode, challenges: u32) -> i64 {
    let rate = if mode == GameMode::Classic {
        0.073
    } else {
        0.0405
    };
    whole((rate * f64::from(challenges).powi(2)).ceil().min(50.0))
}

fn grade(mode: GameMode, days: i32) -> u8 {
    let limits = if mode == GameMode::Classic {
        [6, 10, 17, 24, 32, 44, 55]
    } else {
        [10, 22, 30, 36, 42, 48, 56]
    };
    1 + limits.iter().filter(|&&limit| days > limit).count() as u8
}
