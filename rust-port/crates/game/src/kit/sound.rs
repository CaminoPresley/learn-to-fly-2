//! Sound effects and music. File names and loudness come from `assets/audio/cues.json`.
use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, PlaybackMode, SampleRate, Source, Volume},
    platform::collections::HashMap,
    prelude::*,
    reflect::TypePath,
};
use game_core::meta::Music;
use serde::Deserialize;
use std::{
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use super::{Session, art::asset, button::Modal, input::Focus, stage::TICKS_PER_SECOND};

#[derive(Deserialize)]
struct Cue {
    cue: String,
    file: String,
    /// `volumeMult` for effects. For music it already contains the factors that
    /// [`Options`](game_core::meta::options::Options) applies.
    volume: f32,
}

static CUES: LazyLock<HashMap<String, Cue>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct File {
        cues: Vec<Cue>,
    }
    let file: File =
        serde_json::from_slice(asset("audio/cues.json").expect("the cue list is embedded"))
            .expect("the cue list is valid");
    file.cues
        .into_iter()
        .map(|cue| (cue.cue.clone(), cue))
        .collect()
});

/// The app runs without sound, for screenshots.
#[derive(Resource)]
pub struct Silent;

/// `SFX_MULT`: louder effects during cutscenes. Set when a cutscene starts.
#[derive(Resource)]
pub struct SfxBoost(pub f32);

/// A sound effect that is playing. Loops can be controlled through it: change `gain` or `paused`,
/// or despawn the entity to stop it. They also pause while a window is open or the game has lost
/// the focus.
#[derive(Component, Clone, Debug)]
pub struct Sfx {
    pub cue: String,
    pub gain: f32,
    pub paused: bool,
    looped: bool,
    /// Started in this frame.
    fresh: bool,
    age: f32,
}

impl Sfx {
    pub fn new(cue: &str) -> Self {
        Self {
            cue: cue.to_owned(),
            gain: 1.0,
            paused: false,
            looped: false,
            fresh: true,
            age: 0.0,
        }
    }

    pub fn looped(mut self) -> Self {
        self.looped = true;
        self
    }

    pub fn gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }
}

/// Music on one of the channels.
#[derive(Component, Debug)]
struct Track {
    channel: u8,
    gain: f32,
    /// Gain to fade to, and the change per tick.
    fade: (f32, f32),
}

/// The three layers of the flight music. The flight sets how loud each one is, 0 to 1.
#[derive(Component, Clone, Debug)]
pub struct FlightMusic {
    pub mix: [f32; 3],
    levels: Levels,
}

type Levels = Arc<[AtomicU32; 3]>;

#[derive(Event)]
struct PlayTrack {
    channel: u8,
    name: String,
    looped: bool,
}

#[derive(Event)]
struct FadeTrack {
    channel: u8,
    gain: f32,
    ticks: f32,
}

#[derive(Event)]
struct StopMusic;

#[derive(Event)]
struct StopSfx;

#[derive(Event)]
struct PlayScreenMusic;

/// What a screen can do with sound. The names are those in `cues.json`.
pub trait SoundCommands {
    /// Plays an effect once.
    fn play_sfx(&mut self, cue: &str);
    /// Plays an effect once with its own loudness (`volumeMult`).
    fn play_sfx_with(&mut self, cue: &str, gain: f32);
    /// Starts an effect that repeats until the entity is despawned; see [`Sfx`].
    fn loop_sfx(&mut self, cue: &str, gain: f32) -> Entity;
    /// `stopSfx`. What started in this frame plays on: it is the sound of the click that led to a
    /// new screen.
    fn stop_sfx(&mut self);
    /// Plays music on channel 0 in place of what plays there.
    fn play_music(&mut self, name: &str, looped: bool);
    /// Music on another channel, such as the previews in the Bonus Shop.
    fn play_music_on(&mut self, channel: u8, name: &str, looped: bool);
    /// Fades a channel to `gain` (0 to 1) within so many ticks.
    fn fade_music(&mut self, channel: u8, gain: f32, ticks: f32);
    /// `stopBgm`
    fn stop_music(&mut self);
    /// Starts what `session.music()` asks for. Happens by itself, except in the main menu.
    fn play_screen_music(&mut self);
}

