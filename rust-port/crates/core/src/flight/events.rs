//! Things that happen during a tick and that the game may want to react to.

use serde::{Deserialize, Serialize};

/// Sounds the original starts with `playSfx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sound {
    /// `slide_light_LOOP`: loops until [`Event::StopSounds`]; its volume follows
    /// [`super::Music::slide_factor`].
    SlideLoop,
    /// `splash`
    Splash,
    /// `radioTransmissionStart` at volume 1.35
    RobRadioStart,
    /// `rob-LocationComfirmedSendingSupplies`
    RobMessage,
    /// `radioTransmissionEnd`
    RobRadioEnd,
    /// `rise` at volume 1.45
    Rise,
}

/// Cutscenes a flight can lead into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Cutscene {
    /// `movieStoryOutro`: The Wall fell for the first time.
    StoryOutro,
    /// `movieClassicOutro`: 6,000 ft in Classic.
    ClassicOutro,
    /// `moviePacifist`: flew past The Wall without touching it.
    Pacifist,
}

/// Feedback animation of the slide meter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JumpTier {
    /// Below 64: the meter just fades out.
    Miss,
    Level1,
    Level2,
    Level3,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    Sound(Sound),
    /// `stopSfx`: silence every sound effect.
    StopSounds,
    /// Restart the three layered flight tracks from the beginning, in sync. Their volumes are in
    /// [`super::Music::layers`].
    StartMusic,
    /// The player left the ramp.
    Takeoff {
        speed: f64,
    },
    /// The slide meter was triggered.
    SlideJump {
        meter: u32,
        tier: JumpTier,
    },
    /// The glide touched the ground hard enough for a burst of snow.
    HardLanding {
        /// 0 to 1.
        power: f64,
    },
    /// The player skipped off the water.
    SeaBounce,
    /// The player went under.
    Dive,
    /// `flashmc.gotoAndPlay("p1".."p5")`: white flash, stronger and longer with each level (10, 17,
    /// 23, 40 and 107 frames). A later flash in the same tick replaces an earlier one.
    Flash(u8),
    /// Obstacle 0 to 4 was hit, whether or not it broke.
    ObstacleHit {
        obstacle: usize,
        damage: f64,
    },
    /// Obstacle 0 to 4 broke.
    ObstacleDestroyed {
        obstacle: usize,
        overkill: bool,
        by_explosion: bool,
    },
    /// The explosive payload or the (ka)Boom Box went off.
    Explosion,
    /// "It's ROB!" started; a supply box follows 120 frames later.
    SecretRob,
    /// The supply box reached the player and refilled the boost.
    SupplyBoxOpened,
    /// "Rise from your grave!" started. The flight stands still for 198 frames.
    SecretRise,
    /// The rise secret threw the player back into the air.
    SecretRiseLaunch,
    /// The Planet Crusher cutscene plays over the flight, which stands still for 275 frames.
    PlanetCrusher,
    /// Frame 211 of that cutscene: the medal is awarded here.
    PlanetCrusherMedal,
    /// `fadeTo(...)`: the transition covers the screen after 17 frames, when the flight ends with
    /// [`super::Ending::Cutscene`]. Not sent when transitions are turned off: the flight then ends
    /// that way in the same tick.
    FadeTo(Cutscene),
    /// `printScreen` and `gotoAndStop("result")`: the day is over.
    DayOver,
}
