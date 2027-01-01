//! Player settings: sound, controls, quality. `scripts/Main timeline.as` L648-L892 (menu),
//! L936-L1170 (sound), L4112-L4268 (keys).

use serde::{Deserialize, Serialize};

use crate::flight::config::ControlMode;

/// A Flash key code (`Key.getCode()`), the numbers the original saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyCode(pub u16);

impl KeyCode {
    pub const LEFT: KeyCode = KeyCode(37);
    pub const RIGHT: KeyCode = KeyCode(39);
    pub const SPACE: KeyCode = KeyCode(32);
    pub const A: KeyCode = KeyCode(65);
    pub const D: KeyCode = KeyCode(68);

    /// `keycode_array`: the name on the controls screen.
    pub fn name(self) -> String {
        let name = match self.0 {
            code @ (48..=57 | 65..=90) => return char::from(code as u8).to_string(),
            code @ 96..=105 => return format!("Num {}", code - 96),
            // The original has no name for F10, which Windows reserved for the menu.
            code @ (112..=120 | 122..=126) => return format!("F{}", code - 111),
            8 => "Backspace",
            9 => "Tab",
            13 => "Enter",
            16 => "Shift",
            17 => "Left Ctrl",
            18 => "Alt",
            19 => "Pause/Break",
            20 => "CapsLock",
            27 => "Esc",
            32 => "Spacebar",
            33 => "PageUp",
            34 => "PageDown",
            35 => "End",
            36 => "Home",
            37 => "Left",
            38 => "Up",
            39 => "Right",
            40 => "Down",
            45 => "Insert",
            46 => "Delete",
            106 => "*",
            107 => "+",
            109 | 189 => "-",
            110 | 190 => ".",
            111 | 191 => "/",
            144 => "NumLock",
            145 => "ScrollLock",
            186 => ";",
            187 => "=",
            188 => ",",
            192 => "'",
            219 => "[",
            220 => "|",
            221 => "]",
            222 => "\\",
            223 => "Right Ctrl",
            226 => "~",
            _ => "unknown",
        };
        name.to_owned()
    }
}

/// What a key can be assigned to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Control {
    Left,
    Right,
    Boost,
}

/// The three keys of the flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    left: KeyCode,
    right: KeyCode,
    boost: KeyCode,
    /// `controlSet == "custom"`: A and D stop working as second keys.
    custom: bool,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            left: KeyCode::LEFT,
            right: KeyCode::RIGHT,
            boost: KeyCode::SPACE,
            custom: false,
        }
    }
}

impl KeyBindings {
    /// The key shown on the controls screen.
    pub fn key(&self, control: Control) -> KeyCode {
        match control {
            Control::Left => self.left,
            Control::Right => self.right,
            Control::Boost => self.boost,
        }
    }

    /// Assigning any other key switches to the custom set for good, until [`Self::default`] is
    /// restored: `refreshControlScreen` compares the second keys too, and those are gone by then.
    /// Like the original, this allows one key to be used twice.
    pub fn assign(&mut self, control: Control, key: KeyCode) {
        match control {
            Control::Left => self.left = key,
            Control::Right => self.right = key,
            Control::Boost => self.boost = key,
        }
        let stock = Self::default();
        self.custom |=
            (self.left, self.right, self.boost) != (stock.left, stock.right, stock.boost);
    }

    pub fn is_custom(&self) -> bool {
        self.custom
    }

    /// Does `key` operate `control`? With the stock set A and D work too.
    pub fn matches(&self, control: Control, key: KeyCode) -> bool {
        let second = match control {
            Control::Left => Some(KeyCode::A),
            Control::Right => Some(KeyCode::D),
            Control::Boost => None,
        };
        key == self.key(control) || (!self.custom && second == Some(key))
    }
}

/// Flash's stage quality. The port can map it to anti-aliasing and effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Quality {
    Low,
    /// Every start of the game goes back to this one (L156).
    #[default]
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub muted: bool,
    /// 0 to 100, the position of the slider.
    pub sfx_volume: u8,
    pub music_volume: u8,
    pub quality: Quality,
    /// Fade between screens.
    pub transitions: bool,
    /// Animated menus and pop-ups.
    pub animations: bool,
    pub control: ControlMode,
    pub keys: KeyBindings,
    /// New versions install themselves. Not in the original, which was a web page.
    pub auto_update: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            muted: false,
            sfx_volume: 85,
            music_volume: 85,
            quality: Quality::Medium,
            transitions: true,
            animations: true,
            control: ControlMode::Keyboard,
            keys: KeyBindings::default(),
            auto_update: true,
        }
    }
}

/// `BGM_MULT`
const MUSIC_GAIN: f64 = 0.75;
/// `BGM_INFLIGHT_MULT`
const FLIGHT_MUSIC_GAIN: f64 = 0.7;

impl Options {
    /// Volume for a click `x` pixels into the slider (L777).
    pub fn volume_at(x: f64) -> u8 {
        (((x - 4.0) / 1.76).clamp(0.0, 100.0) + 0.5).floor() as u8
    }

    /// Loudness of sound effects, 0 to 1, before a sound's own multiplier.
    pub fn sfx_gain(&self) -> f64 {
        self.gain(self.sfx_volume)
    }

    /// Loudness of music outside the flight, 0 to 1.
    pub fn music_gain(&self) -> f64 {
        self.gain(self.music_volume) * MUSIC_GAIN
    }

    /// Loudness of music in the flight, 0 to 1, to be multiplied with the flight's three layers.
    /// Unlike all other sound it follows the slider linearly (`changeVolume`, L1105).
    pub fn flight_music_gain(&self) -> f64 {
        if self.muted {
            return 0.0;
        }
        FLIGHT_MUSIC_GAIN * MUSIC_GAIN * f64::from(self.music_volume) / 100.0
    }

    /// The "audio taper": a slider at 85 gives 40% loudness.
    fn gain(&self, volume: u8) -> f64 {
        if self.muted {
            return 0.0;
        }
        let volume = f64::from(volume.min(100));
        (-21.67 * (101.0 - volume).ln() + 100.0).clamp(0.0, 100.0) / 100.0
    }

    pub(super) fn validated(mut self) -> Self {
        self.sfx_volume = self.sfx_volume.min(100);
        self.music_volume = self.music_volume.min(100);
        self
    }
}