impl SoundCommands for Commands<'_, '_> {
    fn play_sfx(&mut self, cue: &str) {
        self.spawn(Sfx::new(cue));
    }

    fn play_sfx_with(&mut self, cue: &str, gain: f32) {
        self.spawn(Sfx::new(cue).gain(gain));
    }

    fn loop_sfx(&mut self, cue: &str, gain: f32) -> Entity {
        self.spawn(Sfx::new(cue).gain(gain).looped()).id()
    }

    fn stop_sfx(&mut self) {
        self.trigger(StopSfx);
    }

    fn play_music(&mut self, name: &str, looped: bool) {
        self.play_music_on(0, name, looped);
    }

    fn play_music_on(&mut self, channel: u8, name: &str, looped: bool) {
        self.trigger(PlayTrack {
            channel,
            name: name.to_owned(),
            looped,
        });
    }

    fn fade_music(&mut self, channel: u8, gain: f32, ticks: f32) {
        self.trigger(FadeTrack {
            channel,
            gain,
            ticks,
        });
    }

    fn stop_music(&mut self) {
        self.trigger(StopMusic);
    }

    fn play_screen_music(&mut self) {
        self.trigger(PlayScreenMusic);
    }
}

#[derive(Resource, Default)]
struct Sources(HashMap<String, Handle<AudioSource>>);

impl Sources {
    fn get(&mut self, cue: &str, assets: &mut Assets<AudioSource>) -> Option<Handle<AudioSource>> {
        if let Some(handle) = self.0.get(cue) {
            return Some(handle.clone());
        }
        let Some(source) = source(cue) else {
            error!("no sound {cue:?} in the cue list");
            return None;
        };
        let handle = assets.add(source);
        self.0.insert(cue.to_owned(), handle.clone());
        Some(handle)
    }
}

fn source(cue: &str) -> Option<AudioSource> {
    let bytes = asset(&format!("audio/{}", CUES.get(cue)?.file))?;
    Some(AudioSource {
        bytes: bytes.into(),
    })
}

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(SfxBoost(1.0));
    app.add_observer(stop_sfx).add_systems(First, grow_old);
    if app.world().contains_resource::<Silent>() {
        app.add_systems(
            Last,
            |mut commands: Commands, sounds: Query<(Entity, &Sfx)>| {
                for (entity, sound) in &sounds {
                    if !sound.looped {
                        commands.entity(entity).try_despawn();
                    }
                }
            },
        );
        return;
    }
    app.init_resource::<Sources>()
        .add_audio_source::<Layers>()
        .add_observer(start_sfx)
        .add_observer(start_track)
        .add_observer(start_screen_music)
        .add_observer(|fade: On<FadeTrack>, mut tracks: Query<&mut Track>| {
            for mut track in &mut tracks {
                if track.channel == fade.channel {
                    let step = (fade.gain - track.gain).abs() / fade.ticks.max(1.0);
                    track.fade = (fade.gain, step);
                }
            }
        })
        .add_observer(
            |_: On<StopMusic>,
             mut commands: Commands,
             playing: Query<Entity, Or<(With<Track>, With<FlightMusic>)>>| {
                for entity in &playing {
                    commands.entity(entity).try_despawn();
                }
            },
        )
        .add_systems(PostUpdate, (mix_sfx, mix_music, mix_flight_music));
}

fn stop_sfx(_: On<StopSfx>, mut commands: Commands, playing: Query<(Entity, &Sfx)>) {
    for (entity, sfx) in &playing {
        if sfx.looped || !sfx.fresh {
            commands.entity(entity).try_despawn();
        }
    }
}

fn grow_old(mut sounds: Query<&mut Sfx>) {
    for mut sfx in &mut sounds {
        sfx.fresh = false;
    }
}

fn sfx_volume(session: &Session, boost: f32, sfx: &Sfx) -> Volume {
    let own = CUES.get(&sfx.cue).map_or(1.0, |cue| cue.volume);
    // Flash clips each sound at 100 % (`setVolume`).
    let volume = session.options().sfx_gain() as f32 * own * sfx.gain * boost;
    Volume::Linear(volume.clamp(0.0, 1.0))
}

