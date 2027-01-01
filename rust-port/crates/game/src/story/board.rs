//! The language the cutscenes are written in: boards made of shots, shots made of actors, and the
//! arithmetic that says where everything is at a given moment. No engine code.
//!
//! All times are ticks of the 30 Hz clock and count from 1 like the frames of the original movies,
//! so a sound cue of `scripts/Library/!Cutscenes` can be copied over as it stands.

use bevy::math::{Vec2, vec2};

/// A whole cutscene.
#[derive(Clone, Debug)]
pub struct Board {
    /// The last frame.
    pub end: u32,
    pub shots: Vec<Shot>,
    pub sounds: Vec<SoundCue>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// `playSfx`
    Play(&'static str),
    /// `playBgm(name, null, loop, volume)`
    Music {
        name: &'static str,
        looped: bool,
        volume: f32,
    },
    /// `stopBgm`
    StopMusic,
    /// `_root.SFX_MULT = ...`
    Boost(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    pub frame: u32,
    pub sound: Sound,
}

/// How a shot replaces the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enter {
    Cut,
    /// Out of black.
    Black,
    /// Out of white.
    White,
}

/// The part of the picture the camera sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub centre: Vec2,
    pub zoom: f32,
}

pub const FULL: View = view(320.0, 240.0, 1.0);

