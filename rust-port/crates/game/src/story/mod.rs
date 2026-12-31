//! Cutscenes, results, endings, tutorials and the medal, challenge and Bonus Point banners.
//!
//! - `board` is the language of the cutscenes, `scenes` the cutscenes themselves and `player` what
//!   shows them.
//! - `results`, `ending`: the screens after a flight and after winning.
//! - `popups`, `tutorial`: what comes up over any other screen.
//! - `secrets`: what interrupts a flight, see [`Overlay`].

mod board;
mod demo;
mod ending;
mod player;
mod popups;
mod results;
mod scenes;
mod secrets;
mod tutorial;

use bevy::ecs::system::SystemParam;
use game_core::meta::options::KeyCode as FlashKey;

use crate::kit::prelude::*;
pub use secrets::Secret;

/// Something that plays over the flight. Trigger it when the matching core event occurs.
///
/// The sounds of the two secrets are core events of their own; only the Planet Crusher brings its
/// own sound.
#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// `Event::PlanetCrusher`: covers the stage while the flight stands still.
    PlanetCrusher,
    /// `Event::SecretRise`
    Rise,
    /// `Event::SecretRob`
    Rob,
}

pub struct StoryPlugin;

impl Plugin for StoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            player::plugin,
            results::plugin,
            ending::plugin,
            popups::plugin,
            tutorial::plugin,
            secrets::plugin,
            demo::plugin,
        ));
    }
}

/// On a [`stage_wide`] hotspot: a click anywhere, or the space bar, goes on.
#[derive(Component)]
struct GoesOn;

/// Reacts to clicks everywhere except where a button lies above it.
fn stage_wide(z: f32) -> impl Bundle {
    (
        GoesOn,
        Hotspot::new(0.0, 0.0, STAGE.x, STAGE.y),
        at(0.0, 0.0, z),
    )
}

/// `_root.onMouseDown` and `skipScene`, which the space bar calls (`Main timeline.as` L4344).
#[derive(SystemParam)]
struct GoOn<'w, 's> {
    pointer: Res<'w, Pointer>,
    keys: Res<'w, Keys>,
    curtain: Res<'w, Curtain>,
    hotspots: Query<'w, 's, &'static Hotspot, With<GoesOn>>,
    modals: Query<'w, 's, (), With<Modal>>,
}

impl GoOn<'_, '_> {
    fn asked(&self) -> bool {
        const SPACE: FlashKey = FlashKey(32);
        let clicked = self.pointer.pressed && self.hotspots.iter().any(|hotspot| hotspot.over);
        let typed = self.keys.just_pressed().any(|key| key == SPACE)
            && self.modals.is_empty()
            && self.curtain.is_open();
        clicked || typed
    }
}

/// 0 to 1 while `time` runs from `from` over `length`.
fn progress(time: f32, from: f32, length: f32) -> f32 {
    ((time - from) / length).clamp(0.0, 1.0)
}

/// Shoots past 1 and settles there.
fn overshoot(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + t * t * (2.7 * t + 1.7)
}
