//! What is kept between days and between sessions.
//!
//! `scripts/Main timeline.as` L2090-L2412: one profile shared by all games, and four files. File 0
//! is written automatically, the others by hand.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::bonus::{BONUS_ITEM_COUNT, BonusItem, MusicPack, RampAngle};
use super::cash::Budget;
use super::challenges::{CHALLENGE_COUNT, CHALLENGES};
use super::equipment::{MAX_UPGRADE_LEVEL, Slot, Upgrade};
use super::medals::MEDAL_SLOTS;
use super::options::{Options, Quality};
use super::story::CUTSCENE_COUNT;
use super::text::TUTORIAL_COUNT;
use crate::flight::config::GameMode;

pub const SAVE_SLOTS: usize = 4;
/// The file written after every day.
pub const AUTO_SAVE_SLOT: usize = 0;
/// Written into every save, for later versions that need to convert old ones.
pub const SAVE_VERSION: u32 = 1;

/// Lifetime totals and records, across all games.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    /// `daysTotal`, arcade runs included.
    pub days: u32,
    pub distance: f64,
    pub duration: f64,
    /// Distance flown the wrong way, as a positive number.
    pub reverse: f64,
    /// Depth dived, as a positive number.
    pub dive: f64,
    pub sea_bounces: u32,
    pub obstacles_destroyed: u32,
    /// `bonusPointsTotal`, spent or not.
    pub bonus_points: i64,
    pub best_altitude: f64,
    pub best_speed: f64,
    pub best_crash: f64,
    pub best_story_challenges: u32,
    pub best_classic_challenges: u32,
    pub best_cash: i64,
    pub best_pacifist_days: i32,
    /// Best score for each [`Budget`].
    pub arcade_scores: [i64; 3],
    /// Fewest days to finish a mode. The original starts these at 9999.
    pub best_story_days: Option<i32>,
    pub best_classic_days: Option<i32>,
}

impl Stats {
    pub fn arcade_total(&self) -> i64 {
        self.arcade_scores.iter().sum()
    }

    /// The note next to each budget.
    pub fn arcade_score_text(&self, budget: Budget) -> String {
        match self.arcade_scores[budget.index()] {
            score if score > 0 => format!("{score} points"),
            _ => "(No score yet)".to_owned(),
        }
    }
}

/// Everything that outlives a single game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub options: Options,
    /// Classic and Arcade can be played.
    pub modes_unlocked: bool,
    /// `test_player_points`: Bonus Points left to spend.
    pub points: i64,
    pub stats: Stats,
    /// By medal index; always [`MEDAL_SLOTS`] long.
    pub medals: Vec<bool>,
    /// Level of each [`BonusItem`].
    pub bonus: [u8; BONUS_ITEM_COUNT],
    pub music_owned: [bool; 8],
    pub music: MusicPack,
    pub ramp_angle: RampAngle,
    /// Cutscenes that can be replayed from the VHS.
    pub cutscenes_seen: [bool; CUTSCENE_COUNT],
    pub tutorials_done: [bool; TUTORIAL_COUNT],
}

impl Default for Profile {
    fn default() -> Self {
        let mut music_owned = [false; 8];
        music_owned[MusicPack::Basic.index()] = true;
        Self {
            options: Options::default(),
            modes_unlocked: false,
            points: 0,
            stats: Stats::default(),
            medals: vec![false; MEDAL_SLOTS],
            bonus: [0; BONUS_ITEM_COUNT],
            music_owned,
            music: MusicPack::Basic,
            ramp_angle: RampAngle::default(),
            cutscenes_seen: [false; CUTSCENE_COUNT],
            tutorials_done: [false; TUTORIAL_COUNT],
        }
    }
}

impl Profile {
    pub fn bonus_level(&self, item: BonusItem) -> u8 {
        self.bonus[item.index()]
    }

    /// Repairs a loaded profile: list lengths, impossible levels and numbers.
    fn validate(&mut self) {
        self.options = self.options.validated();
        // The original forces this at every start (L156).
        self.options.quality = Quality::Medium;
        self.medals.resize(MEDAL_SLOTS, false);
        for item in BonusItem::ALL {
            let level = &mut self.bonus[item.index()];
            *level = (*level).min(item.max_level());
        }
        self.music_owned[MusicPack::Basic.index()] = true;
        if !self.music_owned[self.music.index()] {
            self.music = MusicPack::Basic;
        }
        self.ramp_angle = self.ramp_angle.validated();
        self.points = self.points.clamp(0, 1_000_000_000_000);
        let stats = &mut self.stats;
        for total in [
            &mut stats.distance,
            &mut stats.duration,
            &mut stats.reverse,
            &mut stats.dive,
            &mut stats.best_altitude,
            &mut stats.best_speed,
            &mut stats.best_crash,
        ] {
            repair(total);
        }
        stats.bonus_points = stats.bonus_points.clamp(self.points, 1_000_000_000_000);
        for score in &mut stats.arcade_scores {
            *score = (*score).clamp(0, 1_000_000_000);
        }
    }
}

