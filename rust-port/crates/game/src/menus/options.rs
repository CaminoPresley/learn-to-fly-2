//! The options window: sound, quality, controls, updates, clearing the data, credits and quitting
//! (`scripts/Main timeline.as` L648-L791, `Library/!System/!SystemButtons/sys_options_menu.as`).
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use game_core::{
    flight::config::ControlMode,
    meta::options::{Control, KeyBindings, KeyCode as FlashKey, Options, Quality},
};

use super::{Slide, labelled, updates};
use crate::{kit::prelude::*, story::ForgetPopups};

pub(super) const INK: Color = Color::srgb(0.12, 0.12, 0.13);
const ESCAPE: FlashKey = FlashKey(27);

const CREDITS: &str = "This is an unofficial, non-commercial fan port. It is not made or endorsed by \
Light Bringer Games.\n\n\
Learn to Fly 2 is by Light Bringer Games, who hold the rights to its name, art and sound.\n\n\
The source is under the LBG-NCNC License v1.0. Fonts are under the SIL Open Font License. \
CREDITS.md lists everything else.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Main,
    Mouse,
    Keyboard,
    /// Waits for the new key of a control.
    Assign(Control),
    ClearData,
    Quit,
    Updates,
    Credits,
}

/// The root of the window. Changing the page rebuilds what is on it.
#[derive(Component)]
pub(super) struct Window(Page);

/// Everything that belongs to the current page.
#[derive(Component)]
struct Content;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Slider {
    Sfx,
    Music,
}

/// Position of the slider's track in the window.
#[derive(Component)]
struct Track(Slider);

#[derive(Component)]
struct Handle(Slider);

#[derive(Component)]
struct Fill(Slider);

/// Shows frame 1 while its setting is on.
#[derive(Component, Clone, Copy)]
enum Setting {
    Quality(Quality),
    Transitions,
    Animations,
    Control(ControlMode),
    Fullscreen,
    AutoUpdate,
}

pub(super) fn plugin(app: &mut App) {
    app.add_observer(open)
        .add_systems(Update, (assign_key, build, drag, show_settings).chain());
}

fn open(_: On<OpenOptions>, mut commands: Commands, windows: Query<(), With<Window>>) {
    if windows.is_empty() {
        commands.spawn((
            Window(Page::Main),
            Modal,
            at(0.0, 0.0, layer::OPTIONS),
            children![Picture::new("ui/dim.png").size(STAGE)],
        ));
    }
}

/// Makes a click on `entity` go to another page.
fn leads_to(commands: &mut Commands, entity: Entity, page: Page) {
    commands
        .entity(entity)
        .observe(move |_: On<Clicked>, mut windows: Query<&mut Window>| {
            for mut window in &mut windows {
                window.0 = page;
            }
        });
}

fn close(_: On<Clicked>, mut commands: Commands, windows: Query<Entity, With<Window>>) {
    for window in &windows {
        commands.entity(window).despawn();
    }
}

