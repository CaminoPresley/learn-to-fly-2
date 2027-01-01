//! What a flight pays: `scripts/Main timeline.as` L7765-L7845.
//!
//! The functions take feet, seconds and mph, and round up once at the end like the original.
//! `cash_bonus` is the level of the Money making guide.

use super::whole;
use crate::flight::config::GameMode;

/// `modeMult`: Classic pays more because it has no destruction.
fn mode_multiplier(mode: GameMode) -> f64 {
    if mode == GameMode::Classic { 1.35 } else { 1.1 }
}

fn bonus_multiplier(cash_bonus: u8) -> f64 {
    1.0 + 0.05 * f64::from(cash_bonus)
}

fn altitude_curve(feet: f64) -> f64 {
    if feet <= 500.0 {
        0.5 * feet + feet * (feet * 0.0021)
    } else {
        250.0 * (0.05 * feet - 20.9).ln() + 420.0
    }
}

pub fn altitude(feet: f64, mode: GameMode, cash_bonus: u8) -> i64 {
    whole((altitude_curve(feet) * mode_multiplier(mode) * bonus_multiplier(cash_bonus)).ceil())
}

pub fn distance(feet: f64, mode: GameMode, cash_bonus: u8) -> i64 {
    whole((feet * 0.58 * mode_multiplier(mode) * bonus_multiplier(cash_bonus)).ceil())
}

/// Past 100 seconds the curve is replaced by about 1 $ per second, "to avoid exploits". A flight of
/// 101 s therefore pays less than one of 99 s.
pub fn duration(seconds: f64, mode: GameMode, cash_bonus: u8) -> i64 {
    let bonus = bonus_multiplier(cash_bonus);
    whole(if seconds <= 100.0 {
        ((0.95 * seconds + seconds * (seconds * 0.02)) * mode_multiplier(mode) * bonus).ceil()
    } else {
        ((seconds + 3.0) * bonus).ceil()
    })
}

/// Negative below about 18 mph.
pub fn speed(mph: f64, mode: GameMode, cash_bonus: u8) -> i64 {
    whole(
        ((mph + mph * (mph * 0.002)) * mode_multiplier(mode) * bonus_multiplier(cash_bonus) - 21.0)
            .ceil(),
    )
}

pub fn destruction(points: f64, cash_bonus: u8) -> i64 {
    whole((points * bonus_multiplier(cash_bonus)).ceil())
}

/// The three budgets of Arcade mode (L8088-L8132).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Budget {
    Small,
    Medium,
    Large,
}

impl Budget {
    pub const ALL: [Budget; 3] = [Budget::Small, Budget::Medium, Budget::Large];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn cash(self) -> i64 {
        [1000, 5000, 25000][self.index()]
    }

    /// `arcadeBudgetMult`
    fn multiplier(self) -> f64 {
        [2.6, 2.2, 1.75][self.index()]
    }

    /// Bonus Points for a score.
    pub fn bonus_points(self, score: i64) -> i64 {
        let rate = [0.022, 0.009, 0.0055][self.index()];
        whole((score as f64 * rate + 0.5).floor())
    }

    pub fn altitude_score(self, feet: f64) -> i64 {
        whole((altitude_curve(feet) * self.multiplier()).ceil())
    }

    pub fn distance_score(self, feet: f64) -> i64 {
        whole((feet * 0.58 * self.multiplier()).ceil())
    }

    pub fn duration_score(self, seconds: f64) -> i64 {
        let points = if seconds <= 100.0 {
            0.95 * seconds + seconds * (seconds * 0.02)
        } else {
            seconds + 3.0
        };
        whole((points * self.multiplier()).ceil())
    }

    pub fn speed_score(self, mph: f64) -> i64 {
        whole(((mph + mph * (mph * 0.002) - 21.0) * self.multiplier()).ceil())
    }
}