pub const fn view(x: f32, y: f32, zoom: f32) -> View {
    View {
        centre: vec2(x, y),
        zoom,
    }
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub frame: u32,
    pub background: &'static str,
    pub camera: [View; 2],
    /// Frames the camera takes; it rests for the remainder of the shot. 0 means the whole shot.
    pub camera_time: u32,
    pub camera_ease: Ease,
    pub enter: Enter,
    pub caption: Option<Caption>,
    pub actors: Vec<Actor>,
    pub typed: Vec<Typed>,
    /// Jolts of the camera: frame and strength in pixels.
    pub shakes: Vec<(u32, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caption {
    pub text: &'static str,
    pub from: u32,
    /// Letters per frame.
    pub pace: f32,
}

/// Text that appears letter by letter in one of the background's text slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typed {
    pub slot: &'static str,
    pub text: &'static str,
    pub from: u32,
    pub until: u32,
    /// Cleared again on this frame.
    pub gone: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    Linear,
    /// Fast start, soft landing.
    Out,
    /// Slow start, like something falling.
    In,
    InOut,
}

impl Ease {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::Out => 1.0 - (1.0 - t).powi(3),
            Ease::In => t * t,
            Ease::InOut => t * t * (3.0 - 2.0 * t),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frames {
    One(usize),
    /// Repeats the whole strip at this many frames per second.
    Loop(f32),
    /// Plays from the first to the last frame while the actor moves.
    Play(usize, usize),
    /// A walk of eight frames that puts a foot down on every `step` sound, and stands still once
    /// the actor has arrived.
    Walk,
    /// Shows a frame uncovered from left to right, over the frame before it.
    Draw(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// Path in `assets/art`.
    Art(&'static str),
    /// A plain rectangle with the anchor in its top left corner.
    Block { size: Vec2, color: [u8; 4] },
}

/// One moving picture. Everything interpolates between `from` and `until`, and the last state stays.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub look: Look,
    pub at: [Vec2; 2],
    pub scale: [f32; 2],
    /// Degrees, clockwise as on the Flash stage.
    pub turn: [f32; 2],
    pub alpha: [f32; 2],
    pub frames: Frames,
    pub mirror: bool,
    /// First frame it is visible; 0 means the start of the shot.
    pub from: u32,
    /// Frame on which it has arrived; 0 means the end of the shot.
    pub until: u32,
    /// First frame it is gone again.
    pub gone: u32,
    pub ease: Ease,
    /// Height of the hop it makes on the way, in pixels.
    pub arc: f32,
    /// Bobs up and down: pixels and frames per cycle.
    pub bob: (f32, f32),
    /// Pixels per frame, repeating every 640 x 480: snow.
    pub drift: Option<Vec2>,
    /// Trembles by this many pixels.
    pub tremble: f32,
    /// Flashes up at random places for two frames each: cameras.
    pub sparkle: bool,
    /// Flickers between this opacity and full: light.
    pub flicker: f32,
    /// Stays put when the camera moves.
    pub on_screen: bool,
}

/// Where and how to draw an actor right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub at: Vec2,
    pub scale: f32,
    pub turn: f32,
    pub alpha: f32,
    pub frame: usize,
    /// Fraction of the width that is uncovered, from the left.
    pub shown: f32,
}

impl Actor {
    pub fn new(art: &'static str, x: f32, y: f32) -> Self {
        Self::looking(Look::Art(art), x, y)
    }

    pub fn block(x: f32, y: f32, width: f32, height: f32, color: [u8; 4]) -> Self {
        let size = vec2(width, height);
        Self::looking(Look::Block { size, color }, x, y)
    }

    fn looking(look: Look, x: f32, y: f32) -> Self {
        Self {
            look,
            at: [vec2(x, y); 2],
            scale: [1.0; 2],
            turn: [0.0; 2],
            alpha: [1.0; 2],
            frames: Frames::One(0),
            mirror: false,
            from: 0,
            until: 0,
            gone: u32::MAX,
            ease: Ease::Linear,
            arc: 0.0,
            bob: (0.0, 1.0),
            drift: None,
            tremble: 0.0,
            sparkle: false,
            flicker: 1.0,
            on_screen: false,
        }
    }

    pub fn to(mut self, x: f32, y: f32) -> Self {
        self.at[1] = vec2(x, y);
        self
    }

    pub fn scale(mut self, first: f32, last: f32) -> Self {
        self.scale = [first, last];
        self
    }

    pub fn turn(mut self, first: f32, last: f32) -> Self {
        self.turn = [first, last];
        self
    }

    pub fn alpha(mut self, first: f32, last: f32) -> Self {
        self.alpha = [first, last];
        self
    }

    pub fn frames(mut self, frames: Frames) -> Self {
        self.frames = frames;
        self
    }

    pub fn index(self, frame: usize) -> Self {
        self.frames(Frames::One(frame))
    }

    pub fn mirror(mut self) -> Self {
        self.mirror = true;
        self
    }

    /// Moves between these two frames.
    pub fn during(mut self, from: u32, until: u32) -> Self {
        self.from = from;
        self.until = until;
        self
    }

    pub fn gone(mut self, frame: u32) -> Self {
        self.gone = frame;
        self
    }

    pub fn ease(mut self, ease: Ease) -> Self {
        self.ease = ease;
        self
    }

    pub fn arc(mut self, height: f32) -> Self {
        self.arc = height;
        self
    }

    pub fn bob(mut self, pixels: f32, frames: f32) -> Self {
        self.bob = (pixels, frames);
        self
    }

    pub fn drift(mut self, x: f32, y: f32) -> Self {
        self.drift = Some(vec2(x, y));
        self
    }

    pub fn tremble(mut self, pixels: f32) -> Self {
        self.tremble = pixels;
        self
    }

    pub fn sparkle(mut self) -> Self {
        self.sparkle = true;
        self
    }

    pub fn flicker(mut self, lowest: f32) -> Self {
        self.flicker = lowest;
        self
    }

    pub fn on_screen(mut self) -> Self {
        self.on_screen = true;
        self
    }

    /// Falls onto the picture and lands on `frame`, the moment its sound starts.
    pub fn dropped(self, frame: u32) -> Self {
        self.scale(1.7, 1.0)
            .alpha(0.3, 1.0)
            .ease(Ease::In)
            .during(frame - DROP, frame)
    }

    /// The pose at `time`, or `None` while it is not on stage. `shot` holds the first frame of the
    /// shot and of the next one.
    pub fn pose(&self, time: f32, shot: (u32, u32), steps: &[u32]) -> Option<Pose> {
        let from = if self.from == 0 { shot.0 } else { self.from };
        let until = if self.until == 0 { shot.1 } else { self.until };
        if time < from as f32 || time >= self.gone as f32 {
            return None;
        }
        let progress = ((time - from as f32) / (until as f32 - from as f32).max(1.0)).min(1.0);
        let t = self.ease.apply(progress);
        let age = time - from as f32;
        let mut pose = Pose {
            at: self.at[0].lerp(self.at[1], t),
            scale: lerp(self.scale, t),
            turn: lerp(self.turn, t),
            alpha: lerp(self.alpha, t),
            frame: 0,
            shown: 1.0,
        };
        pose.at.y -= self.arc * 4.0 * t * (1.0 - t);
        pose.at.y += self.bob.0 * (age / self.bob.1 * std::f32::consts::TAU).sin();
        if let Some(drift) = self.drift {
            pose.at += drift * age;
        }
        if self.tremble > 0.0 {
            pose.at += jitter(time) * self.tremble;
        }
        if self.flicker < 1.0 {
            let dip = noise(time as u32, 7);
            pose.alpha *= 1.0 - (1.0 - self.flicker) * dip;
        }
        if self.sparkle {
            // Two frames on, then a pause of random length.
            let beat = time as u32 / 2;
            if noise(beat, 1) < 0.45 {
                return None;
            }
            pose.at +=
                vec2(noise(beat, 2) * 2.0 - 1.0, noise(beat, 3) * 2.0 - 1.0) * vec2(290.0, 60.0);
            pose.scale *= 0.7 + noise(beat, 4);
            pose.turn = noise(beat, 5) * 45.0;
        }
        pose.frame = match self.frames {
            Frames::One(frame) => frame,
            Frames::Loop(rate) => (age * rate / 30.0) as usize,
            Frames::Play(first, last) => {
                let count = (last - first + 1) as f32;
                first + ((progress * count) as usize).min(last - first)
            }
            Frames::Walk if progress >= 1.0 => 0,
            Frames::Walk => walk_frame(time, steps),
            Frames::Draw(frame) => {
                pose.shown = t;
                frame
            }
        };
        Some(pose)
    }
}

/// Ticks a dropped thing is in the air.
const DROP: u32 = 5;
/// Frames between two footsteps where the original has no sound for them.
const SILENT_STEP: f32 = 9.0;

/// Four frames of the walk per footstep.
fn walk_frame(time: f32, steps: &[u32]) -> usize {
    let next = steps.partition_point(|&step| step as f32 <= time);
    let (done, share) = match (next.checked_sub(1).map(|i| steps[i]), steps.get(next)) {
        (Some(last), Some(&coming)) if coming - last <= 20 => {
            (next, (time - last as f32) / (coming - last) as f32)
        }
        (None, Some(&coming)) if coming as f32 - time <= 20.0 => {
            (0, 1.0 - (coming as f32 - time) / 20.0)
        }
        _ => {
            let walked = time / SILENT_STEP;
            (walked as usize, walked.fract())
        }
    };
    (done * 4 + (share * 4.0) as usize) % 8
}

fn lerp([a, b]: [f32; 2], t: f32) -> f32 {
    a + (b - a) * t
}

/// A repeatable random number from 0 to 1.
pub fn noise(seed: u32, channel: u32) -> f32 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(channel.wrapping_mul(0x85EB_CA77));
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    ((x ^ (x >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// A new direction on every tick, up to 1 long on each axis.
pub fn jitter(time: f32) -> Vec2 {
    let tick = time as u32;
    vec2(noise(tick, 11) * 2.0 - 1.0, noise(tick, 12) * 2.0 - 1.0)
}

impl Shot {
    pub fn new(frame: u32, background: &'static str) -> Self {
        Self {
            frame,
            background,
            camera: [FULL; 2],
            camera_time: 0,
            camera_ease: Ease::Linear,
            enter: Enter::Cut,
            caption: None,
            actors: Vec::new(),
            typed: Vec::new(),
            shakes: Vec::new(),
        }
    }

    pub fn camera(mut self, first: View, last: View) -> Self {
        self.camera = [first, last];
        self
    }

    /// The camera move takes only this long.
    pub fn camera_in(mut self, frames: u32, ease: Ease) -> Self {
        self.camera_time = frames;
        self.camera_ease = ease;
        self
    }

    pub fn enter(mut self, enter: Enter) -> Self {
        self.enter = enter;
        self
    }

    pub fn caption(self, text: &'static str) -> Self {
        let frame = self.frame;
        self.caption_at(text, frame, 1.5)
    }

    pub fn caption_at(mut self, text: &'static str, from: u32, pace: f32) -> Self {
        self.caption = Some(Caption { text, from, pace });
        self
    }

    pub fn actor(mut self, actor: Actor) -> Self {
        self.actors.push(actor);
        self
    }

    pub fn typed(mut self, slot: &'static str, text: &'static str, from: u32, until: u32) -> Self {
        self.typed.push(Typed {
            slot,
            text,
            from,
            until,
            gone: u32::MAX,
        });
        self
    }

    /// Clears the text typed last on `frame`.
    pub fn cleared(mut self, frame: u32) -> Self {
        if let Some(typed) = self.typed.last_mut() {
            typed.gone = frame;
        }
        self
    }

    pub fn shake(mut self, frame: u32, pixels: f32) -> Self {
        self.shakes.push((frame, pixels));
        self
    }

    /// What the camera sees at `time`, jolts included.
    pub fn view(&self, time: f32, next: u32) -> View {
        let length = if self.camera_time == 0 {
            next.saturating_sub(self.frame)
        } else {
            self.camera_time
        };
        let t = self
            .camera_ease
            .apply((time - self.frame as f32) / length.max(1) as f32);
        let [first, last] = self.camera;
        let shake: f32 = self
            .shakes
            .iter()
            .filter(|(frame, _)| time >= *frame as f32)
            .map(|(frame, pixels)| pixels * 0.86f32.powf(time - *frame as f32))
            .sum();
        let shake = if shake < 0.3 { 0.0 } else { shake };
        View {
            centre: first.centre.lerp(last.centre, t) + jitter(time) * shake,
            // A jolted camera must not show what is beyond the edge of the picture.
            zoom: lerp([first.zoom, last.zoom], t) * (1.0 + shake / 240.0),
        }
    }
}

impl Caption {
    /// Letters visible at `time`.
    pub fn letters(&self, time: f32) -> usize {
        let shown = (time - self.from as f32) * self.pace;
        shown.max(0.0) as usize
    }
}

impl Typed {
    pub fn letters(&self, time: f32) -> usize {
        if time < self.from as f32 || time >= self.gone as f32 {
            return 0;
        }
        let length = self.text.chars().count();
        let share = (time - self.from as f32) / (self.until - self.from).max(1) as f32;
        ((share * length as f32) as usize).min(length)
    }

    pub fn is_typing(&self, time: f32) -> bool {
        time >= self.from as f32 && time < self.gone as f32
    }
}

impl Board {
    /// The shot on screen at `time` and the frame on which the next one starts.
    pub fn shot_at(&self, time: f32) -> (usize, u32) {
        let next = self.shots.partition_point(|s| s.frame as f32 <= time);
        let end = self.shots.get(next).map_or(self.end, |shot| shot.frame);
        (next.saturating_sub(1), end)
    }

    /// Every picture that appears, some more than once.
    pub fn pictures(&self) -> impl Iterator<Item = &'static str> {
        self.shots.iter().flat_map(|shot| {
            let cast = shot.actors.iter().filter_map(|actor| match actor.look {
                Look::Art(name) => Some(name),
                Look::Block { .. } => None,
            });
            std::iter::once(shot.background).chain(cast)
        })
    }

    /// Frames of the footstep sounds.
    pub fn steps(&self) -> Vec<u32> {
        self.sounds
            .iter()
            .filter(|cue| cue.sound == Sound::Play("step"))
            .map(|cue| cue.frame)
            .collect()
    }

    pub fn sounds_on(&self, frame: u32) -> impl Iterator<Item = Sound> {
        self.sounds
            .iter()
            .filter(move |cue| cue.frame == frame)
            .map(|cue| cue.sound)
    }
}