fn start_sfx(
    added: On<Add<Sfx>>,
    mut commands: Commands,
    session: Res<Session>,
    boost: Res<SfxBoost>,
    mut sources: ResMut<Sources>,
    mut assets: ResMut<Assets<AudioSource>>,
    sounds: Query<&Sfx>,
) {
    let Ok(sfx) = sounds.get(added.entity) else {
        return;
    };
    let Some(handle) = sources.get(&sfx.cue, &mut assets) else {
        commands.entity(added.entity).try_despawn();
        return;
    };
    commands.entity(added.entity).insert((
        AudioPlayer(handle),
        PlaybackSettings {
            mode: if sfx.looped {
                PlaybackMode::Loop
            } else {
                PlaybackMode::Despawn
            },
            volume: sfx_volume(&session, boost.0, sfx),
            ..default()
        },
    ));
}

fn mix_sfx(
    mut commands: Commands,
    time: Res<Time<Real>>,
    session: Res<Session>,
    boost: Res<SfxBoost>,
    focus: Res<Focus>,
    modals: Query<(), With<Modal>>,
    mut sounds: Query<(Entity, &mut Sfx, Option<&mut AudioSink>)>,
) {
    let on_hold = !focus.0 || !modals.is_empty();
    for (entity, mut sfx, sink) in &mut sounds {
        let Some(mut sink) = sink else {
            // Without an audio device nothing ever finishes.
            sfx.age += time.delta_secs();
            if !sfx.looped && sfx.age > 5.0 {
                commands.entity(entity).try_despawn();
            }
            continue;
        };
        sink.set_volume(sfx_volume(&session, boost.0, &sfx));
        let paused = sfx.paused || (sfx.looped && on_hold);
        if paused != sink.is_paused() {
            if paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}

fn start_track(
    play: On<PlayTrack>,
    mut commands: Commands,
    session: Res<Session>,
    mut sources: ResMut<Sources>,
    mut assets: ResMut<Assets<AudioSource>>,
    tracks: Query<(Entity, &Track)>,
) {
    for (entity, track) in &tracks {
        if track.channel == play.channel {
            commands.entity(entity).try_despawn();
        }
    }
    let Some(handle) = sources.get(&play.name, &mut assets) else {
        return;
    };
    commands.spawn((
        Track {
            channel: play.channel,
            gain: 1.0,
            fade: (1.0, 0.0),
        },
        AudioPlayer(handle),
        PlaybackSettings {
            mode: if play.looped {
                PlaybackMode::Loop
            } else {
                PlaybackMode::Despawn
            },
            volume: Volume::Linear(session.options().music_gain() as f32),
            ..default()
        },
    ));
}

fn start_screen_music(
    _: On<PlayScreenMusic>,
    mut commands: Commands,
    session: Res<Session>,
    mut layers: ResMut<Assets<Layers>>,
) {
    match session.music() {
        Music::Silence => {}
        Music::Track { name, looped } => commands.play_music(name, looped),
        Music::Flight(names) => {
            let sources = names.map(source);
            let [Some(first), Some(second), Some(third)] = sources else {
                error!("no flight music {names:?} in the cue list");
                return;
            };
            let levels = Levels::default();
            commands.spawn((
                FlightMusic {
                    mix: [0.0; 3],
                    levels: levels.clone(),
                },
                AudioPlayer(layers.add(Layers {
                    sources: [first, second, third],
                    levels,
                })),
            ));
        }
    }
}

fn mix_music(
    time: Res<Time<Real>>,
    session: Res<Session>,
    mut tracks: Query<(&mut Track, &mut AudioSink)>,
) {
    let ticks = time.delta_secs() * TICKS_PER_SECOND as f32;
    let loudness = session.options().music_gain() as f32;
    for (mut track, mut sink) in &mut tracks {
        let (target, step) = track.fade;
        if track.gain != target {
            let change = (target - track.gain).clamp(-step * ticks, step * ticks);
            track.gain += change;
        }
        sink.set_volume(Volume::Linear(track.gain * loudness));
    }
}

fn mix_flight_music(session: Res<Session>, playing: Query<&FlightMusic>) {
    let loudness = session.options().flight_music_gain() as f32;
    for music in &playing {
        for (level, mix) in music.levels.iter().zip(music.mix) {
            level.store((mix * loudness).to_bits(), Ordering::Relaxed);
        }
    }
}

/// Three recordings of the same length that stay on the same sample. Three separate sounds would
/// drift apart by an audio buffer or more, which is audible when they crossfade.
#[derive(Asset, TypePath)]
struct Layers {
    sources: [AudioSource; 3],
    levels: Levels,
}

type FileDecoder = <AudioSource as Decodable>::Decoder;

struct LayersDecoder {
    sources: [AudioSource; 3],
    decoders: [FileDecoder; 3],
    levels: Levels,
    /// The levels that are heard now; they follow `levels` smoothly.
    heard: [f32; 3],
    /// Samples of the current frame that are still to come.
    channel: u16,
}

impl Decodable for Layers {
    type Decoder = LayersDecoder;

    fn decoder(&self) -> Self::Decoder {
        LayersDecoder {
            sources: self.sources.clone(),
            decoders: self.sources.each_ref().map(Decodable::decoder),
            levels: self.levels.clone(),
            heard: [0.0; 3],
            channel: 0,
        }
    }
}

impl LayersDecoder {
    fn mix(&mut self) -> Option<f32> {
        let mut sum = 0.0;
        for (decoder, heard) in self.decoders.iter_mut().zip(self.heard) {
            sum += decoder.next()? * heard;
        }
        Some(sum)
    }
}

impl Iterator for LayersDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.channel == 0 {
            self.channel = self.channels().get();
            // About 20 ms to follow a step, so that changes don't click.
            const FOLLOW: f32 = 0.0012;
            for (heard, level) in self.heard.iter_mut().zip(self.levels.iter()) {
                *heard += (f32::from_bits(level.load(Ordering::Relaxed)) - *heard) * FOLLOW;
            }
        }
        self.channel -= 1;
        if let Some(sample) = self.mix() {
            return Some(sample);
        }
        self.decoders = self.sources.each_ref().map(Decodable::decoder);
        self.mix()
    }
}

