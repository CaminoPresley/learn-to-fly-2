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
mod stock;
mod view;
mod world;

pub use demo::fly_day;

use game_core::{
    flight::{ControlMode, Event, Flight, Input, Point, Rng},
    meta::options::{Control, KeyCode as FlashKey, Quality},
};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    kit::{
        input::{Focus, ReadInput},
        prelude::*,
        sound::{FlightMusic, Sfx},
    },
    story::{Overlay, Secret},
};
use paint::{Paint, Pool, Sprites, Texts};
use sound::Loop;
use stock::Stock;
use view::{View, vec};

pub struct FlightPlugin;

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Struck>()
            .add_plugins(demo::plugin)
            .add_systems(OnEnter(Route::Flight), take_off)
            .add_systems(PreUpdate, remember_keys.after(ReadInput))
            .add_systems(
                FixedUpdate,
                (watch, tick, fetch_art)
                    .chain()
                    .run_if(in_state(Route::Flight)),
            )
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
    /// The pictures for the start have been there. Without transitions nothing else waits for them.
    ready: bool,
    stock: Stock,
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
            ready: false,
            stock: Stock::default(),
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
    let mut playback = match prepared {
        // The first flight of a developer scene.
        Some(prepared) => {
            commands.remove_resource::<demo::Prepared>();
            prepared.start()
        }
        None => Playback::new(Flight::new(session.flight_config(), seed), seed),
    };
    playback
        .stock
        .open(&playback.now, &playback.lip, &mut store, &mut images);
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
    // Escape opens the options, and Alt is half of a shortcut.
    const NOT_MEANT: [FlashKey; 2] = [FlashKey(27), FlashKey(18)];
    struck.any_key |= keys.struck().any(|key| !NOT_MEANT.contains(&key));
    struck.boost |= keys.control_struck(&options.keys, Control::Boost);
    if options.control == ControlMode::Mouse && pointer.pressed {
        // The original also boosted when the menu or mute button was clicked.
        struck.boost |= !hotspots.iter().any(|hotspot| hotspot.over);
    }
}

/// Lets time go on or stand still, and follows the options.
fn watch(
    mut playback: ResMut<Playback>,
    attention: Attention,
    focus: Res<Focus>,
    session: Res<Session>,
    store: Res<ArtStore>,
) {
    let playback = &mut *playback;
    playback.ready |= store.is_ready();
    let flight = &playback.now;
    // Once the curtain closes for a cutscene there is no way back.
    let leaving = flight.fade().is_some() && focus.0;
    playback.running =
        playback.ready && flight.result().is_none() && (attention.is_on(layer::WORLD) || leaving);

    let control = session.options().control;
    if flight.config().control != control {
        playback.prev.set_control(control);
        playback.now.set_control(control);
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
    mut loops: Query<(Entity, &Loop, &mut Sfx)>,
    mut music: Query<&mut FlightMusic>,
    secrets: Query<(), With<Secret>>,
) {
    let playback = &mut *playback;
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

fn fetch_art(
    mut playback: ResMut<Playback>,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
) {
    let playback = &mut *playback;
    let shift = View {
        prev: &playback.prev,
        now: &playback.now,
        t: 1.0,
    }
    .shift();
    playback
        .stock
        .update(&playback.now, &playback.lip, shift, &mut store, &mut images);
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
    session: Res<Session>,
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
        let extras = session.options().quality != Quality::Low;
        let haze = extras.then_some(playback.haze);
        world::paint(&mut paint, view, &playback.lip, haze);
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
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn flashes_grow_with_their_level_and_end() {
        for level in 1..5 {
            assert!(flash_alpha(level, 1.0) < flash_alpha(level + 1, 1.0));
        }
        assert_eq!(flash_alpha(1, 10.0), None);
        assert!(flash_alpha(5, 100.0).is_some());
    }

    /// A flight that has just begun, and its world.
    fn world() -> World {
        let game = crate::dev::demo(&crate::dev::SceneArgs::default());
        let mut session = Session(game);
        session.ready().unwrap();
        session.launch().unwrap();
        let mut world = World::new();
        world.insert_resource(Playback::new(Flight::new(session.flight_config(), 3), 3));
        world.insert_resource(session);
        world.insert_resource(State::new(Route::Flight));
        world.insert_resource(Focus(true));
        world.init_resource::<Curtain>();
        world.insert_resource(ArtStore::immediate());
        world
    }

    fn runs(world: &mut World) -> bool {
        world.run_system_once(watch).unwrap();
        world.resource::<Playback>().running
    }

    #[test]
    fn time_stands_still_without_focus_and_behind_a_window() {
        let mut world = world();
        assert!(runs(&mut world));
        world.insert_resource(Focus(false));
        assert!(!runs(&mut world));
        world.insert_resource(Focus(true));
        let window = world.spawn((Modal, at(0.0, 0.0, layer::OPTIONS))).id();
        assert!(!runs(&mut world));
        world.despawn(window);
        assert!(runs(&mut world));
        // Nor during a transition.
        world.resource_mut::<Curtain>().close_early();
        assert!(!runs(&mut world));
    }

    #[test]
    fn a_change_of_controls_counts_at_once() {
        let mut world = world();
        for control in [ControlMode::Mouse, ControlMode::Keyboard] {
            world.resource_mut::<Session>().options_mut().control = control;
            runs(&mut world);
            let playback = world.resource::<Playback>();
            assert_eq!(playback.now.config().control, control);
            assert_eq!(playback.prev.config().control, control);
        }
    }

    /// Space closes a window and is the key for the boost.
    #[test]
    fn what_was_typed_for_a_window_does_not_boost() {
        let mut world = world();
        world.init_resource::<Pointer>();
        world.init_resource::<Struck>();
        let mut keys = Keys::default();
        keys.press(FlashKey::SPACE);
        world.insert_resource(keys);
        let window = world.spawn((Modal, at(0.0, 0.0, layer::OPTIONS))).id();
        world.run_system_once(remember_keys).unwrap();
        assert!(!world.resource::<Struck>().boost);
        world.despawn(window);
        world.run_system_once(remember_keys).unwrap();
        assert!(world.resource::<Struck>().boost);
        // Alt is the first half of Alt+Enter.
        world.insert_resource(Struck::default());
        world.resource_mut::<Keys>().press(FlashKey(18));
        world.run_system_once(remember_keys).unwrap();
        assert!(!world.resource::<Struck>().any_key);
    }

    #[test]
    fn it_starts_when_its_pictures_are_there() {
        let mut world = world();
        let (mut store, mut images) = (ArtStore::default(), Assets::default());
        store.prefetch(&["clouds/"], &mut images);
        world.insert_resource(store);
        assert!(!runs(&mut world));
        world.insert_resource(ArtStore::default());
        assert!(runs(&mut world));
        // What is fetched on the way does not stop it.
        let mut store = ArtStore::default();
        store.prefetch(&["clouds/"], &mut images);
        world.insert_resource(store);
        assert!(runs(&mut world));
    }
}
