//! Everything the flight plays.
//!
//! The script itself has only the slide, the splash, the secrets and the music. Boosts, explosions
//! and impacts are additions, made for this port.
use game_core::flight::{Event, Flight, Sound};

use crate::{
    kit::{
        prelude::*,
        sound::{FlightMusic, Sfx},
    },
    story::Secret,
};

/// Loops that belong to the flight.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Loop {
    Slide,
    Boost,
}

/// The loop of a boost and how loud it is.
fn boost_loop(kind: usize) -> (&'static str, f32) {
    match kind {
        1 => ("boost_propeller_LOOP", 0.9),
        // Air rushing out.
        5 | 6 | 13 => ("boost_propeller_LOOP", 0.5),
        2 | 9 => ("boost_rocket_LOOP", 0.55),
        12 | 14 => ("boost_rocket_LOOP", 1.0),
        _ => ("boost_rocket_LOOP", 0.8),
    }
}

pub fn play(commands: &mut Commands, flight: &Flight) {
    for event in flight.events() {
        match *event {
            Event::Sound(Sound::SlideLoop) => {
                let slide = commands.loop_sfx("slide_light_LOOP", 0.0);
                commands.entity(slide).insert(Loop::Slide);
            }
            Event::Sound(Sound::Splash) => commands.play_sfx("splash"),
            Event::Sound(Sound::RobRadioStart) => {
                commands.play_sfx_with("radioTransmissionStart", 1.35);
            }
            Event::Sound(Sound::RobMessage) => {
                commands.play_sfx("rob-LocationComfirmedSendingSupplies");
            }
            Event::Sound(Sound::RobRadioEnd) => commands.play_sfx("radioTransmissionEnd"),
            Event::Sound(Sound::Rise) => commands.play_sfx_with("rise", 1.45),
            Event::StopSounds => commands.stop_sfx(),
            Event::StartMusic => {
                commands.stop_music();
                commands.play_screen_music();
            }
            Event::HardLanding { power } => {
                commands.play_sfx_with("crash_snow", 0.3 + 0.7 * power as f32);
            }
            Event::ObstacleHit { obstacle, damage } => {
                let strength = (damage / 150.0).clamp(0.5, 1.0) as f32;
                let cue = if obstacle < 3 {
                    "crash_snow"
                } else {
                    "crash_ice"
                };
                commands.play_sfx_with(cue, strength);
            }
            Event::ObstacleDestroyed { obstacle: 4, .. } => commands.play_sfx("crash_wall"),
            Event::Explosion => {
                // Only the payload can explode after it was equipped as one; otherwise it was the
                // (ka)Boom Box.
                let cue = match flight.config().payload.index {
                    6 if !flight.player().visible => "boom2",
                    7 if !flight.player().visible => "boom3",
                    _ => "boom1",
                };
                commands.play_sfx(cue);
            }
            _ => {}
        }
    }
}

/// Follows the flight after each tick.
pub fn follow(
    commands: &mut Commands,
    flight: &Flight,
    loops: &mut Query<(Entity, &Loop, &mut Sfx)>,
    music: &mut Query<&mut FlightMusic>,
    secrets: &Query<(), With<Secret>>,
) {
    let (cue, gain) = boost_loop(flight.config().boost.index);
    let mut boosting = false;
    for (entity, kind, mut sfx) in loops {
        sfx.paused = false;
        match kind {
            Loop::Slide => sfx.gain = flight.music().slide_factor as f32,
            Loop::Boost => {
                boosting = true;
                if flight.boost().firing {
                    sfx.gain = (sfx.gain + gain * 0.5).min(gain);
                } else {
                    sfx.gain -= gain * 0.25;
                    if sfx.gain <= 0.0 {
                        commands.entity(entity).try_despawn();
                    }
                }
            }
        }
    }
    if flight.boost().firing && !boosting {
        let sound = commands.loop_sfx(cue, gain * 0.5);
        commands.entity(sound).insert(Loop::Boost);
    }
    // The secrets turn the music down to a tenth while they play.
    let share = if secrets.is_empty() { 1.0 } else { 0.1 };
    for mut music in music {
        music.mix = flight.music().layers.map(|level| level as f32 * share);
    }
}

/// While the flight stands still.
pub fn pause(loops: &mut Query<(Entity, &Loop, &mut Sfx)>) {
    for (_, _, mut sfx) in loops {
        if !sfx.paused {
            sfx.paused = true;
        }
    }
}
