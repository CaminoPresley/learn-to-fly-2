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
//! [`Animate`] plays its frames, [`Label`] is text. `art::info("hud/panel-1.png").text_box("fuel")`
//! reads the index' layout data, and `Label::in_box` fills such a box.
//!
//! **Input.** [`button`] makes a button from a strip of idle/over/down/disabled frames; observe
//! [`Clicked`] on it. [`Hotspot`] alone is an invisible one. While an entity with [`Modal`] exists,
//! only hotspots at the same z or above it react, and the flight stands still. [`Keys`] has the
//! keyboard in Flash key codes, [`Pointer`] the mouse in stage pixels.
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

use bevy::prelude::*;
use game_core::meta::Game;

/// One module's worth of imports for screens. Not every screen needs every name.
#[allow(unused_imports)]
pub mod prelude {
    pub use super::art::{self, Animate, ArtStore, Picture, Play};
    pub use super::button::{Clicked, Entered, Hotspot, Left, Modal, Pressed, button};
    pub use super::input::{Keys, Pointer};
    pub use super::route::{Curtain, Route};
    pub use super::sound::{SfxBoost, SoundCommands};
    pub use super::stage::{Canvas, STAGE, TICKS_PER_SECOND, at, layer, rel, turned};
    pub use super::text::{Align, Font, Label, TextBox, Valign};
    pub use super::{OpenOptions, Session, modal_open};
    pub use bevy::prelude::*;
}

/// The rules and all state outside the flight. Read it, call its methods, and the rest follows.
#[derive(Resource, Deref, DerefMut)]
pub struct Session(pub Game);

/// Asks for the options window, which also pauses the flight.
#[derive(Event)]
pub struct OpenOptions;

/// Run condition: a window is open that everything else waits for.
pub fn modal_open(modals: Query<(), With<button::Modal>>) -> bool {
    !modals.is_empty()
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