fn build(
    mut commands: Commands,
    session: Res<Session>,
    windows: Query<(Entity, Ref<Window>)>,
    content: Query<Entity, With<Content>>,
) {
    for (root, window) in &windows {
        if !window.is_changed() {
            continue;
        }
        for old in &content {
            commands.entity(old).despawn();
        }
        let name = match window.0 {
            Page::Main | Page::Updates | Page::Credits => "ui/options.png",
            Page::Mouse => "ui/controls-mouse.png",
            Page::Keyboard | Page::Assign(_) => "ui/controls-keyboard.png",
            Page::ClearData | Page::Quit => "ui/dialog.png",
        };
        let place = art::info(name).point("/stage").unwrap_or_default();
        let home = rel(place.x, place.y, 1.0);
        let panel = commands
            .spawn((Content, Picture::new(name), home, ChildOf(root)))
            .id();
        if window.is_added() {
            let above = rel(place.x, -400.0, 1.0);
            commands
                .entity(panel)
                .insert((above, Slide::new(above, home, 12.0)));
        }
        match window.0 {
            Page::Main => main_page(&mut commands, panel, &session),
            Page::Updates => updates_page(&mut commands, panel),
            Page::Credits => credits_page(&mut commands, panel),
            Page::Mouse => {
                let back = place_button(&mut commands, panel, "ui/button-back.png", 302.0, 254.0);
                leads_to(&mut commands, back, Page::Main);
            }
            Page::Keyboard => keyboard_page(&mut commands, panel, &session.options().keys, None),
            Page::Assign(control) => {
                keyboard_page(&mut commands, panel, &session.options().keys, Some(control));
            }
            Page::ClearData => {
                let yes = question(
                    &mut commands,
                    panel,
                    "Erase every saved game, medal and Bonus Point? This can't be undone.",
                );
                commands.entity(yes).observe(
                    |_: On<Clicked>,
                     mut commands: Commands,
                     mut session: ResMut<Session>,
                     windows: Query<Entity, With<Window>>| {
                        session.clear_data();
                        commands.trigger(ForgetPopups);
                        for window in &windows {
                            commands.entity(window).despawn();
                        }
                    },
                );
            }
            Page::Quit if in_menu(&session) => {
                let yes = question(&mut commands, panel, "Exit the game?");
                commands.entity(yes).observe(exit);
            }
            Page::Quit => {
                let [menu, program] = ways_out(
                    &mut commands,
                    panel,
                    "Stop playing? The current day will be lost.",
                );
                commands.entity(program).observe(exit);
                commands.entity(menu).observe(
                    |_: On<Clicked>,
                     mut commands: Commands,
                     mut session: ResMut<Session>,
                     windows: Query<Entity, With<Window>>| {
                        if let Err(refusal) = session.quit_to_menu() {
                            warn!("can't quit to the menu: {refusal}");
                        }
                        // What the day brought, not what quitting a won game has just paid.
                        commands.trigger(ForgetPopups);
                        for window in &windows {
                            commands.entity(window).despawn();
                        }
                    },
                );
            }
        }
    }
}

/// Before any game is loaded.
fn in_menu(session: &Session) -> bool {
    use game_core::meta::Screen;
    matches!(session.screen(), Screen::Loading | Screen::MainMenu)
}

/// Ends the program. Whatever is not on disk yet is written in the same frame.
fn exit(_: On<Clicked>, mut session: ResMut<Session>, mut exit: MessageWriter<AppExit>) {
    // A won game gets what it has earned, as on the way to the main menu.
    if !in_menu(&session)
        && let Err(refusal) = session.quit_to_menu()
    {
        warn!("can't settle the game before the exit: {refusal}");
    }
    exit.write(AppExit::Success);
}

fn place_button(commands: &mut Commands, panel: Entity, name: &str, x: f32, y: f32) -> Entity {
    commands
        .spawn((button(name), rel(x, y, 1.0), ChildOf(panel)))
        .id()
}

/// Fills the dialog and returns its "yes" button; "no" goes back to the options.
fn question(commands: &mut Commands, panel: Entity, text: &str) -> Entity {
    if let Some(field) = art::info("ui/dialog.png").text_box("/text") {
        commands.spawn((Label::in_box(&field, text), ChildOf(panel)));
    }
    let yes = place_button(commands, panel, "ui/button-yes.png", 62.0, 118.0);
    let no = place_button(commands, panel, "ui/button-no.png", 172.0, 118.0);
    leads_to(commands, no, Page::Main);
    yes
}

/// Fills the dialog with the way to the main menu, the way out of the program, and "no".
fn ways_out(commands: &mut Commands, panel: Entity, text: &str) -> [Entity; 2] {
    if let Some(field) = art::info("ui/dialog.png").text_box("/text") {
        commands.spawn((Label::in_box(&field, text), ChildOf(panel)));
    }
    let no = place_button(commands, panel, "ui/button-no.png", 214.0, 118.0);
    leads_to(commands, no, Page::Main);
    [("MAIN MENU", 20.0), ("EXIT GAME", 117.0)].map(|(caption, x)| {
        commands
            .spawn((
                labelled("ui/blank-small-blue.png", caption),
                rel(x, 120.0, 1.0),
                ChildOf(panel),
            ))
            .id()
    })
}

