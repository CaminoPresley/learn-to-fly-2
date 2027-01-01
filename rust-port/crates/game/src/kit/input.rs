//! Mouse in stage pixels, keyboard in Flash key codes, and scripted input.
use bevy::{
    ecs::system::NonSendMarker,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardFocusLost, KeyboardInput},
    },
    platform::collections::{HashMap, hash_map::Entry},
    prelude::*,
    window::PrimaryWindow,
    winit::WINIT_WINDOWS,
};
use game_core::meta::options::{Control, KeyBindings, KeyCode as FlashKey};

use super::stage::{Canvas, STAGE, is_fullscreen_key};

/// The window has the keyboard. Without it the flight and everything else that runs by itself
/// stands still.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus(pub bool);

/// The mouse. Away from the stage, as on the black bars beside it, it stays where it was last seen
/// and presses nothing.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Pointer {
    /// Position on the stage, y down.
    pub at: Vec2,
    /// The left button is held since it went down on the stage.
    pub down: bool,
    /// It went down in this frame.
    pub pressed: bool,
    /// It went up in this frame.
    pub released: bool,
    /// Moved in this frame.
    pub moved: bool,
    /// The mouse is over the stage.
    pub inside: bool,
}

/// What the left button did in a frame.
#[derive(Clone, Copy, Debug, Default)]
struct Button {
    pressed: bool,
    released: bool,
}

impl Pointer {
    /// The next frame, with the mouse at a stage position or out of the window.
    fn follow(&mut self, at: Option<Vec2>, button: Button) {
        let stage = Rect::from_corners(Vec2::ZERO, STAGE);
        let at = at.filter(|&at| stage.contains(at));
        let (before, inside) = (self.at, at.is_some());
        let at = at.unwrap_or(before);
        let pressed = button.pressed && inside;
        *self = Self {
            at,
            down: (self.down || pressed) && !button.released,
            pressed,
            released: button.released,
            moved: at != before,
            inside,
        };
    }
}

/// The keyboard, in the key codes the original uses and saves.
#[derive(Resource, Debug, Default)]
pub struct Keys {
    /// By place on the keyboard, as what a key means can change while it is down. `None` if the
    /// game does not get to see it.
    held: HashMap<KeyCode, Option<FlashKey>>,
    struck: Vec<(FlashKey, bool)>,
}

impl Keys {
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
        let mut held = self.held.values().flatten();
        held.any(|&key| keys.matches(control, key))
    }

    /// Did a key for this control go down, repeats included?
    pub fn control_struck(&self, keys: &KeyBindings, control: Control) -> bool {
        self.struck().any(|key| keys.matches(control, key))
    }

    /// Hides a key until it is pressed again. What closed a window must not boost behind it.
    pub(super) fn use_up(&mut self, key: FlashKey) {
        self.struck.retain(|&(struck, _)| struck != key);
        for held in self.held.values_mut() {
            held.take_if(|held| *held == key);
        }
    }

    fn take(&mut self, input: &KeyboardInput) {
        let code = input.key_code;
        if input.state == ButtonState::Released {
            self.held.remove(&code);
            return;
        }
        let alt = [KeyCode::AltLeft, KeyCode::AltRight]
            .iter()
            .any(|alt| self.held.contains_key(alt));
        // Some systems leave out the flag for repeats.
        let (key, repeat) = match self.held.entry(code) {
            Entry::Occupied(held) => (*held.get(), true),
            Entry::Vacant(held) => {
                let key = flash_key(input).filter(|_| !is_fullscreen_key(code, alt));
                (*held.insert(key), false)
            }
        };
        self.struck.extend(key.map(|key| (key, repeat)));
    }

    fn let_go(&mut self) {
        self.held.clear();
    }

    #[cfg(test)]
    pub(crate) fn press(&mut self, key: FlashKey) {
        self.struck = vec![(key, false)];
    }
}

