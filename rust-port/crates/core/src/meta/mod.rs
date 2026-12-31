//! Everything in Learn to Fly 2 around the flight: menus, shops, days, rewards, saves.
//!
//! [`Game`] holds all state and has one method per thing the player can do. A UI reads the state,
//! calls those methods, and never needs to know a rule. A method that isn't possible right now
//! changes nothing and returns a [`Refusal`].
//!
//! A day in short:
//! 1. [`Game::flight_config`] gives the input for the simulation.
//! 2. After every tick, [`Game::observe_flight`] checks medals and challenges.
//! 3. [`Game::finish_flight`] settles the day and moves on to the results or a cutscene.
//!
//! Things to pick up after any call: [`Game::take_popups`] (earned medals, challenges and Bonus
//! Points), [`Game::tutorial`] (pause and show it) and [`Game::take_save_request`] (write
//! [`Game::save_file`] to disk).

pub mod bonus;
pub mod cash;
pub mod catalog;
pub mod challenges;
mod day;
pub mod equipment;
mod game;
pub mod medals;
pub mod options;
pub mod results;
pub mod save;
mod shop;
pub mod story;
pub mod text;

pub use game::{DayNote, Game, MapBoard, Music, Popup, Refusal, Screen};
pub use save::{Profile, Run, SaveFile, Timestamp};
pub use shop::{BonusAction, BonusCard, ChallengeCard, Purchase, UpgradePreview};

use crate::flight::rng::Rng;

/// Turns an already rounded result into a whole number. NaN and infinity become 0, as the results
/// screen does (`results.as`, "prevent NaN").
fn whole(value: f64) -> i64 {
    if value.is_finite() { value as i64 } else { 0 }
}

/// One of `0..len` at random.
fn pick(rng: &mut Rng, len: usize) -> usize {
    (rng.random() * len as f64) as usize
}
