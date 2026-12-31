//! Mouse in stage pixels, keyboard in Flash key codes, and scripted input.
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardFocusLost, KeyboardInput},
    },
    platform::collections::HashSet,
    prelude::*,
    window::PrimaryWindow,
};
use game_core::meta::options::{Control, KeyBindings, KeyCode as FlashKey};

use super::stage::Canvas;

/// The mouse.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Pointer {
    /// Position on the stage, y down. Can lie outside of 0..640 and 0..480.
    pub at: Vec2,
    /// The left button is held.
    pub down: bool,
    /// It went down in this frame.
    pub pressed: bool,
    /// It went up in this frame.
    pub released: bool,
    /// Moved in this frame.
    pub moved: bool,
    /// The mouse is over the window.
    pub inside: bool,
}

/// The keyboard, in the key codes the original uses and saves.
#[derive(Resource, Debug, Default)]
pub struct Keys {
    held: HashSet<FlashKey>,
    struck: Vec<(FlashKey, bool)>,
}

#[allow(dead_code)]
impl Keys {
    pub fn held(&self, key: FlashKey) -> bool {
        self.held.contains(&key)
    }

    /// Keys that went down in this frame, without the keyboard's repeats.
    pub fn just_pressed(&self) -> impl Iterator<Item = FlashKey> {
        self.struck
            .iter()
            .filter(|(_, repeat)| !repeat)
            .map(|&(key, _)| key)
    }

    /// As [`Self::just_pressed`], including repeats: Flash's `onKeyDown`.
    pub fn struck(&self) -> impl Iterator<Item = FlashKey> {
        self.struck.iter().map(|&(key, _)| key)
    }

    /// Is a key for this control held?
    pub fn control_held(&self, keys: &KeyBindings, control: Control) -> bool {
        self.held.iter().any(|&key| keys.matches(control, key))
    }

    /// Did a key for this control go down, repeats included?
    pub fn control_struck(&self, keys: &KeyBindings, control: Control) -> bool {
        self.struck().any(|key| keys.matches(control, key))
    }
}

/// Everything that reads [`Keys`] and [`Pointer`] in `PreUpdate` has to run after this set.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadInput;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Pointer>()
        .init_resource::<Keys>()
        .add_systems(
            PreUpdate,
            (
                read_pointer.run_if(not(resource_exists::<Script>)),
                run_script,
                read_keys,
            )
                .chain()
                .in_set(ReadInput)
                .after(bevy::input::InputSystems),
        );
}

fn read_pointer(
    canvas: Res<Canvas>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut pointer: ResMut<Pointer>,
) {
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    // Outside of the window the last position stays, as in Flash.
    let at = cursor.map_or(pointer.at, |logical| canvas.to_stage(logical));
    *pointer = Pointer {
        moved: at != pointer.at,
        at,
        down: buttons.pressed(MouseButton::Left),
        pressed: buttons.just_pressed(MouseButton::Left),
        released: buttons.just_released(MouseButton::Left),
        inside: cursor.is_some(),
    };
}

fn read_keys(
    mut keys: ResMut<Keys>,
    mut inputs: MessageReader<KeyboardInput>,
    mut focus_lost: MessageReader<KeyboardFocusLost>,
) {
    keys.struck.clear();
    if focus_lost.read().count() > 0 {
        keys.held.clear();
    }
    for input in inputs.read() {
        let Some(key) = flash_key(input) else {
            continue;
        };
        if input.state == ButtonState::Pressed {
            // Some systems leave out the flag for repeats.
            let repeat = !keys.held.insert(key);
            keys.struck.push((key, repeat));
        } else {
            keys.held.remove(&key);
        }
    }
}

/// `Key.getCode()`. Letters follow the keyboard layout, everything else the position of the key.
pub fn flash_key(input: &KeyboardInput) -> Option<FlashKey> {
    if let Key::Character(text) = &input.logical_key
        && let [byte] = text.as_bytes()
        && byte.is_ascii_alphabetic()
    {
        return Some(FlashKey(u16::from(byte.to_ascii_uppercase())));
    }
    physical_key(input.key_code)
}