fn main_page(commands: &mut Commands, panel: Entity, session: &Session) {
    for (slider, y) in [(Slider::Sfx, 70.0), (Slider::Music, 104.0)] {
        commands
            .spawn((
                Track(slider),
                // Taller than the track, so that the handle can be grabbed anywhere.
                Hotspot::new(-8.0, -15.0, 200.0, 30.0),
                rel(150.0, y, 1.0),
                ChildOf(panel),
            ))
            .with_children(|track| {
                track.spawn((
                    Fill(slider),
                    Picture::new("ui/slider-fill.png"),
                    rel(4.0, 0.0, 0.1),
                ));
                track.spawn((
                    Handle(slider),
                    Picture::new("ui/slider-handle.png"),
                    rel(4.0, 0.0, 0.2),
                ));
            });
    }
    let radio = "ui/radio.png";
    let checkbox = "ui/checkbox.png";
    for (setting, name, x, y, caption) in [
        (Setting::Quality(Quality::Low), radio, 150.0, 147.0, "Low"),
        (
            Setting::Quality(Quality::Medium),
            radio,
            230.0,
            147.0,
            "Medium",
        ),
        (Setting::Quality(Quality::High), radio, 320.0, 147.0, "High"),
        (Setting::Transitions, checkbox, 160.0, 191.0, ""),
        (Setting::Animations, checkbox, 340.0, 191.0, ""),
        (
            Setting::Control(ControlMode::Keyboard),
            radio,
            150.0,
            232.0,
            "Keyboard",
        ),
        (
            Setting::Control(ControlMode::Mouse),
            radio,
            270.0,
            232.0,
            "Mouse",
        ),
        (Setting::Fullscreen, checkbox, 284.0, 273.0, "Fullscreen"),
    ] {
        commands
            .spawn((
                setting,
                Picture::new(name),
                Hotspot::new(
                    -14.0,
                    -14.0,
                    if caption.is_empty() { 28.0 } else { 86.0 },
                    28.0,
                )
                .sound("beep1"),
                rel(x, y, 1.0),
                ChildOf(panel),
                children![(Label::new(caption).color(INK), rel(16.0, 0.0, 0.1))],
            ))
            .observe(change_setting);
    }

    let customize = place_button(commands, panel, "ui/button-custom.png", 150.0, 254.0);
    let page = if session.options().control == ControlMode::Mouse {
        Page::Mouse
    } else {
        Page::Keyboard
    };
    leads_to(commands, customize, page);

    let clear = commands
        .spawn((
            labelled("ui/blank-small-grey.png", "CLEAR DATA"),
            rel(27.0, 257.0, 1.0),
            ChildOf(panel),
        ))
        .id();
    leads_to(commands, clear, Page::ClearData);
    let updates = commands
        .spawn((
            labelled("ui/blank-small-blue.png", "UPDATES"),
            rel(185.0, 309.0, 1.0),
            ChildOf(panel),
        ))
        .id();
    leads_to(commands, updates, Page::Updates);

    let quit = place_button(commands, panel, "ui/button-quit.png", 18.0, 306.0);
    leads_to(commands, quit, Page::Quit);
    let done = place_button(commands, panel, "ui/button-done.png", 302.0, 306.0);
    commands.entity(done).observe(close);
}

/// Covers the option rows with an empty sheet.
fn sheet(commands: &mut Commands, panel: Entity, title: &str) {
    commands.spawn((
        Sprite::from_color(Color::srgb(0.97, 0.95, 0.88), Vec2::new(382.0, 246.0)),
        rel(210.0, 169.0, 0.5),
        ChildOf(panel),
    ));
    commands.spawn((
        Label::new(title)
            .font(Font::Head)
            .size(20.0)
            .color(INK)
            .align(Align::Center),
        rel(210.0, 66.0, 1.0),
        ChildOf(panel),
    ));
}

