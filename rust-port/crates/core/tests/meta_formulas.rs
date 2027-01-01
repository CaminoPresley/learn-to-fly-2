//! Hand-worked numbers for everything that is a formula.

use game_core::flight::config::GameMode::{Classic, Story};
use game_core::meta::bonus::RampAngle;
use game_core::meta::cash::{self, Budget};
use game_core::meta::equipment::{Gauge, Slot};
use game_core::meta::options::{Control, KeyBindings, KeyCode, Options};
use game_core::meta::story::{
    Cutscene, PACIFIST_MEDAL, challenges_reward, days_reward, pacifist_frame,
};
use game_core::meta::{SaveFile, Timestamp};

#[test]
fn altitude_cash() {
    // 0.5 * 100 + 0.0021 * 100^2 = 71; x 1.1 = 78.1; x 1.35 = 95.85
    assert_eq!(cash::altitude(100.0, Story, 0), 79);
    assert_eq!(cash::altitude(100.0, Classic, 0), 96);
    // 78.1 x 1.15 = 89.8
    assert_eq!(cash::altitude(100.0, Story, 3), 90);
    // The curve changes at 500 ft: (250 + 525) x 1.1 = 852.5
    assert_eq!(cash::altitude(500.0, Story, 0), 853);
    // (250 ln(29.1) + 420) x 1.1 = (842.68 + 420) x 1.1 = 1388.95
    assert_eq!(cash::altitude(1000.0, Story, 0), 1389);
    assert_eq!(cash::altitude(0.0, Story, 0), 0);
}

#[test]
fn distance_cash() {
    // 350 x 0.58 = 203; x 1.1 = 223.3; x 1.35 = 274.05
    assert_eq!(cash::distance(350.0, Story, 0), 224);
    assert_eq!(cash::distance(350.0, Classic, 0), 275);
    assert_eq!(cash::distance(f64::NAN, Story, 0), 0);
    assert_eq!(cash::distance(f64::INFINITY, Story, 0), 0);
}

#[test]
fn duration_cash() {
    // (9.5 + 2) x 1.1 = 12.65
    assert_eq!(cash::duration(10.0, Story, 0), 13);
    // (95 + 200) x 1.1 = 324.5, but one second later only 101 + 3
    assert_eq!(cash::duration(100.0, Story, 0), 325);
    assert_eq!(cash::duration(101.0, Story, 0), 104);
    assert_eq!(cash::duration(101.0, Classic, 0), 104);
}

#[test]
fn speed_and_destruction_cash() {
    // (50 + 5) x 1.1 - 21 = 39.5
    assert_eq!(cash::speed(50.0, Story, 0), 40);
    assert_eq!(cash::speed(0.0, Story, 0), -21);
    // 1250 x 1.1
    assert_eq!(cash::destruction(1250.0, 2), 1375);
    assert_eq!(cash::destruction(1250.0, 0), 1250);
}

#[test]
fn arcade_scores() {
    let budget = Budget::Small;
    // 71 x 2.6 = 184.6; 203 x 2.6 = 527.8; 11.5 x 2.6 = 29.9; (55 - 21) x 2.6 = 88.4
    assert_eq!(budget.altitude_score(100.0), 185);
    assert_eq!(budget.distance_score(350.0), 528);
    assert_eq!(budget.duration_score(10.0), 30);
    assert_eq!(budget.speed_score(50.0), 89);
    // 832 x 0.022 = 18.3; 9500 x 0.009 = 85.5; 12500 x 0.0055 = 68.75
    assert_eq!(budget.bonus_points(832), 18);
    assert_eq!(Budget::Medium.bonus_points(9500), 86);
    assert_eq!(Budget::Large.bonus_points(12500), 69);
    assert_eq!(Budget::ALL.map(Budget::cash), [1000, 5000, 25000]);
}

#[test]
fn ending_rewards() {
    // Story counts from day 6: ln(15) x -150 + 850 = 443.8, rounded up to tens
    assert_eq!(days_reward(Story, 20), 450);
    // ln(10) x -150 + 750 = 404.6
    assert_eq!(days_reward(Classic, 10), 410);
    // Quicker than the formula can handle: the maximum. Very slow: the minimum.
    assert_eq!(days_reward(Story, 5), 500);
    assert_eq!(days_reward(Story, -2), 500);
    assert_eq!(days_reward(Story, i32::MIN), 500);
    assert_eq!(days_reward(Classic, 1), 500);
    assert_eq!(days_reward(Classic, 500), 50);
    // 0.0405 x 20^2 = 16.2; 0.073 x 10^2 = 7.3; both full sets reach 50
    assert_eq!(challenges_reward(Story, 20), 17);
    assert_eq!(challenges_reward(Classic, 10), 8);
    assert_eq!(challenges_reward(Story, 35), 50);
    assert_eq!(challenges_reward(Classic, 26), 50);
}

