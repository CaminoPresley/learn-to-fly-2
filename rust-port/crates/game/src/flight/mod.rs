//! The flight: from the ramp to the end of the day.
//!
//! `game_core::flight` decides what happens, 30 times per second. This module feeds it with input
//! (`tick`), plays its `sound`, and draws every frame somewhere between the last two ticks: `world`
//! has everything outside, `rig` the player, `hud` the instruments. They list what they want to see
//! on a [`Paint`], which `paint` turns into sprites.

mod demo;
mod hud;
mod paint;
mod rig;
mod sound;
mod view;
mod world;

pub use demo::fly_day;

use bevy::window::PrimaryWindow;
use game_core::{
    flight::{ControlMode, Event, Flight, Input, Point, Rng},
    meta::options::{Control, KeyCode as FlashKey},
};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    kit::{input::ReadInput, prelude::*, sound::FlightMusic, sound::Sfx},
    story::{Overlay, Secret},
};
use paint::{Paint, Pool, Sprites, Texts};
use sound::Loop;
use view::{View, vec};

pub struct FlightPlugin;

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Struck>()
            .add_plugins(demo::plugin)
            .add_systems(OnEnter(Route::Flight), take_off)
            .add_systems(PreUpdate, remember_keys.after(ReadInput))
            .add_systems(FixedUpdate, tick.run_if(in_state(Route::Flight)))
            .add_systems(Update, draw);
    }
}

/// The flight that is shown. It stays after the end, as the results lie over its last frame.
#[derive(Resource)]
struct Playback {
    /// The tick before `now`.
    prev: Flight,
    now: Flight,
    /// Time goes on. While it doesn't, `now` is shown.
    running: bool,
    lip: String,
    extras: hud::Extras,
    /// `flashmc`: its level and the ticks it has been playing.
    flash: Option<(u8, f32)>,
    rings: Vec<Ring>,
    haze: f64,
    rng: Rng,
}

/// Shock wave of an explosion.
struct Ring {
    at: Vec2,
    old_at: Vec2,
    age: u32,
    scale: f32,
}

impl Playback {
    fn new(flight: Flight, seed: u64) -> Self {
        Self {
            prev: flight.clone(),
            running: false,
            lip: world::lip_art(&flight),
            now: flight,
            extras: hud::Extras::default(),
            flash: None,
            rings: Vec::new(),
            haze: 0.0,
            rng: Rng::new(seed),
        }
    }

    /// One tick of the core and of what only exists on screen.
    fn advance(&mut self, input: &Input) {
        self.prev.clone_from(&self.now);
        self.now.tick(input);
        let view = View {
            prev: &self.prev,
            now: &self.now,
            t: 1.0,
        };
        let shift = view.shift();
        self.haze += world::haze_step(view);
        self.extras.tick(&self.now, &mut self.rng);
        for ring in &mut self.rings {
            ring.age += 1;
            ring.old_at = ring.at;
            ring.at += shift;
        }
        self.rings.retain(|ring| ring.age < Ring::LENGTH);
        for event in self.now.events() {
            match event {
                Event::Flash(level) => self.flash = Some((*level, 0.0)),
                Event::Explosion => {
                    let at = vec(self.now.player().point());
                    let scale = match self.now.config().payload.index {
                        7 => 3.0,
                        6 => 1.6,
                        _ => 1.0,
                    };
                    self.rings.push(Ring {
                        at,
                        old_at: at,
                        age: 0,
                        scale,
                    });
                }
                _ => {}
            }
        }
        // The relaunch out of the grave is a cut, not a movement.
        if self.now.events().contains(&Event::SecretRiseLaunch) {
            self.prev.clone_from(&self.now);
        }
    }
}

impl Ring {
    /// Three ticks for each of the six frames.
    const LENGTH: u32 = 18;
}

fn take_off(
    mut commands: Commands,
    session: Res<Session>,
    prepared: Option<Res<demo::Prepared>>,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
) {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |time| time.as_nanos() as u64);
    let playback = match prepared {
        // The first flight of a developer scene.
        Some(prepared) => {
            commands.remove_resource::<demo::Prepared>();
            prepared.start()
        }
        None => Playback::new(Flight::new(session.flight_config(), seed), seed),
    };
    let mut names = world::art_prefixes(&playback.now, &playback.lip);
    names.extend(rig::art_prefixes(&playback.now));
    names.extend(["effects/", "hud/"].map(str::to_owned));
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    store.prefetch(&names, &mut images);
    commands.insert_resource(playback);
}

/// What was pressed since the last tick. A tap can be shorter than one.
#[derive(Resource, Default)]
struct Struck {
    boost: bool,
    any_key: bool,
}

fn remember_keys(
    mut struck: ResMut<Struck>,
    keys: Res<Keys>,
    pointer: Res<Pointer>,
    session: Res<Session>,
    modals: Query<(), With<Modal>>,
    hotspots: Query<&Hotspot>,
) {
    // Keys for a window are not meant for the flight behind it.
    if !modals.is_empty() || session.tutorial().is_some() {
        *struck = Struck::default();
        return;
    }
    let options = session.options();
    // Escape opens the options.
    struck.any_key |= keys.struck().any(|key| key != FlashKey(27));
    struck.boost |= keys.control_struck(&options.keys, Control::Boost);
    if options.control == ControlMode::Mouse && pointer.pressed {
        // The original also boosted when the menu or mute button was clicked.
        struck.boost |= !hotspots.iter().any(|hotspot| hotspot.over);
    }
}