fn updates_page(commands: &mut Commands, panel: Entity) {
    sheet(commands, panel, "Updates");
    commands
        .spawn((
            Setting::AutoUpdate,
            Picture::new("ui/checkbox.png"),
            Hotspot::new(-14.0, -14.0, 180.0, 28.0).sound("beep1"),
            rel(50.0, 104.0, 1.0),
            ChildOf(panel),
            children![(
                Label::new("Automatic updates").color(INK),
                rel(16.0, 0.0, 0.1)
            )],
        ))
        .observe(change_setting);
    updates::page(commands, panel);
    let credits = commands
        .spawn((
            labelled("ui/blank-small-blue.png", "CREDITS"),
            rel(185.0, 309.0, 1.0),
            ChildOf(panel),
        ))
        .id();
    leads_to(commands, credits, Page::Credits);
    let back = place_button(commands, panel, "ui/button-back.png", 302.0, 306.0);
    leads_to(commands, back, Page::Main);
}

fn credits_page(commands: &mut Commands, panel: Entity) {
    sheet(commands, panel, "Credits");
    commands.spawn((
        Label::new(CREDITS)
            .size(15.0)
            .color(INK)
            .width(350.0)
            .valign(Valign::Top),
        rel(35.0, 86.0, 1.0),
        ChildOf(panel),
    ));
    let back = place_button(commands, panel, "ui/button-back.png", 302.0, 306.0);
    leads_to(commands, back, Page::Updates);
}

fn keyboard_page(
    commands: &mut Commands,
    panel: Entity,
    keys: &KeyBindings,
    waiting: Option<Control>,
) {
    let info = art::info("ui/controls-keyboard.png");
    for (control, path) in [
        (Control::Left, "/left"),
        (Control::Right, "/right"),
        (Control::Boost, "/boost"),
    ] {
        let Some(field) = info.text_box(path) else {
            continue;
        };
        let [x, y, width, height] = field.rect;
        let active = waiting == Some(control);
        if active {
            commands.spawn((
                // Has "press a key" written on it.
                Picture::new("ui/key-active.png"),
                rel(x - 1.0, y - 4.0, 0.5),
                ChildOf(panel),
            ));
        } else {
            let name = keys.key(control).name();
            commands.spawn((Label::in_box(&field, name), ChildOf(panel)));
        }
        let area = commands
            .spawn((
                Hotspot::new(0.0, -4.0, width, height + 8.0).sound("beep1"),
                rel(x, y, 1.0),
                ChildOf(panel),
            ))
            .id();
        leads_to(commands, area, Page::Assign(control));
    }
    if let Some(field) = info.text_box("/note") {
        let note = if waiting.is_some() {
            "Press the new key, or Esc to keep the old one."
        } else if keys.is_custom() {
            "Click a key to change it."
        } else {
            "Click a key to change it. A and D work too."
        };
        commands.spawn((Label::in_box(&field, note), ChildOf(panel)));
    }
    let default = place_button(commands, panel, "ui/button-default.png", 18.0, 254.0);
    commands.entity(default).observe(
        |_: On<Clicked>, mut session: ResMut<Session>, mut windows: Query<&mut Window>| {
            session.options_mut().keys = KeyBindings::default();
            for mut window in &mut windows {
                window.0 = Page::Keyboard;
            }
        },
    );
    let back = place_button(commands, panel, "ui/button-back.png", 302.0, 254.0);
    leads_to(commands, back, Page::Main);
}

/// The original took any key. Escape is left out here, as it has to lead out of every screen.
fn assign_key(keys: Res<Keys>, mut session: ResMut<Session>, mut windows: Query<&mut Window>) {
    for mut window in &mut windows {
        let Page::Assign(control) = window.0 else {
            continue;
        };
        if let Some(key) = keys.just_pressed().find(|&key| key != ESCAPE) {
            session.options_mut().keys.assign(control, key);
            window.0 = Page::Keyboard;
        }
    }
}