fn physical_key(key: KeyCode) -> Option<FlashKey> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    const NUMPAD: [KeyCode; 10] = [
        KeyCode::Numpad0,
        KeyCode::Numpad1,
        KeyCode::Numpad2,
        KeyCode::Numpad3,
        KeyCode::Numpad4,
        KeyCode::Numpad5,
        KeyCode::Numpad6,
        KeyCode::Numpad7,
        KeyCode::Numpad8,
        KeyCode::Numpad9,
    ];
    const FUNCTION: [KeyCode; 12] = [
        KeyCode::F1,
        KeyCode::F2,
        KeyCode::F3,
        KeyCode::F4,
        KeyCode::F5,
        KeyCode::F6,
        KeyCode::F7,
        KeyCode::F8,
        KeyCode::F9,
        KeyCode::F10,
        KeyCode::F11,
        KeyCode::F12,
    ];
    let runs: [(&[KeyCode], u16); 4] = [
        (&LETTERS, 65),
        (&DIGITS, 48),
        (&NUMPAD, 96),
        (&FUNCTION, 112),
    ];
    for (run, first) in runs {
        if let Some(index) = run.iter().position(|&other| other == key) {
            return Some(FlashKey(first + index as u16));
        }
    }
    let code = match key {
        KeyCode::Backspace => 8,
        KeyCode::Tab => 9,
        KeyCode::Enter | KeyCode::NumpadEnter => 13,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => 16,
        KeyCode::ControlLeft => 17,
        KeyCode::AltLeft | KeyCode::AltRight => 18,
        KeyCode::Pause => 19,
        KeyCode::CapsLock => 20,
        KeyCode::Escape => 27,
        KeyCode::Space => 32,
        KeyCode::PageUp => 33,
        KeyCode::PageDown => 34,
        KeyCode::End => 35,
        KeyCode::Home => 36,
        KeyCode::ArrowLeft => 37,
        KeyCode::ArrowUp => 38,
        KeyCode::ArrowRight => 39,
        KeyCode::ArrowDown => 40,
        KeyCode::Insert => 45,
        KeyCode::Delete => 46,
        KeyCode::NumpadMultiply => 106,
        KeyCode::NumpadAdd => 107,
        KeyCode::NumpadSubtract => 109,
        KeyCode::NumpadDecimal => 110,
        KeyCode::NumpadDivide => 111,
        KeyCode::NumLock => 144,
        KeyCode::ScrollLock => 145,
        KeyCode::Semicolon => 186,
        KeyCode::Equal => 187,
        KeyCode::Comma => 188,
        KeyCode::Minus => 189,
        KeyCode::Period => 190,
        KeyCode::Slash => 191,
        // The names in `keycode_array` follow the author's Canadian keyboard.
        KeyCode::Quote => 192,
        KeyCode::BracketLeft => 219,
        KeyCode::IntlBackslash => 220,
        KeyCode::BracketRight => 221,
        KeyCode::Backslash => 222,
        KeyCode::ControlRight => 223,
        KeyCode::Backquote => 226,
        _ => return None,
    };
    Some(FlashKey(code))
}

/// Input for screenshots and tests, instead of the real mouse. See [`Script::parse`].
#[derive(Resource, Debug, Default)]
pub struct Script {
    steps: Vec<(u32, Step)>,
    time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Move(Vec2),
    MouseDown,
    MouseUp,
    KeyDown(KeyCode),
    KeyUp(KeyCode),
}