fn repair(value: &mut f64) {
    if !value.is_finite() || *value < 0.0 {
        *value = 0.0;
    }
}

/// What is owned and worn in one slot. Index 0 is always owned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locker {
    owned: Vec<bool>,
    equipped: usize,
}

impl Locker {
    fn new(slot: Slot) -> Self {
        let mut owned = vec![false; slot.len()];
        owned[0] = true;
        Self { owned, equipped: 0 }
    }

    pub fn owns(&self, index: usize) -> bool {
        self.owned.get(index).copied().unwrap_or(false)
    }

    pub fn equipped(&self) -> usize {
        self.equipped
    }

    /// Adds the item if needed and puts it on.
    pub(super) fn equip(&mut self, index: usize) {
        self.owned[index] = true;
        self.equipped = index;
    }

    fn validate(&mut self, slot: Slot) {
        self.owned.resize(slot.len(), false);
        self.owned[0] = true;
        if !self.owns(self.equipped) {
            self.equipped = 0;
        }
    }
}

/// `GAME_ID`: tells apart the games in the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunId {
    Active(u8),
    /// The ending was reached. It can be played on, but the ending won't pay again.
    Completed,
}

/// The best flight of the current game, `test_old_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    pub distance: f64,
    pub altitude: f64,
    pub duration: f64,
    pub speed: f64,
    pub destruction: f64,
}

/// One game in progress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: RunId,
    pub mode: GameMode,
    /// Set in Arcade only.
    pub budget: Option<Budget>,
    /// The day about to be flown. Can start at 0 or below with the misprinted calendar.
    pub day: i32,
    /// Days in a row without touching an obstacle.
    pub pacifist_days: i32,
    pub records: Records,
    pub cash: i64,
    pub ramp_length: u8,
    pub ramp_height: u8,
    pub fuel: u8,
    pub sleigh: Locker,
    pub glider: Locker,
    pub boost: Locker,
    pub payload: Locker,
    /// Health left of the five obstacles; 0 means a new one is built.
    pub obstacle_health: [f64; 5],
    /// How often each obstacle was destroyed.
    pub obstacles_destroyed: [u32; 5],
    /// `classicModeGoalBool`: the Classic or the pacifist goal was reached.
    pub goal_reached: bool,
    /// By challenge index; always [`CHALLENGE_COUNT`] long.
    pub challenges: Vec<bool>,
}

impl Run {
    /// `loadGame(-1)`
    pub(super) fn new(id: RunId, mode: GameMode, first_day: i32) -> Self {
        Self {
            id,
            mode,
            budget: None,
            day: first_day,
            pacifist_days: 0,
            records: Records::default(),
            cash: 0,
            ramp_length: 0,
            ramp_height: 0,
            fuel: 0,
            sleigh: Locker::new(Slot::Sleigh),
            glider: Locker::new(Slot::Glider),
            boost: Locker::new(Slot::Boost),
            payload: Locker::new(Slot::Payload),
            obstacle_health: [0.0; 5],
            obstacles_destroyed: [0; 5],
            goal_reached: false,
            challenges: vec![false; CHALLENGE_COUNT],
        }
    }

    pub fn locker(&self, slot: Slot) -> &Locker {
        match slot {
            Slot::Sleigh => &self.sleigh,
            Slot::Glider => &self.glider,
            Slot::Boost => &self.boost,
            Slot::Payload => &self.payload,
        }
    }

    pub(super) fn locker_mut(&mut self, slot: Slot) -> &mut Locker {
        match slot {
            Slot::Sleigh => &mut self.sleigh,
            Slot::Glider => &mut self.glider,
            Slot::Boost => &mut self.boost,
            Slot::Payload => &mut self.payload,
        }
    }

    pub fn upgrade_level(&self, upgrade: Upgrade) -> u8 {
        match upgrade {
            Upgrade::RampLength => self.ramp_length,
            Upgrade::RampHeight => self.ramp_height,
            Upgrade::Fuel => self.fuel,
        }
    }