/// One step back, and out of the window from its first page.
pub(super) fn close_with_escape(
    mut commands: Commands,
    keys: Res<Keys>,
    mut windows: Query<(Entity, &mut Window)>,
) {
    if !keys.just_pressed().any(|key| key == ESCAPE) {
        return;
    }
    for (entity, mut window) in &mut windows {
        // The key that opened the window is still "just pressed".
        if window.is_added() {
            continue;
        }
        window.0 = match window.0 {
            Page::Main => {
                commands.entity(entity).despawn();
                continue;
            }
            Page::Assign(_) => Page::Keyboard,
            Page::Credits => Page::Updates,
            _ => Page::Main,
        };
    }
}

fn change_setting(
    click: On<Clicked>,
    settings: Query<&Setting>,
    mut session: ResMut<Session>,
    mut windows: Query<&mut bevy::window::Window, With<PrimaryWindow>>,
    mut pages: Query<&mut Window>,
) {
    let Ok(&setting) = settings.get(click.entity) else {
        return;
    };
    match setting {
        Setting::Quality(quality) => session.options_mut().quality = quality,
        Setting::Transitions => {
            let options = session.options_mut();
            options.transitions = !options.transitions;
        }
        Setting::Animations => {
            let options = session.options_mut();
            options.animations = !options.animations;
        }
        Setting::AutoUpdate => {
            let options = session.options_mut();
            options.auto_update = !options.auto_update;
        }
        Setting::Control(control) => {
            session.options_mut().control = control;
            // "Customize" leads to the page of the chosen mode.
            for mut page in &mut pages {
                page.set_changed();
            }
        }
        Setting::Fullscreen => {
            for mut window in &mut windows {
                window.mode = if window.mode == WindowMode::Windowed {
                    WindowMode::BorderlessFullscreen(MonitorSelection::Current)
                } else {
                    WindowMode::Windowed
                };
            }
        }
    }
}

fn volume(options: &Options, slider: Slider) -> u8 {
    match slider {
        Slider::Sfx => options.sfx_volume,
        Slider::Music => options.music_volume,
    }
}

fn drag(
    pointer: Res<Pointer>,
    mut session: ResMut<Session>,
    tracks: Query<(&Track, &Hotspot, &GlobalTransform)>,
    mut handles: Query<(&Handle, &mut Transform)>,
    mut fills: Query<(&Fill, &mut Picture)>,
) {
    for (track, hotspot, place) in &tracks {
        // `down` ends in the frame of the release, so a click without a move still counts.
        if hotspot.down {
            let x = pointer.at.x - STAGE.x / 2.0 - place.translation().x;
            let chosen = Options::volume_at(f64::from(x));
            if volume(session.options(), track.0) != chosen {
                let options = session.options_mut();
                match track.0 {
                    Slider::Sfx => options.sfx_volume = chosen,
                    Slider::Music => options.music_volume = chosen,
                }
            }
        }
    }
    for (handle, mut transform) in &mut handles {
        let x = 4.0 + 1.76 * f32::from(volume(session.options(), handle.0));
        if transform.translation.x != x {
            transform.translation.x = x;
        }
    }
    for (fill, mut picture) in &mut fills {
        let width = 1.76 * f32::from(volume(session.options(), fill.0));
        let crop = Some(Rect::new(0.0, 0.0, width.max(0.01), picture.info.size.y));
        if picture.crop != crop {
            picture.crop = crop;
        }
    }
}

fn show_settings(
    session: Res<Session>,
    windows: Query<&bevy::window::Window, With<PrimaryWindow>>,
    mut settings: Query<(&Setting, &mut Picture)>,
) {
    let options = session.options();
    for (setting, mut picture) in &mut settings {
        let on = match *setting {
            Setting::Quality(quality) => options.quality == quality,
            Setting::Transitions => options.transitions,
            Setting::Animations => options.animations,
            Setting::AutoUpdate => options.auto_update,
            Setting::Control(control) => options.control == control,
            Setting::Fullscreen => windows
                .iter()
                .any(|window| window.mode != WindowMode::Windowed),
        };
        let frame = usize::from(on);
        if picture.frame != frame {
            picture.frame = frame;
        }
    }
}
