//! The layer every screen is built on. `use crate::kit::prelude::*;` brings in all of it,
//! bevy's prelude included. Don't import `bevy::prelude::*` next to it: some names exist in both.
//!
//! **Screens.** [`Session`] holds the rules (`game_core::meta::Game`). Screens never switch by
//! themselves: call a method such as `session.ready()`, and [`Route`] follows `session.screen()`
//! with the original's transition in between. Spawn a screen in `OnEnter(Route::Shop)` and give
//! every root entity `DespawnOnExit(Route::Shop)`.
//!
//! **Coordinates.** Flash pixels on a 640x480 stage, y down. [`at`] places a root entity, [`rel`]
//! a child, [`turned`] rotates clockwise in degrees. z decides what is in front; see [`layer`].
//!
//! **Drawing.** [`Picture`] shows a file from `assets/art` at its size and anchor from the index,
//! [`Label`] is text. `art::info("hud/panel-1.png").text_box("fuel")`
//! reads the index' layout data, and `Label::in_box` fills such a box.
//!
//! **Input.** [`button`] makes a button from a strip of idle/over/down/disabled frames; observe
//! [`Clicked`] on it. [`Hotspot`] alone is an invisible one. While an entity with [`Modal`] exists,
//! only hotspots at the same z or above it react, and the flight stands still. What else runs by
//! itself asks [`Attention`] whether it may. [`Keys`] has the keyboard in Flash key codes,
//! [`Pointer`] the mouse in stage pixels.
//!
//! **Sound.** `commands.play_sfx("cash")` and the other methods of [`SoundCommands`]. The music of a
//! screen starts by itself, except in the main menu, where the title slam starts it.
//!
//! **Opening the options** (system button, Escape): `commands.trigger(OpenOptions)`. The menus
//! module answers it with a [`Modal`] window.

pub mod art;
pub mod button;
pub mod input;
pub mod route;
pub mod save;
pub mod sound;
pub mod stage;
pub mod text;

use bevy::{ecs::system::SystemParam, prelude::*};
use game_core::meta::Game;

use button::Modal;
use input::Focus;
use route::{Curtain, Route};
use stage::layer;

/// One module's worth of imports for screens.
pub mod prelude {
    pub use super::art::{self, ArtStore, Picture};
    pub use super::button::{Clicked, Entered, Hotspot, Left, Modal, button};
    pub use super::input::{Keys, Pointer};
    pub use super::route::{Curtain, Route};
    pub use super::sound::{SfxBoost, SoundCommands};
    pub use super::stage::{STAGE, TICKS_PER_SECOND, at, layer, rel, turned};
    pub use super::text::{Align, Font, Label, TextBox, Valign};
    pub use super::{Attention, OpenOptions, Session, free_to_play};
    pub use bevy::prelude::*;
}

/// The rules and all state outside the flight. Read it, call its methods, and the rest follows.
#[derive(Resource, Deref, DerefMut)]
pub struct Session(pub Game);

/// Asks for the options window, which also pauses the flight.
#[derive(Event)]
pub struct OpenOptions;

/// Run condition: a window is open that everything else waits for.
pub fn modal_open(modals: Query<(), With<Modal>>) -> bool {
    !modals.is_empty()
}

/// May something that runs by itself go on, so that the player misses nothing?
///
/// It reads the [`Session`]; a system that changes that takes it in a `ParamSet` or has
/// [`free_to_play`] as its run condition.
#[derive(SystemParam)]
pub struct Attention<'w, 's> {
    focus: Res<'w, Focus>,
    session: Res<'w, Session>,
    route: Res<'w, State<Route>>,
    curtain: Res<'w, Curtain>,
    // Not the global one, which a new window gets only at the end of its first frame.
    modals: Query<'w, 's, &'static Transform, With<Modal>>,
}

impl Attention<'_, '_> {
    /// Is the player looking at what lies at `z`? Not in another window, during a transition, or
    /// with a window or tutorial in front.
    pub fn is_on(&self, z: f32) -> bool {
        self.focus.0
            && self.curtain.is_open()
            // The curtain starts to close only at the end of the frame that changed the screen.
            && *self.route.get() == Route::from(self.session.screen())
            && (z >= layer::TUTORIAL || self.session.tutorial().is_none())
            && self.modals.iter().all(|modal| modal.translation.z <= z)
    }
}

/// Run condition for a screen itself, see [`Attention`].
pub fn free_to_play(attention: Attention) -> bool {
    attention.is_on(layer::WORLD)
}

pub struct KitPlugin;

impl Plugin for KitPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            stage::plugin,
            art::plugin,
            text::plugin,
            input::plugin,
            button::plugin,
            sound::plugin,
            save::plugin,
            route::plugin,
        ));
    }
}