    pub(super) fn set_upgrade_level(&mut self, upgrade: Upgrade, level: u8) {
        match upgrade {
            Upgrade::RampLength => self.ramp_length = level,
            Upgrade::RampHeight => self.ramp_height = level,
            Upgrade::Fuel => self.fuel = level,
        }
    }

    pub fn challenges_done(&self) -> u32 {
        self.challenges.iter().map(|&done| u32::from(done)).sum()
    }

    /// Health loses its fraction when a game is loaded, because the original reads the list with
    /// `parseInt` (L2323). An obstacle with less than 1 left is therefore rebuilt.
    pub(super) fn after_loading(&mut self) {
        for health in &mut self.obstacle_health {
            *health = health.trunc();
        }
    }

    /// Repairs a deserialized game.
    fn validate(&mut self) {
        // Far beyond any real game, but far from overflowing.
        self.day = self.day.clamp(-1_000_000, 1_000_000);
        self.pacifist_days = self.pacifist_days.clamp(-1, 1_000_000);
        self.cash = self.cash.clamp(-1_000_000_000_000, 1_000_000_000_000);
        for upgrade in Upgrade::ALL {
            let level = self.upgrade_level(upgrade).min(MAX_UPGRADE_LEVEL);
            self.set_upgrade_level(upgrade, level);
        }
        for slot in Slot::ALL {
            self.locker_mut(slot).validate(slot);
        }
        for health in &mut self.obstacle_health {
            repair(health);
        }
        let records = &mut self.records;
        for record in [
            &mut records.distance,
            &mut records.altitude,
            &mut records.duration,
            &mut records.speed,
            &mut records.destruction,
        ] {
            repair(record);
        }
        self.challenges.resize(CHALLENGE_COUNT, false);
        for challenge in &CHALLENGES {
            if !challenge.available_in(self.mode) {
                self.challenges[challenge.index] = false;
            }
        }
    }
}

/// Date and time of a save. The app has to supply it, as this crate has no clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timestamp {
    pub year: u16,
    /// 1 to 12
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Like the original without leading zeros: "7 March 2011  9:5".
impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let month = MONTHS[usize::from(self.month.clamp(1, 12)) - 1];
        write!(
            f,
            "{} {month} {}  {}:{}",
            self.day, self.year, self.hour, self.minute
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedGame {
    pub saved_at: Timestamp,
    pub run: Run,
}

/// The whole save, ready for serde. Always goes through [`SaveFile::validated`] when read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveFile {
    pub version: u32,
    pub profile: Profile,
    pub games: [Option<SavedGame>; SAVE_SLOTS],
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            profile: Profile::default(),
            games: [None, None, None, None],
        }
    }
}

impl SaveFile {
    /// Makes any deserialized save safe to play.
    pub fn validated(mut self) -> Self {
        self.version = SAVE_VERSION;
        self.profile.validate();
        for game in &mut self.games {
            // Arcade is never saved to a file, so such an entry can't be continued.
            if game
                .as_ref()
                .is_some_and(|saved| saved.run.mode == GameMode::Arcade)
            {
                *game = None;
            }
            if let Some(saved) = game {
                saved.run.validate();
            }
        }
        self
    }
}

/// One file as the save and load windows list it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotView {
    pub slot: usize,
    /// "story", "classic" or " Empty".
    pub mode: &'static str,
    /// E.g. "Day 12"; empty without a game.
    pub day: String,
    /// E.g. "350 $"; empty without a game.
    pub cash: String,
    /// The date, or what an empty file is for.
    pub date: String,
    pub completed: bool,
    pub empty: bool,
}

/// Which window lists the files; only the text of an empty one differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotList {
    Save,
    Load,
}

impl SlotView {
    pub(super) fn new(slot: usize, saved: Option<&SavedGame>, list: SlotList) -> Self {
        match saved {
            Some(SavedGame { saved_at, run }) => Self {
                slot,
                mode: match run.mode {
                    GameMode::Story => "story",
                    GameMode::Classic => "classic",
                    GameMode::Arcade => "arcade",
                },
                day: format!("Day {}", run.day),
                cash: format!("{} $", run.cash),
                date: saved_at.to_string(),
                completed: run.id == RunId::Completed,
                empty: false,
            },
            None => Self {
                slot,
                mode: " Empty",
                day: String::new(),
                cash: String::new(),
                date: match (slot, list) {
                    (AUTO_SAVE_SLOT, _) => "File reserved for auto-save",
                    (_, SlotList::Save) => "Click to save on this file",
                    (_, SlotList::Load) => "File is empty",
                }
                .to_owned(),
                completed: false,
                empty: true,
            },
        }
    }
}
