//! The figures of the results screen: `scripts/Library/!Result/results.as`, `results_noDes.as`
//! (Classic) and `results_arcade.as`.
//!
//! The screen counts up one row after the other. All texts are available for any moment of that
//! animation, so the UI only has to print them.

use super::bonus::BonusItem;
use super::cash::{self, Budget};
use super::sane;
use super::save::{Profile, Records, Run};
use crate::flight::FlightStats;
use crate::flight::config::GameMode;

/// Ticks one row takes to count up.
pub const COUNT_UP_TICKS: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Distance,
    Altitude,
    Duration,
    Speed,
    Destruction,
}

/// One row: value, meter against the record, and what it pays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResultRow {
    pub figure: Figure,
    pub value: f64,
    /// Best value before today.
    pub record: f64,
    /// Dollars, or points in Arcade.
    pub cash: i64,
    /// Tick at which this row starts counting.
    pub delay: u32,
    dollars: bool,
}

impl ResultRow {
    /// The value with one decimal, `tick` ticks into the count-up. Empty before the row's turn.
    pub fn value_text(&self, tick: u32) -> String {
        self.counted(self.value, tick)
            .map(|value| format!("{:.1}", tenths(value)))
            .unwrap_or_default()
    }

    /// The pay, e.g. "120 $". Shows decimals while counting, like the original.
    pub fn cash_text(&self, tick: u32) -> String {
        let cash = self.counted(self.cash as f64, tick).map_or(0.0, tenths);
        // Adding zero turns -0 into 0.
        money_text(cash + 0.0, self.dollars)
    }

    /// Frame of the meter, 1 to 400. Full means as good as the record.
    pub fn meter(&self, tick: u32) -> u16 {
        let value = self.counted(self.value, tick).unwrap_or(0.0);
        (1.0 + value / (self.record + 1.0) * 400.0)
            .floor()
            .clamp(1.0, 400.0) as u16
    }

    /// Show the "record" stamp once the meter is full. Quirk: that needs a bit less than the old
    /// record plus 1, so a long flight just short of the record gets the stamp as well.
    pub fn is_record(&self) -> bool {
        self.meter(self.delay + COUNT_UP_TICKS) == 400
    }

    /// The number shown at `tick`; `None` before the row's turn.
    fn counted(&self, target: f64, tick: u32) -> Option<f64> {
        let elapsed = tick.checked_sub(self.delay)?;
        Some(if elapsed >= COUNT_UP_TICKS {
            target
        } else {
            target.min(target / f64::from(COUNT_UP_TICKS) * f64::from(elapsed))
        })
    }
}

fn tenths(value: f64) -> f64 {
    (value * 10.0).floor() / 10.0
}

fn money_text(amount: f64, dollars: bool) -> String {
    if dollars {
        format!("{amount} $")
    } else {
        amount.to_string()
    }
}

/// The tune under the results, played once: "victory1" to "victory3".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jingle {
    Small,
    Medium,
    Big,
}

impl Jingle {
    pub fn track(self) -> &'static str {
        match self {
            Jingle::Small => "victory1",
            Jingle::Medium => "victory2",
            Jingle::Big => "victory3",
        }
    }
}

/// A challenge completed today. Its reward was paid the moment it was earned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChallengeReward {
    pub index: usize,
    pub name: &'static str,
    pub reward: i64,
}

/// The pages of the results screen; a click goes on to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultsPage {
    Figures,
    /// Only after a day with new challenges.
    Challenges,
    /// Arcade only.
    BonusPoints,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    pub mode: GameMode,
    /// The day that was flown. The game itself is already on the next one.
    pub day: i32,
    /// In display order: distance, altitude, duration, speed and, in Story, destruction.
    pub rows: Vec<ResultRow>,
    /// Cash earned by flying, or the arcade score.
    pub total: i64,
    pub challenges: Vec<ChallengeReward>,
    /// Arcade only.
    pub bonus_points: i64,
    pub jingle: Jingle,
    pub page: ResultsPage,
    pub(super) new_records: Records,
}