/// Everything that reads [`Keys`] and [`Pointer`] in `PreUpdate` has to run after this set, which
/// ends with the clicks on hotspots.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadInput;

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Focus(true))
        .init_resource::<Pointer>()
        .init_resource::<Keys>()
        .add_systems(
            PreUpdate,
            (
                (read_focus, read_pointer).run_if(not(resource_exists::<Script>)),
                run_script,
                read_keys,
            )
                .chain()
                .in_set(ReadInput)
                .after(bevy::input::InputSystems),
        );
}

fn read_focus(
    mut focus: ResMut<Focus>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
) {
    let has_focus = |entity| {
        WINIT_WINDOWS.with_borrow(|windows| {
            // Bevy takes a new window for focused until it hears otherwise, which it never does
            // about one that opened in the background.
            windows
                .get_window(entity)
                .is_none_or(|window| window.has_focus())
        })
    };
    let focused = windows
        .iter()
        .all(|(entity, window)| window.focused && has_focus(entity));
    focus.set_if_neq(Focus(focused));
}

fn read_pointer(
    canvas: Res<Canvas>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut pointer: ResMut<Pointer>,
) {
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    let button = Button {
        pressed: buttons.just_pressed(MouseButton::Left),
        released: buttons.just_released(MouseButton::Left),
    };
    pointer.follow(cursor.map(|logical| canvas.to_stage(logical)), button);
}

pub(super) fn read_keys(
    mut keys: ResMut<Keys>,
    mut inputs: MessageReader<KeyboardInput>,
    mut focus_lost: MessageReader<KeyboardFocusLost>,
) {
    keys.struck.clear();
    if focus_lost.read().count() > 0 {
        keys.let_go();
    }
    for input in inputs.read() {
        keys.take(input);
    }
}

