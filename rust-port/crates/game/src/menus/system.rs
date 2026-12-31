//! The menu and mute buttons in the top right corner (`scripts/Main timeline.as` L793-L893).
use crate::kit::prelude::*;
use game_core::meta::options::KeyCode as FlashKey;

/// Both buttons fade to this opacity while the mouse is elsewhere.
const RESTING: f32 = 0.25;

#[derive(Component)]
struct SystemButton;

#[derive(Component)]
struct MuteButton;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, (show_mute, fade));
}

fn spawn(mut commands: Commands) {
    let menu = art::info("ui/sys-menu.png")
        .point("/stage")
        .unwrap_or_default();
    let mute = art::info("ui/sys-sound.png")
        .point("/stage")
        .unwrap_or_default();
    commands
        .spawn((
            SystemButton,
            button("ui/sys-menu.png"),
            at(menu.x, menu.y, layer::SYSTEM),
        ))
        .observe(|_: On<Clicked>, mut commands: Commands| commands.trigger(OpenOptions));
    commands
        .spawn((
            SystemButton,
            MuteButton,
            button("ui/sys-sound.png"),
            at(mute.x, mute.y, layer::SYSTEM),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            let options = session.options_mut();
            options.muted = !options.muted;
        });
}

fn show_mute(session: Res<Session>, mut buttons: Query<&mut Picture, With<MuteButton>>) {
    let name = if session.options().muted {
        "ui/sys-muted.png"
    } else {
        "ui/sys-sound.png"
    };
    for mut picture in &mut buttons {
        if picture.info.name != name {
            let frame = picture.frame;
            picture.show(name);
            picture.frame = frame;
        }
    }
}

/// Up by 10 % and down by 5 % per tick, both buttons together.
fn fade(
    time: Res<Time<Real>>,
    route: Res<State<Route>>,
    mut buttons: Query<(&Hotspot, &mut Picture, &mut Visibility), With<SystemButton>>,
) {
    let ticks = time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
    let over = buttons.iter().any(|(hotspot, ..)| hotspot.over);
    let shown = !matches!(route.get(), Route::Boot | Route::Loading);
    for (_, mut picture, mut visibility) in &mut buttons {
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let current = picture.tint.alpha();
        let next = if over {
            (current + 0.1 * ticks).min(1.0)
        } else {
            (current - 0.05 * ticks).max(RESTING)
        };
        if next != current {
            picture.set_alpha(next);
        }
    }
}

/// Escape opens the options; the window itself handles the key while it is open.
pub(super) fn open_with_escape(
    mut commands: Commands,
    keys: Res<Keys>,
    route: Res<State<Route>>,
    curtain: Res<Curtain>,
    modals: Query<(), With<Modal>>,
) {
    let escape = keys.just_pressed().any(|key| key == FlashKey(27));
    let busy = !modals.is_empty() || !curtain.is_open();
    if escape && !busy && !matches!(route.get(), Route::Boot | Route::Loading | Route::Cutscene) {
        commands.trigger(OpenOptions);
    }
}