#[test]
fn ramp_angle_slider() {
    let stock = RampAngle::default();
    assert_eq!(
        (stock.degrees(), stock.lip_frame(), stock.slider()),
        (-40, 1, 40.0)
    );
    // ceil(-156 ln(1 - 0.00415 y) - 60): y = 2 gives -58.7, y = 114 gives 39.96
    let top = RampAngle::from_slider(2.0);
    assert_eq!((top.degrees(), top.lip_frame()), (-58, 2));
    let bottom = RampAngle::from_slider(500.0);
    // The lip divides by 114, not by the 112 px of the track: 101 x 112/114 + 1 = 100.2
    assert_eq!((bottom.degrees(), bottom.lip_frame()), (40, 100));
    // Dragged back to 40 it is almost, but not quite, the stock ramp: -31.7
    assert_eq!(RampAngle::from_slider(40.0).degrees(), -31);
    let reset = RampAngle::reset();
    assert_eq!((reset.degrees(), reset.lip_frame()), (-40, 1));
}

#[test]
fn card_gauges() {
    // The best sleigh fills the gauge, an empty stat still shows one frame.
    let best = Slot::Sleigh
        .items()
        .map(|item| Slot::Sleigh.gauges(item.index)[0]);
    assert!(best.into_iter().any(|gauge| gauge == Gauge::Fill(400)));
    assert_eq!(Slot::Glider.gauges(14)[0], Gauge::Fill(1));
    // Kite: flight 1 of 24, top speed 25 of 400
    assert_eq!(Slot::Glider.gauges(1), [Gauge::Fill(17), Gauge::Fill(25)]);
}

#[test]
fn volumes() {
    let mut options = Options::default();
    // 100 - 21.67 ln(101 - 85) = 39.9
    assert!((options.sfx_gain() - 0.399).abs() < 0.001);
    assert!((options.music_gain() - 0.299).abs() < 0.001);
    // In flight: 0.7 x 0.75 x 0.85
    assert!((options.flight_music_gain() - 0.446).abs() < 0.001);
    options.sfx_volume = 100;
    assert_eq!(options.sfx_gain(), 1.0);
    // The taper is silent just before the slider's end: 100 - 21.67 ln(101) = -0.009
    options.sfx_volume = 0;
    assert_eq!(options.sfx_gain(), 0.0);
    options.muted = true;
    assert_eq!(
        (options.music_gain(), options.flight_music_gain()),
        (0.0, 0.0)
    );
    assert_eq!(
        [0.0, 4.0, 92.0, 180.0, 300.0].map(Options::volume_at),
        [0, 0, 50, 100, 100]
    );
}

#[test]
fn key_bindings() {
    let mut keys = KeyBindings::default();
    assert!(keys.matches(Control::Left, KeyCode::A));
    assert!(keys.matches(Control::Right, KeyCode::RIGHT));
    assert!(!keys.matches(Control::Boost, KeyCode::A));
    // Pressing the stock key again changes nothing.
    keys.assign(Control::Left, KeyCode::LEFT);
    assert!(!keys.is_custom());
    // Any other key drops A and D, even once all three are back to stock.
    keys.assign(Control::Boost, KeyCode(90));
    assert_eq!(keys.key(Control::Boost).name(), "Z");
    assert!(!keys.matches(Control::Left, KeyCode::A));
    keys.assign(Control::Boost, KeyCode::SPACE);
    assert!(keys.is_custom());
}

#[test]
fn cutscene_timing() {
    for scene in Cutscene::ALL {
        assert!(scene.skippable_after() < scene.length());
    }
    assert_eq!(Cutscene::ClassicOutro.skippable_after(), 65);
    assert_eq!(Cutscene::Intro.ticks(true), 1488);
}

#[test]
fn the_pacifist_movie_has_two_lengths() {
    let frames = |nuke| -> Vec<u32> {
        (1..=Cutscene::Pacifist.ticks(nuke))
            .map(|tick| pacifist_frame(tick, nuke))
            .collect()
    };
    let with: Vec<u32> = (1..=1105).chain(1281..=1628).collect();
    assert_eq!(frames(true), with);
    let without: Vec<u32> = (1..=1105).chain(1107..=1279).chain(1500..=1628).collect();
    assert_eq!(frames(false), without);
    // The end comes once and stays.
    for nuke in [false, true] {
        assert_eq!(pacifist_frame(u32::MAX, nuke), 1628);
        assert!(frames(nuke).contains(&PACIFIST_MEDAL));
    }
}

#[test]
fn dates_are_not_padded() {
    let date = Timestamp {
        year: 2011,
        month: 3,
        day: 7,
        hour: 9,
        minute: 5,
    };
    assert_eq!(date.to_string(), "7 March 2011  9:5");
}

#[test]
fn an_empty_save_is_a_new_player() {
    let save: SaveFile = serde_json::from_str("{}").unwrap();
    assert_eq!(save, SaveFile::default());
    assert_eq!(save.clone().validated(), save);
    assert_eq!(save.profile.options.sfx_volume, 85);
    assert!(save.profile.music_owned[0]);
}
