//! Rules of Learn to Fly 2, ported from the ActionScript in `scripts/`. No engine code lives here.
//!
//! - [`flight`] runs one launch, frame by frame, from the top of the ramp to the end of the day.
//! - [`meta`] is everything between launches: equipment, economy, progression and saving.

pub mod flight;
pub mod meta;