impl Source for LayersDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.decoders[0].channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.decoders[0].sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use game_core::meta::bonus::MusicPack;

    #[test]
    fn every_cue_is_embedded_and_can_be_decoded() {
        for cue in CUES.values() {
            let source = source(&cue.cue).unwrap_or_else(|| panic!("{} is missing", cue.file));
            assert!(source.decoder().next().is_some(), "{}", cue.file);
        }
    }

    #[test]
    fn flight_music_layers_fit_together_and_repeat() {
        for pack in MusicPack::ALL {
            let sources = pack.flight_tracks().map(|name| source(name).unwrap());
            let shape = |source: &AudioSource| {
                let decoder = source.decoder();
                (decoder.channels(), decoder.sample_rate())
            };
            assert_eq!(shape(&sources[0]), shape(&sources[1]), "{}", pack.name());
            assert_eq!(shape(&sources[0]), shape(&sources[2]), "{}", pack.name());
        }
        let sources = MusicPack::Basic
            .flight_tracks()
            .map(|name| source(name).unwrap());
        let length = sources[0].decoder().count();
        let levels = Levels::default();
        levels[0].store(1.0_f32.to_bits(), Ordering::Relaxed);
        let mut decoder = Layers { sources, levels }.decoder();
        assert!(decoder.by_ref().take(length).any(|sample| sample != 0.0));
        assert!(decoder.take(length / 2).any(|sample| sample != 0.0));
    }

    #[test]
    fn the_click_that_leads_to_a_new_screen_is_heard() {
        let mut world = World::new();
        world.add_observer(stop_sfx);
        world.commands().play_sfx("boom1");
        world.flush();
        world.run_system_once(grow_old).unwrap();
        let mut commands = world.commands();
        commands.loop_sfx("slide_light_LOOP", 1.0);
        commands.play_sfx("beep2");
        commands.stop_sfx();
        world.flush();
        let mut left = world.query::<&Sfx>();
        let left: Vec<_> = left.iter(&world).map(|sfx| sfx.cue.as_str()).collect();
        assert_eq!(left, ["beep2"]);
    }
}