/// `Key.getCode()`. Letters follow the keyboard layout, everything else the position of the key.
fn flash_key(input: &KeyboardInput) -> Option<FlashKey> {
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
#[derive(Resource, Clone, Debug, Default)]
pub struct Script {
    steps: Vec<(u32, Step)>,
    time: f32,
    at: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Move(Vec2),
    MouseDown,
    MouseUp,
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    Focus(bool),
}

impl Script {
    /// Reads steps such as `10 move 320 240; 20 click 320 240; 30 down Right; 90 up Right; 95 key
    /// Space; 100 press; 120 release; 130 blur; 140 focus`. The number is a tick (30 per second)
    /// after the start. Positions beside the stage are on the black bars.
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
                Some("blur") => steps.push((tick, Step::Focus(false))),
                Some("focus") => steps.push((tick, Step::Focus(true))),
                _ => return Err(bad()),
            }
        }
        steps.sort_by_key(|&(tick, _)| tick);
        Ok(Self { steps, ..default() })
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
        "Alt" => KeyCode::AltLeft,
        "F11" => KeyCode::F11,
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
    mut focus: ResMut<Focus>,
    mut pointer: ResMut<Pointer>,
    mut keys: MessageWriter<KeyboardInput>,
    mut focus_lost: MessageWriter<KeyboardFocusLost>,
) {
    let Some(mut script) = script else {
        return;
    };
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
    let mut button = Button::default();
    while let Some(&(tick, step)) = script.steps.first() {
        if tick > now {
            break;
        }
        script.steps.remove(0);
        match step {
            Step::Move(to) => script.at = to,
            Step::MouseDown => button.pressed = true,
            Step::MouseUp => button.released = true,
            Step::KeyDown(key) => key_step(key, ButtonState::Pressed),
            Step::KeyUp(key) => key_step(key, ButtonState::Released),
            Step::Focus(has) => {
                focus.set_if_neq(Focus(has));
                if !has {
                    focus_lost.write(KeyboardFocusLost);
                }
            }
        }
    }
    pointer.follow(Some(script.at), button);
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

    fn press(keys: &mut Keys, key_code: KeyCode, text: &str) {
        send(keys, key_code, text, ButtonState::Pressed);
    }

    fn release(keys: &mut Keys, key_code: KeyCode, text: &str) {
        send(keys, key_code, text, ButtonState::Released);
    }

    fn send(keys: &mut Keys, key_code: KeyCode, text: &str, state: ButtonState) {
        keys.struck.clear();
        keys.take(&KeyboardInput {
            key_code,
            logical_key: Key::Character(text.into()),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    fn held(keys: &Keys) -> Vec<u16> {
        let mut held: Vec<_> = keys.held.values().flatten().map(|key| key.0).collect();
        held.sort_unstable();
        held
    }

    #[test]
    fn a_key_lets_go_of_what_it_pressed() {
        let mut keys = Keys::default();
        // The layout changes from QWERTZ to QWERTY while the key is down.
        press(&mut keys, KeyCode::KeyY, "z");
        assert_eq!(held(&keys), [90]);
        press(&mut keys, KeyCode::KeyY, "y");
        assert_eq!(keys.struck, [(FlashKey(90), true)]);
        release(&mut keys, KeyCode::KeyY, "y");
        assert!(held(&keys).is_empty());
    }

    #[test]
    fn one_shift_key_stays_down_without_the_other() {
        let mut keys = Keys::default();
        press(&mut keys, KeyCode::ShiftLeft, "");
        press(&mut keys, KeyCode::ShiftRight, "");
        release(&mut keys, KeyCode::ShiftLeft, "");
        assert_eq!(held(&keys), [16]);
        release(&mut keys, KeyCode::ShiftRight, "");
        assert!(held(&keys).is_empty());
    }

    #[test]
    fn the_game_does_not_see_the_keys_for_full_screen() {
        let mut keys = Keys::default();
        press(&mut keys, KeyCode::F11, "");
        assert!(keys.struck.is_empty());
        press(&mut keys, KeyCode::AltRight, "");
        press(&mut keys, KeyCode::Enter, "");
        assert!(keys.struck.is_empty());
        // Nor the repeats once Alt is up.
        release(&mut keys, KeyCode::AltRight, "");
        press(&mut keys, KeyCode::Enter, "");
        assert!(keys.struck.is_empty());
        release(&mut keys, KeyCode::Enter, "");
        press(&mut keys, KeyCode::Enter, "");
        assert_eq!(keys.struck, [(FlashKey(13), false)]);
    }

    #[test]
    fn a_key_that_was_used_up_is_gone_until_the_next_press() {
        let mut keys = Keys::default();
        press(&mut keys, KeyCode::Space, "");
        keys.use_up(FlashKey::SPACE);
        assert!(keys.struck.is_empty() && held(&keys).is_empty());
        press(&mut keys, KeyCode::Space, "");
        assert!(keys.struck.is_empty() && held(&keys).is_empty());
        release(&mut keys, KeyCode::Space, "");
        press(&mut keys, KeyCode::Space, "");
        assert_eq!(held(&keys), [32]);
    }

    #[test]
    fn the_black_bars_neither_press_nor_steer() {
        let down = Button {
            pressed: true,
            released: false,
        };
        let up = Button {
            pressed: false,
            released: true,
        };
        let mut pointer = Pointer::default();
        pointer.follow(Some(Vec2::new(600.0, 100.0)), Button::default());
        pointer.follow(Some(Vec2::new(700.0, 200.0)), down);
        assert_eq!(pointer.at, Vec2::new(600.0, 100.0));
        assert!(!pointer.inside && !pointer.pressed && !pointer.down && !pointer.moved);
        pointer.follow(Some(Vec2::new(500.0, 200.0)), Button::default());
        assert!(pointer.inside && !pointer.down);
        // Held from the stage into the bars, it still lets go.
        pointer.follow(Some(Vec2::new(500.0, 200.0)), up);
        pointer.follow(Some(Vec2::new(500.0, 200.0)), down);
        pointer.follow(Some(Vec2::new(700.0, 200.0)), Button::default());
        assert!(pointer.down);
        pointer.follow(None, up);
        assert!(!pointer.down && pointer.released);
    }
}