impl Script {
    /// Reads steps such as `10 move 320 240; 20 click 320 240; 30 down Right; 90 up Right; 95 key
    /// Space; 100 press; 120 release`. The number is a tick (30 per second) after the start.
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut steps = Vec::new();
        for part in source.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let words: Vec<&str> = part.split_whitespace().collect();
            let bad = || format!("LTF_KEYS: can't read {part:?}");
            let tick: u32 = words
                .first()
                .and_then(|word| word.parse().ok())
                .ok_or_else(bad)?;
            let point = || -> Option<Vec2> {
                Some(Vec2::new(
                    words.get(2)?.parse().ok()?,
                    words.get(3)?.parse().ok()?,
                ))
            };
            let key = || words.get(2).and_then(|name| key_by_name(name));
            match words.get(1).copied() {
                Some("move") => steps.push((tick, Step::Move(point().ok_or_else(bad)?))),
                Some("click") => {
                    steps.push((tick, Step::Move(point().ok_or_else(bad)?)));
                    steps.push((tick + 1, Step::MouseDown));
                    steps.push((tick + 2, Step::MouseUp));
                }
                Some("press") => steps.push((tick, Step::MouseDown)),
                Some("release") => steps.push((tick, Step::MouseUp)),
                Some("down") => steps.push((tick, Step::KeyDown(key().ok_or_else(bad)?))),
                Some("up") => steps.push((tick, Step::KeyUp(key().ok_or_else(bad)?))),
                Some("key") => {
                    let key = key().ok_or_else(bad)?;
                    steps.push((tick, Step::KeyDown(key)));
                    steps.push((tick + 2, Step::KeyUp(key)));
                }
                _ => return Err(bad()),
            }
        }
        steps.sort_by_key(|&(tick, _)| tick);
        Ok(Self { steps, time: 0.0 })
    }
}

fn key_by_name(name: &str) -> Option<KeyCode> {
    Some(match name {
        "Left" => KeyCode::ArrowLeft,
        "Right" => KeyCode::ArrowRight,
        "Up" => KeyCode::ArrowUp,
        "Down" => KeyCode::ArrowDown,
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        "Shift" => KeyCode::ShiftLeft,
        "A" => KeyCode::KeyA,
        "D" => KeyCode::KeyD,
        "M" => KeyCode::KeyM,
        "P" => KeyCode::KeyP,
        "W" => KeyCode::KeyW,
        _ => return None,
    })
}

fn run_script(
    script: Option<ResMut<Script>>,
    time: Res<Time>,
    mut pointer: ResMut<Pointer>,
    mut keys: MessageWriter<KeyboardInput>,
) {
    let Some(mut script) = script else {
        return;
    };
    pointer.pressed = false;
    pointer.released = false;
    pointer.moved = false;
    pointer.inside = true;
    script.time += time.delta_secs();
    let now = (script.time * 30.0) as u32;
    let mut key_step = |key_code, state| {
        keys.write(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    };
    while let Some(&(tick, step)) = script.steps.first() {
        if tick > now {
            break;
        }
        script.steps.remove(0);
        match step {
            Step::Move(at) => {
                pointer.moved = pointer.at != at;
                pointer.at = at;
            }
            Step::MouseDown => {
                pointer.down = true;
                pointer.pressed = true;
            }
            Step::MouseUp => {
                pointer.down = false;
                pointer.released = true;
            }
            Step::KeyDown(key) => key_step(key, ButtonState::Pressed),
            Step::KeyUp(key) => key_step(key, ButtonState::Released),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_controls_have_keys() {
        assert_eq!(physical_key(KeyCode::ArrowLeft), Some(FlashKey::LEFT));
        assert_eq!(physical_key(KeyCode::ArrowRight), Some(FlashKey::RIGHT));
        assert_eq!(physical_key(KeyCode::Space), Some(FlashKey::SPACE));
        assert_eq!(physical_key(KeyCode::KeyA), Some(FlashKey::A));
        assert_eq!(physical_key(KeyCode::KeyD), Some(FlashKey::D));
        assert_eq!(physical_key(KeyCode::Numpad9).unwrap().name(), "Num 9");
        assert_eq!(physical_key(KeyCode::F12).unwrap().name(), "F12");
    }

    #[test]
    fn scripts_are_read_in_order() {
        let script = Script::parse("30 key Space; 10 click 5 6").unwrap();
        assert_eq!(
            script.steps,
            [
                (10, Step::Move(Vec2::new(5.0, 6.0))),
                (11, Step::MouseDown),
                (12, Step::MouseUp),
                (30, Step::KeyDown(KeyCode::Space)),
                (32, Step::KeyUp(KeyCode::Space)),
            ]
        );
        assert!(Script::parse("10 jump").is_err());
    }
}