fn tick(
    mut commands: Commands,
    mut playback: ResMut<Playback>,
    mut session: ResMut<Session>,
    mut struck: ResMut<Struck>,
    mut curtain: ResMut<Curtain>,
    keys: Res<Keys>,
    pointer: Res<Pointer>,
    modals: Query<(), With<Modal>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut loops: Query<(Entity, &Loop, &mut Sfx)>,
    mut music: Query<&mut FlightMusic>,
    secrets: Query<(), With<Secret>>,
) {
    let playback = &mut *playback;
    let over = playback.now.result().is_some();
    // Nobody steers while another window has the focus.
    let focused = windows.iter().all(|window| window.focused);
    let free = modals.is_empty() && session.tutorial().is_none() && focused && curtain.is_open();
    // Once the curtain closes for a cutscene there is no way back.
    playback.running = !over && (free || playback.now.fade().is_some());
    if !playback.running {
        sound::pause(&mut loops);
        return;
    }

    let struck = std::mem::take(&mut *struck);
    let options = session.options();
    let by_mouse = options.control == ControlMode::Mouse;
    let held = |control| keys.control_held(&options.keys, control);
    let input = Input {
        left: held(Control::Left),
        right: held(Control::Right),
        boost: held(Control::Boost) || (by_mouse && pointer.down),
        boost_pressed: struck.boost,
        key_pressed: struck.any_key,
        mouse: by_mouse.then(|| Point::new(pointer.at.x.into(), pointer.at.y.into())),
    };
    playback.advance(&input);

    let flight = &playback.now;
    sound::play(&mut commands, flight);
    sound::follow(&mut commands, flight, &mut loops, &mut music, &secrets);
    for event in flight.events() {
        match event {
            Event::FadeTo(_) => curtain.close_early(),
            Event::PlanetCrusher => commands.trigger(Overlay::PlanetCrusher),
            Event::SecretRise => commands.trigger(Overlay::Rise),
            Event::SecretRob => commands.trigger(Overlay::Rob),
            _ => {}
        }
    }
    session.observe_flight(flight.stats(), flight.events());
    if let Some(result) = flight.result() {
        if let Err(why) = session.finish_flight(&result) {
            error!("the day can't end: {why}");
        }
        playback.running = false;
    }
}

/// `flashmc`: peak opacity and length in ticks for each level.
const FLASHES: [(f32, f32); 5] = [
    (0.45, 10.0),
    (0.65, 17.0),
    (0.85, 23.0),
    (1.0, 40.0),
    (1.0, 107.0),
];

/// Opacity of a flash; `None` once it is over.
fn flash_alpha(level: u8, age: f32) -> Option<f32> {
    let (peak, length) = FLASHES[usize::from(level.clamp(1, 5)) - 1];
    let left = 1.0 - age / length;
    (left > 0.0).then(|| peak * left.powf(1.6))
}

fn draw(
    mut commands: Commands,
    playback: Option<ResMut<Playback>>,
    route: Res<State<Route>>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time<Real>>,
    pointer: Res<Pointer>,
    modals: Query<(), With<Modal>>,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
    mut pool: Local<Pool>,
    mut sprites: Sprites,
    mut texts: Texts,
) {
    let mut paint = Paint::default();
    let shown = matches!(route.get(), Route::Flight | Route::Results);
    if let Some(mut playback) = playback.filter(|_| shown) {
        let playback = &mut *playback;
        let view = View {
            prev: &playback.prev,
            now: &playback.now,
            t: if playback.running {
                fixed.overstep_fraction()
            } else {
                1.0
            },
        };
        world::paint(&mut paint, view, &playback.lip, playback.haze);
        rig::paint(&mut paint, view, Some(pointer.at));
        paint.layer(world::depth::EFFECTS + 4.0);
        for ring in &playback.rings {
            let age = view.age(ring.age + 1);
            paint
                .picture("effects/shockwave.png", ring.old_at.lerp(ring.at, view.t))
                .frame((age / 3.0) as usize)
                .scale(Vec2::splat(ring.scale));
        }
        hud::paint(&mut paint, view, &playback.extras);
        if let Some((level, age)) = &mut playback.flash {
            if let Some(alpha) = flash_alpha(*level, *age) {
                paint.layer(layer::RESULTS - 10.0);
                let stage = Rect::from_corners(Vec2::ZERO, STAGE);
                paint.fill(stage, Color::srgba(1.0, 1.0, 1.0, alpha));
                // It also has to go away over the results, where the flight stands still.
                if modals.is_empty() {
                    *age += time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
                }
            } else {
                playback.flash = None;
            }
        }
    }
    pool.show(
        paint,
        &mut commands,
        &mut store,
        &mut images,
        &mut sprites,
        &mut texts,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flashes_grow_with_their_level_and_end() {
        for level in 1..5 {
            assert!(flash_alpha(level, 1.0) < flash_alpha(level + 1, 1.0));
        }
        assert_eq!(flash_alpha(1, 10.0), None);
        assert!(flash_alpha(5, 100.0).is_some());
    }
}
