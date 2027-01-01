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

use crate::kit::{prelude::*, sound::Sfx};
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
        ))
        .add_systems(Update, free_to_play.pipe(hold_sounds));
    }
}

/// Forgets every banner. For the end of a game: what it earned is no news in the next one.
#[derive(Event)]
pub struct ForgetPopups;

/// The movies and secrets are timed to their sounds, so those have to wait with the picture.
fn hold_sounds(
    In(free): In<bool>,
    route: Res<State<Route>>,
    films: Query<(), Or<(With<player::Movie>, With<Secret>)>>,
    mut effects: Query<(Entity, &mut Sfx)>,
    music: Query<&AudioSink, Without<Sfx>>,
    mut held: Local<Option<Vec<Entity>>>,
) {
    let hold = !free && !films.is_empty();
    if hold && held.is_none() {
        // Only those that play now: the window that came up has sounds of its own.
        let mut waiting = Vec::new();
        for (entity, mut effect) in &mut effects {
            if !effect.paused {
                effect.paused = true;
                waiting.push(entity);
            }
        }
        *held = Some(waiting);
    } else if !hold && let Some(waiting) = held.take() {
        for entity in waiting {
            if let Ok((_, mut effect)) = effects.get_mut(entity) {
                effect.paused = false;
            }
        }
    }
    // The music of a flight goes on behind a window, as in the original.
    if *route.get() == Route::Cutscene {
        for sink in &music {
            if hold != sink.is_paused() {
                if hold {
                    sink.pause();
                } else {
                    sink.play();
                }
            }
        }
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

/// `_root.onMouseDown` and `skipScene`, which the space bar calls (`Main timeline.as` L4344). Only
/// ask while the screen is [`free_to_play`].
#[derive(SystemParam)]
struct GoOn<'w, 's> {
    pointer: Res<'w, Pointer>,
    keys: Res<'w, Keys>,
    hotspots: Query<'w, 's, &'static Hotspot, With<GoesOn>>,
}

impl GoOn<'_, '_> {
    fn asked(&self) -> bool {
        const SPACE: FlashKey = FlashKey(32);
        let clicked = self.pointer.pressed && self.hotspots.iter().any(|hotspot| hotspot.over);
        clicked || self.keys.just_pressed().any(|key| key == SPACE)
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

/// What the tests of the overlays share.
#[cfg(test)]
mod tests {
    use super::{secrets::tests::secret, *};
    use crate::{
        dev::{SceneArgs, demo},
        kit::input::Focus,
    };
    use bevy::{state::app::StatesPlugin, time::TimeUpdateStrategy};
    use game_core::meta::Game;
    use std::time::Duration;

    /// Without window, art and sound; each update is one tick.
    pub fn app(game: Game) -> App {
        let route = Route::from(game.screen());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / 30.0,
            )))
            .insert_resource(Session(game))
            .insert_resource(Focus(true))
            .init_resource::<Curtain>()
            .init_resource::<Pointer>()
            .init_resource::<Keys>()
            .insert_state(route);
        app
    }

    pub fn shop() -> Game {
        demo(&SceneArgs::default())
    }

    #[test]
    fn sounds_wait_with_what_they_belong_to() {
        let mut app = app(shop());
        app.add_systems(Update, free_to_play.pipe(hold_sounds));
        let world = app.world_mut();
        let film = world.spawn(secret()).id();
        let voice = world.spawn(Sfx::new("pop1")).id();
        let mut silent = Sfx::new("pop1");
        silent.paused = true;
        let silent = world.spawn(silent).id();
        let paused = |app: &App, sound| app.world().get::<Sfx>(sound).unwrap().paused;

        app.update();
        assert!(!paused(&app, voice));
        app.insert_resource(Focus(false));
        app.update();
        assert!(paused(&app, voice));
        let beep = app.world_mut().spawn(Sfx::new("beep1")).id();
        app.update();
        assert!(!paused(&app, beep));
        app.insert_resource(Focus(true));
        app.update();
        assert!(!paused(&app, voice));
        assert!(paused(&app, silent));

        app.world_mut().despawn(film);
        app.insert_resource(Focus(false));
        app.update();
        assert!(!paused(&app, voice));
    }
}