impl Results {
    pub(super) fn new(
        run: &Run,
        profile: &Profile,
        stats: &FlightStats,
        challenges: Vec<ChallengeReward>,
        day: i32,
    ) -> Self {
        let level = profile.bonus_level(BonusItem::MoneyGuide);
        let mode = run.mode;
        let pay = match run.budget {
            Some(budget) if mode == GameMode::Arcade => arcade_pay(budget, stats),
            _ => [
                cash::distance(stats.max_distance, mode, level),
                cash::altitude(stats.max_altitude, mode, level),
                cash::duration(stats.duration, mode, level),
                cash::speed(stats.max_speed, mode, level),
                // Hidden in Classic but still part of the total: Planet Crusher adds 666 there too.
                cash::destruction(stats.destruction, level),
            ],
        };
        // Only after the pay: a speed of NaN earns nothing, while a speed of 0 costs 21 $.
        let stats = &finite(*stats);
        let old = &run.records;
        let mut rows: Vec<ResultRow> = [
            (Figure::Distance, stats.max_distance, old.distance),
            (Figure::Altitude, stats.max_altitude, old.altitude),
            (Figure::Duration, stats.duration, old.duration),
            (Figure::Speed, stats.max_speed, old.speed),
            (Figure::Destruction, stats.destruction, old.destruction),
        ]
        .into_iter()
        .zip(pay)
        .zip((0..).step_by(10))
        .map(|(((figure, value, record), cash), delay)| ResultRow {
            figure,
            value,
            record,
            cash,
            delay,
            dollars: mode != GameMode::Arcade,
        })
        .collect();
        if mode != GameMode::Story {
            rows.pop();
        }

        let total: i64 = pay.iter().sum();
        let scale = if mode == GameMode::Arcade { 2 } else { 1 };
        Self {
            mode,
            day,
            rows,
            total,
            challenges,
            bonus_points: match run.budget {
                Some(budget) if mode == GameMode::Arcade => budget.bonus_points(total),
                _ => 0,
            },
            jingle: if total < 500 * scale {
                Jingle::Small
            } else if total < 1000 * scale {
                Jingle::Medium
            } else {
                Jingle::Big
            },
            page: ResultsPage::Figures,
            new_records: Records {
                distance: old.distance.max(stats.max_distance),
                altitude: old.altitude.max(stats.max_altitude),
                duration: old.duration.max(stats.duration),
                speed: old.speed.max(stats.max_speed),
                destruction: old.destruction.max(stats.destruction),
            },
        }
    }

    /// The total under the figures, counting up over [`COUNT_UP_TICKS`] once the rows are done.
    pub fn total_text(&self, tick: u32) -> String {
        let total = self.total as f64;
        let shown = total / f64::from(COUNT_UP_TICKS) * f64::from(tick.min(COUNT_UP_TICKS));
        money_text(
            tenths(total.min(shown)) + 0.0,
            self.mode != GameMode::Arcade,
        )
    }

    /// The total on the challenge page after listing the first `listed` challenges.
    pub fn grand_total(&self, listed: usize) -> i64 {
        let rewards = self.challenges.iter().take(listed);
        self.total + rewards.map(|challenge| challenge.reward).sum::<i64>()
    }

    /// The Bonus Points counting up on the arcade page (`results_arcade_BP.as`); done after 24
    /// ticks.
    pub fn bonus_points_shown(&self, tick: u32) -> i64 {
        if tick >= 24 {
            return self.bonus_points;
        }
        let share = (0.245 * (f64::from(tick) + 0.4).ln() + 0.2).clamp(0.0, 1.0);
        (self.bonus_points as f64 * share).floor() as i64
    }
}

/// The figures as they can be shown, added up and saved.
pub(super) fn finite(mut stats: FlightStats) -> FlightStats {
    for value in [
        &mut stats.distance,
        &mut stats.duration,
        &mut stats.destruction,
        &mut stats.max_distance,
        &mut stats.max_altitude,
        &mut stats.max_depth,
        &mut stats.max_speed,
    ] {
        *value = sane(*value);
    }
    stats
}

fn arcade_pay(budget: Budget, stats: &FlightStats) -> [i64; 5] {
    [
        budget.distance_score(stats.max_distance),
        budget.altitude_score(stats.max_altitude),
        budget.duration_score(stats.duration),
        budget.speed_score(stats.max_speed),
        0,
    ]
}
