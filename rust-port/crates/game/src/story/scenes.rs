//! The six movies.
//!
//! The sound cues are those of `scripts/Library/!Cutscenes`, frame for frame. The pictures of the
//! original only exist in its Flash file, so what is seen between the sounds is new: it follows the
//! `scenes` storyboards of `assets/art/index.json` and is timed to where each sound has its peak.

use bevy::math::vec2;
use game_core::meta::story::Cutscene;

use super::board::{
    Actor, Board, Ease, Enter, FULL, Frames, Shot, Sound, SoundCue, jitter, noise, view,
};

/// `nuke` picks the second half of the Pacifist movie; `pacifist_frame` in core has the frames that
/// each half plays.
pub fn board(scene: Cutscene, nuke: bool) -> Board {
    match scene {
        Cutscene::Intro => intro(),
        Cutscene::StoryIntro => story_intro(),
        Cutscene::StoryOutro => story_outro(),
        Cutscene::Pacifist => pacifist(nuke),
        Cutscene::ClassicOutro => classic_outro(),
    }
}

fn play(frame: u32, name: &'static str) -> SoundCue {
    SoundCue {
        frame,
        sound: Sound::Play(name),
    }
}

fn boost(frame: u32, factor: f32) -> SoundCue {
    SoundCue {
        frame,
        sound: Sound::Boost(factor),
    }
}

fn music(frame: u32, name: &'static str, looped: bool, volume: f32) -> SoundCue {
    SoundCue {
        frame,
        sound: Sound::Music {
            name,
            looped,
            volume,
        },
    }
}

fn stop_music(frame: u32) -> SoundCue {
    SoundCue {
        frame,
        sound: Sound::StopMusic,
    }
}

fn steps(frames: &[u32]) -> impl Iterator<Item = SoundCue> + '_ {
    frames.iter().map(|&frame| play(frame, "step"))
}

const CALM: usize = 0;
const SHOCK: usize = 1;
const ANGRY: usize = 2;

fn closeup(face: usize) -> Actor {
    Actor::new("scenes/penguin-closeup.png", 320.0, 266.0).index(face)
}

/// Dims whatever is behind the next actor.
fn dim(alpha: u8) -> Actor {
    Actor::block(0.0, 0.0, 640.0, 480.0, [10, 14, 24, alpha]).on_screen()
}

fn intro() -> Board {
    let snow = || {
        Actor::new("scenes/snowfall.png", 0.0, 0.0)
            .drift(-5.0, 6.0)
            .on_screen()
    };
    let stuck = || Actor::new("scenes/penguin-stuck.png", 240.0, 424.0).frames(Frames::Loop(3.0));
    // One hit at the cut, then a smooth push in: a still picture that jumps on every beat of the
    // rock track looks like the same shot starting over.
    let montage = |frame: u32, art, zoom: f32| {
        Shot::new(frame, art)
            .shake(frame, 7.0)
            .camera(view(320.0, 240.0, 1.13), view(320.0, 240.0, zoom))
            .enter(Enter::White)
    };
    Board {
        end: Cutscene::Intro.length(),
        shots: vec![
            Shot::new(1, "scenes/ice-field.png")
                .enter(Enter::Black)
                .camera(view(520.0, 240.0, 1.1), view(330.0, 240.0, 1.0))
                .camera_in(150, Ease::InOut)
                .actor(stuck())
                .actor(snow()),
            Shot::new(150, "scenes/ice-field.png")
                .caption("Learning to fly did not go as planned.")
                .camera(view(330.0, 240.0, 1.0), view(320.0, 240.0, 1.0))
                .actor(stuck())
                .actor(snow()),
            Shot::new(240, "scenes/hospital.png")
                .enter(Enter::Black)
                .caption("Three weeks later...")
                .camera(FULL, view(300.0, 242.0, 1.08)),
            Shot::new(287, "scenes/hospital-awake.png")
                .camera(view(244.0, 262.0, 1.7), view(236.0, 262.0, 1.8))
                .camera_in(100, Ease::Out)
                .shake(287, 9.0),
            Shot::new(400, "scenes/hospital-angry.png")
                .caption_at("He remembered everything.", 404, 0.8)
                .camera(view(236.0, 262.0, 1.8), view(216.0, 264.0, 2.6)),
            Shot::new(462, "scenes/hospital-angry.png")
                .caption_at("The ramp. The wind. The iceberg.", 462, 0.8)
                .camera(view(216.0, 264.0, 2.6), view(210.0, 264.0, 3.1)),
            Shot::new(524, "scenes/room.png")
                .enter(Enter::Black)
                .caption("Back home.")
                .camera(view(300.0, 250.0, 1.08), FULL)
                .actor(
                    Actor::new("scenes/penguin-walk.png", -80.0, 446.0)
                        .to(330.0, 450.0)
                        .frames(Frames::Walk),
                ),
            // Everything that was on the chair goes on the floor.
            Shot::new(583, "scenes/room.png")
                .shake(583, 10.0)
                .shake(604, 6.0)
                .camera(FULL, view(346.0, 238.0, 1.6))
                .camera_in(46, Ease::In)
                .actor(
                    Actor::new("scenes/penguin-back-type.png", 346.0, 452.0)
                        .frames(Frames::Loop(8.0)),
                ),
            Shot::new(629, "scenes/screen-search.png")
                .typed("address", "http://www.pengle.ice/", 0, 1)
                .typed("query", "penguins flying", 629, 670)
                .cleared(742)
                .typed("results", "Did you mean: penguins falling?", 694, 695)
                .cleared(742),
            Shot::new(742, "scenes/screen-search.png")
                .typed("address", "http://www.pengle.ice/", 0, 1)
                .typed("query", "how to learn to fly", 744, 800)
                .typed(
                    "results",
                    "\"Penguins can't fly\"  -  4,190,000 results\n\
                     \"Why can't penguins fly?\"  -  861,000 results\n\
                     \"Funny penguin hits iceberg\"  -  12,008,113 views",
                    816,
                    858,
                )
                .camera(FULL, view(320.0, 300.0, 1.35))
                .camera_in(194, Ease::InOut),
            Shot::new(936, "scenes/room.png")
                .shake(946, 12.0)
                .actor(dim(120))
                .actor(
                    Actor::new("scenes/newspaper.png", 320.0, 236.0)
                        .scale(0.05, 1.16)
                        .turn(-720.0, -3.0)
                        .during(936, 946),
                ),
            Shot::new(1022, "scenes/room.png")
                .camera(FULL, view(320.0, 236.0, 1.12))
                .actor(dim(90))
                .actor(closeup(ANGRY)),
            montage(1075, "scenes/montage-build.png", 1.2),
            Shot::new(1137, "scenes/room.png")
                .enter(Enter::White)
                .shake(1137, 14.0)
                .camera(view(320.0, 240.0, 1.1), view(320.0, 236.0, 1.2))
                .actor(dim(90))
                .actor(closeup(ANGRY))
                .actor(Actor::new("scenes/glass-break.png", 0.0, 0.0).on_screen()),
            montage(1200, "scenes/montage-weld.png", 1.21).actor(
                Actor::new("scenes/camera-flash.png", 340.0, 296.0)
                    .frames(Frames::One(0))
                    .flicker(0.0)
                    .tremble(3.0)
                    .scale(0.7, 0.9),
            ),
            montage(1300, "scenes/montage-ready.png", 1.22)
                .caption("This time somebody else goes first."),
        ],
        sounds: vec![
            play(1, "INTRO_wind"),
            play(287, "INTRO_wakeup"),
            music(524, "old2", true, 0.3),
            play(583, "INTRO_crashStuff"),
            play(629, "INTRO_typingShort"),
            play(742, "INTRO_typing2"),
            play(742, "INTRO_wakeup"),
            play(936, "INTRO_shortWhooshHit"),
            stop_music(1022),
            music(1075, "rock2", false, 0.95),
            play(1137, "INTRO_glassBreak"),
            stop_music(1488),
        ],
    }
}

fn story_intro() -> Board {
    let notebooks = || Actor::new("scenes/notebooks.png", 560.0, 170.0);
    let pencils = || Actor::new("scenes/pencils.png", 320.0, 420.0);
    let books = || Actor::new("scenes/books.png", 92.0, 356.0);
    let more_books = || Actor::new("scenes/books.png", 104.0, 268.0).turn(0.0, 4.0);
    let plan = || Actor::new("scenes/plan.png", 144.0, 84.0);
    let desk = |frame, step: usize| {
        let mut shot = Shot::new(frame, "scenes/desk.png")
            .actor(notebooks())
            .actor(pencils())
            .actor(more_books().turn(4.0, 4.0))
            .actor(books());
        if step > 1 {
            shot = shot.actor(plan().index(step - 1));
        }
        if step > 0 {
            shot = shot.actor(
                plan()
                    .frames(Frames::Draw(step))
                    .during(frame + 20, frame + 90),
            );
        }
        shot
    };
    // On the paper, where the drawing goes on.
    let near = view(314.0, 215.0, 1.5);
    let push = [1148, 1158, 1166, 1177, 1188, 1200, 1210, 1222, 1233, 1244];
    let mut sounds = vec![
        play(22, "STORYINTRO_lamp"),
        play(51, "STORYINTRO_droppingNotebooks"),
        play(118, "STORYINTRO_grabbingPencils"),
        play(158, "STORYINTRO_slammingPencils"),
        play(202, "STORYINTRO_droppingBooks"),
        play(243, "STORYINTRO_droppingBooks"),
        play(1042, "STORYINTRO_droppingBooks"),
        boost(1148, 1.0),
    ];
    sounds.extend(steps(&push));
    Board {
        end: Cutscene::StoryIntro.length(),
        shots: vec![
            Shot::new(1, "scenes/desk-dark.png").enter(Enter::Black),
            Shot::new(22, "scenes/desk.png")
                .shake(51, 5.0)
                .actor(notebooks().dropped(51)),
            Shot::new(118, "scenes/desk.png")
                .shake(158, 7.0)
                .shake(202, 6.0)
                .shake(243, 8.0)
                .actor(notebooks())
                .actor(pencils().dropped(158))
                .actor(more_books().dropped(243))
                .actor(books().dropped(202)),
            desk(270, 0)
                .camera(FULL, near)
                .camera_in(50, Ease::InOut)
                .caption_at("The plan:", 284, 1.0),
            desk(330, 1).camera(near, near).caption("Step 1: a ramp."),
            desk(500, 2)
                .camera(near, near)
                .caption("Step 2: someone who doesn't mind crashing."),
            desk(670, 3)
                .camera(near, near)
                .caption("Step 3: more speed. A lot more speed."),
            desk(840, 4).camera(near, near).caption("Step 4: revenge."),
            desk(990, 4)
                .actor(plan().index(4))
                .actor(
                    Actor::new("scenes/books.png", 316.0, 236.0)
                        .scale(2.6, 1.5)
                        .alpha(0.3, 1.0)
                        .ease(Ease::In)
                        .during(1036, 1042),
                )
                .camera(near, FULL)
                .camera_in(40, Ease::InOut)
                .shake(1042, 14.0),
            Shot::new(1100, "scenes/ramp-top.png")
                .enter(Enter::Black)
                .caption("Day 1.")
                .camera(FULL, view(430.0, 240.0, 1.0))
                .camera_in(147, Ease::InOut)
                .actor(
                    Actor::new("scenes/penguin-push-dummy.png", -90.0, 334.0)
                        .to(470.0, 334.0)
                        .frames(Frames::Walk),
                ),
        ],
        sounds,
    }
}

fn story_outro() -> Board {
    let chest = |frame| Actor::new("scenes/chest.png", 300.0, 424.0).index(frame);
    let watching = || Actor::new("scenes/penguin-walk-angry.png", 470.0, 446.0).mirror();
    let name = |shot: Shot| {
        shot.typed("address", "http://www.flightlessforum.ice/revenge", 0, 1)
            .typed("name_1", "Penguin", 0, 1)
    };
    // The reply is not there yet.
    let no_reply = || Actor::block(57.0, 261.0, 526.0, 154.0, [240, 244, 248, 255]);
    let news = "I did it. I destroyed the iceberg.\nAll of them, actually. Even the big one.";
    let walk_home = [341, 357, 372, 389, 404];
    let to_desk = [451, 457, 463, 469, 474, 480, 487, 490];
    let leave = [1685, 1694, 1707, 1716, 1732, 1741, 1754, 1763, 1776];
    let mut sounds = vec![
        play(1, "STORYOUTRO_icebergDeath"),
        boost(341, 1.0),
        play(507, "STORYINTRO_droppingBooks"),
        boost(519, 2.5),
        play(519, "STORYINTRO_droppingBooks"),
        boost(551, 1.7),
        play(551, "INTRO_typing2"),
        play(606, "INTRO_typingShort"),
        play(697, "Keyboard Enter"),
        play(755, "Click"),
        play(931, "STORYOUTRO_dramaticHit"),
        play(1095, "STORYOUTRO_angry"),
        play(1176, "STORYOUTRO_doorCreak"),
        play(1292, "STORYOUTRO_dragCloth"),
        play(1365, "STORYOUTRO_grabRod"),
        play(1387, "STORYOUTRO_lightBeam"),
        play(1472, "chestUnlock"),
        play(1679, "STORYOUTRO_doorBust"),
    ];
    sounds.extend(steps(&walk_home));
    sounds.extend(steps(&to_desk));
    sounds.extend(steps(&leave));
    sounds.sort_by_key(|cue| cue.frame);

    let splash = |x, frame: u32, size: f32| {
        Actor::new("effects/splash.png", x, 414.0)
            .scale(size * 0.3, size)
            .alpha(1.0, 0.0)
            .ease(Ease::Out)
            .during(frame, frame + 26)
            .gone(frame + 26)
    };
    // The crack is heard until 100; then the wall goes under with the big splash at 110.
    let sinking = Shot::new(1, "scenes/sea-sunset.png")
        .enter(Enter::Black)
        .camera(view(320.0, 240.0, 1.12), FULL)
        .camera_in(280, Ease::InOut)
        .shake(1, 8.0)
        .shake(48, 7.0)
        .shake(90, 9.0)
        .shake(108, 16.0)
        .actor(
            Actor::new("obstacles/the-wall-kill.png", 320.0, 372.0)
                .to(326.0, 372.0)
                .scale(0.12, 0.12)
                .turn(0.0, 5.0)
                .ease(Ease::In)
                .during(1, 98)
                .gone(98)
                .tremble(2.0),
        )
        .actor(
            Actor::new("obstacles/the-wall-kill.png", 326.0, 372.0)
                .to(372.0, 690.0)
                .scale(0.12, 0.12)
                .turn(5.0, 24.0)
                .ease(Ease::In)
                .during(98, 262)
                .tremble(1.5),
        )
        .actor(splash(250.0, 104, 2.6))
        .actor(splash(410.0, 108, 3.2))
        .actor(splash(320.0, 114, 3.8))
        .actor(splash(200.0, 128, 1.8))
        .actor(splash(456.0, 138, 2.2))
        .actor(splash(330.0, 160, 2.4))
        .actor(splash(270.0, 196, 1.6))
        .actor(splash(392.0, 226, 1.5))
        .actor(Actor::new("scenes/sea-front.png", 0.0, 0.0).bob(3.0, 80.0));

    let mut map = Shot::new(931, "scenes/world-map.png")
        .enter(Enter::White)
        .camera(view(320.0, 240.0, 1.9), FULL)
        .camera_in(60, Ease::Out)
        .shake(931, 10.0)
        .shake(946, 8.0)
        .shake(964, 14.0);
    // Radar rings on some of the icebergs.
    for (i, at) in [
        (215.0, 64.0),
        (463.0, 74.0),
        (197.0, 132.0),
        (311.0, 280.0),
        (558.0, 276.0),
        (224.0, 386.0),
        (490.0, 364.0),
    ]
    .into_iter()
    .enumerate()
    {
        let start = 936 + i as u32 * 9;
        map = map.actor(
            Actor::new("effects/shockwave.png", at.0, at.1)
                .index(2)
                .scale(0.03, 0.3)
                .alpha(0.9, 0.0)
                .during(start, start + 24)
                .gone(start + 24),
        );
    }

    Board {
        end: Cutscene::StoryOutro.length(),
        shots: vec![
            sinking,
            Shot::new(330, "scenes/home.png")
                .enter(Enter::Black)
                .caption("And so The Wall was no more.")
                .camera(view(560.0, 240.0, 1.0), view(330.0, 240.0, 1.0))
                .camera_in(121, Ease::InOut)
                .actor(
                    Actor::new("scenes/penguin-walk.png", 800.0, 404.0)
                        .to(310.0, 400.0)
                        .mirror()
                        .frames(Frames::Walk),
                ),
            Shot::new(451, "scenes/room.png").actor(
                Actor::new("scenes/penguin-walk.png", -70.0, 446.0)
                    .to(340.0, 450.0)
                    .frames(Frames::Walk)
                    .during(451, 496),
            ),
            // Up on the chair; it takes two tries.
            Shot::new(500, "scenes/room.png")
                .shake(507, 5.0)
                .shake(519, 9.0)
                .camera(FULL, view(330.0, 246.0, 1.04))
                .actor(
                    Actor::new("scenes/penguin-back.png", 346.0, 452.0)
                        .arc(34.0)
                        .during(500, 507)
                        .gone(511),
                )
                .actor(
                    Actor::new("scenes/penguin-back.png", 346.0, 452.0)
                        .arc(58.0)
                        .during(511, 519),
                ),
            Shot::new(544, "scenes/room.png")
                .caption("Time to tell the world.")
                .camera(view(330.0, 246.0, 1.04), view(346.0, 238.0, 1.5))
                .camera_in(62, Ease::In)
                .actor(
                    Actor::new("scenes/penguin-back-type.png", 346.0, 452.0)
                        .frames(Frames::Loop(10.0)),
                ),
            name(Shot::new(606, "scenes/screen-forum.png"))
                .typed("post_1", news, 606, 690)
                .shake(697, 3.0)
                .actor(no_reply()),
            name(Shot::new(755, "scenes/screen-forum.png"))
                .typed("post_1", news, 0, 1)
                .typed("name_2", "Pigeon", 0, 1)
                .typed("post_2", "lol.", 755, 756)
                .cleared(800)
                .typed("post_2", "lol.\nyou know there are more, right?", 800, 801)
                .camera(FULL, view(300.0, 300.0, 1.45))
                .camera_in(131, Ease::InOut),
            Shot::new(886, "scenes/room.png")
                .camera(FULL, view(320.0, 230.0, 1.06))
                .actor(dim(90))
                .actor(closeup(CALM)),
            map,
            Shot::new(1010, "scenes/world-map.png")
                .camera(FULL, view(320.0, 236.0, 1.1))
                .actor(dim(110))
                .actor(closeup(SHOCK)),
            Shot::new(1095, "scenes/room.png")
                .camera(view(320.0, 236.0, 1.0), view(320.0, 226.0, 1.35))
                .shake(1095, 6.0)
                .shake(1140, 12.0)
                .actor(dim(110))
                .actor(closeup(ANGRY).tremble(2.0)),
            Shot::new(1176, "scenes/cellar.png")
                .enter(Enter::Black)
                .caption("He had hoped it wouldn't come to this.")
                .camera(view(340.0, 244.0, 1.12), FULL)
                .actor(chest(0))
                .actor(Actor::new("scenes/cloth.png", 300.0, 424.0))
                .actor(
                    Actor::new("scenes/penguin-walk-angry.png", 720.0, 446.0)
                        .to(470.0, 446.0)
                        .mirror()
                        .frames(Frames::Walk)
                        .during(1196, 1276),
                ),
            Shot::new(1292, "scenes/cellar.png")
                .camera(FULL, view(320.0, 290.0, 1.25))
                .camera_in(70, Ease::InOut)
                .actor(chest(0))
                .actor(
                    Actor::new("scenes/cloth.png", 300.0, 424.0)
                        .frames(Frames::Play(0, 3))
                        .during(1292, 1330),
                )
                .actor(watching()),
            Shot::new(1365, "scenes/cellar.png")
                .camera(view(320.0, 290.0, 1.25), view(310.0, 300.0, 1.35))
                .actor(
                    Actor::new("scenes/light-beam.png", 300.0, 362.0)
                        .alpha(0.0, 1.0)
                        .flicker(0.75)
                        .during(1387, 1405),
                )
                .actor(
                    Actor::new("scenes/rod.png", 300.0, 372.0)
                        .to(300.0, 262.0)
                        .ease(Ease::Out)
                        .during(1365, 1400),
                )
                .actor(chest(1))
                .actor(watching()),
            Shot::new(1472, "scenes/cellar.png")
                .camera(view(310.0, 300.0, 1.35), view(310.0, 300.0, 1.35))
                .shake(1472, 7.0)
                .actor(chest(0))
                .actor(watching()),
            Shot::new(1503, "scenes/cellar.png")
                .caption_at("143,219 icebergs.", 1510, 0.6)
                .camera(FULL, view(320.0, 230.0, 1.15))
                .actor(dim(90))
                .actor(closeup(ANGRY)),
            Shot::new(1617, "scenes/home.png")
                .enter(Enter::Black)
                .caption("It's going to be a long week.")
                .camera(view(320.0, 240.0, 1.0), view(312.0, 262.0, 1.12)),
            Shot::new(1679, "scenes/home-door-open.png")
                .shake(1679, 15.0)
                .camera(view(320.0, 240.0, 1.06), view(570.0, 240.0, 1.0))
                .camera_in(103, Ease::InOut)
                .actor(
                    Actor::new("scenes/penguin-push-chest.png", 330.0, 402.0)
                        .to(840.0, 404.0)
                        .frames(Frames::Walk),
                )
                .actor(
                    Actor::new("scenes/splinters.png", 304.0, 380.0)
                        .scale(0.4, 1.7)
                        .alpha(1.0, 0.0)
                        .ease(Ease::Out)
                        .during(1679, 1706)
                        .gone(1706),
                ),
        ],
        sounds,
    }
}

const CONFETTI: [[u8; 3]; 5] = [
    [226, 58, 46],
    [242, 182, 50],
    [40, 178, 214],
    [70, 176, 74],
    [247, 243, 227],
];

fn classic_outro() -> Board {
    let name = |shot: Shot| {
        shot.typed("address", "http://www.flightlessforum.ice/i-can-fly", 0, 1)
            .typed("name_1", "Penguin", 0, 1)
    };
    let no_reply = || Actor::block(57.0, 261.0, 526.0, 154.0, [240, 244, 248, 255]);
    let news = "Six thousand feet. No walls, no icebergs.\nI can fly.";
    let flash = || {
        Actor::new("scenes/camera-flash.png", 320.0, 372.0)
            .sparkle()
            .on_screen()
    };
    let glide = |from, to| {
        Actor::new("scenes/penguin-glide.png", from, 0.0)
            .to(to, 0.0)
            .frames(Frames::Loop(2.0))
            .bob(7.0, 70.0)
    };
    let mut first = glide(-130.0, 380.0).turn(6.0, -4.0).ease(Ease::Out);
    first.at[0].y = 330.0;
    first.at[1].y = 196.0;
    let mut second = glide(380.0, 800.0).turn(-4.0, -10.0).ease(Ease::In);
    second.at[0].y = 196.0;
    second.at[1].y = 110.0;
    let gull = |x: f32, y: f32, size: f32| {
        Actor::new("scenes/seagulls.png", x - 90.0, y)
            .to(x + 560.0, y - 46.0)
            .scale(size, size)
            .frames(Frames::Loop(5.0))
            .bob(5.0, 46.0)
    };
    let mut sounds = vec![
        play(2, "CLASSICOUTRO_wind"),
        play(315, "CLASSICOUTRO_birds"),
        play(413, "INTRO_typing2"),
        play(517, "Click"),
        play(589, "Click"),
        boost(606, 1.2),
        play(606, "CLASSICOUTRO_doorbell"),
        boost(841, 1.0),
        play(841, "ending1"),
        play(842, "CLASSICOUTRO_bulletTime"),
        play(847, "CLASSICOUTRO_bulletTime"),
    ];
    sounds.extend(steps(&[
        694, 702, 707, 712, 718, 724, 727, 803, 809, 821, 828, 833, 840, 845, 850,
    ]));
    sounds.sort_by_key(|cue| cue.frame);
    let mut party = Shot::new(1350, "ending/classic.png")
        .enter(Enter::White)
        .caption_at("The end. For now.", 1400, 0.6)
        .camera(view(300.0, 260.0, 1.1), FULL)
        .camera_in(240, Ease::InOut);
    for piece in 0..36 {
        let x = noise(piece, 41) * 640.0;
        let [r, g, b] = CONFETTI[piece as usize % CONFETTI.len()];
        let spin = 1400.0 * (noise(piece, 42) - 0.5);
        // Half of it is in the air when the picture appears.
        let start = noise(piece, 43) * 480.0 - 500.0;
        let speed = 1.8 + 1.8 * noise(piece, 44);
        party = party.actor(
            Actor::block(x, start, 5.0, 8.0, [r, g, b, 255])
                .to(
                    x + 80.0 * (noise(piece, 45) - 0.5),
                    start + speed * (Cutscene::ClassicOutro.length() - 1350) as f32,
                )
                .turn(0.0, spin),
        );
    }
    Board {
        end: Cutscene::ClassicOutro.length(),
        shots: vec![
            Shot::new(1, "scenes/sunset.png")
                .enter(Enter::Black)
                .camera(view(300.0, 252.0, 1.12), view(330.0, 236.0, 1.06))
                .actor(first),
            Shot::new(315, "scenes/sunset.png")
                .caption("They said penguins can't fly.")
                .camera(view(330.0, 236.0, 1.06), FULL)
                .actor(gull(20.0, 150.0, 1.0))
                .actor(gull(-30.0, 190.0, 0.8))
                .actor(gull(-60.0, 120.0, 0.7))
                .actor(second),
            name(Shot::new(413, "scenes/screen-forum.png"))
                .typed("post_1", news, 413, 471)
                .actor(no_reply()),
            name(Shot::new(517, "scenes/screen-forum.png"))
                .typed("post_1", news, 0, 1)
                .typed("name_2", "Pigeon", 0, 1)
                .typed("post_2", "pics or it didn't happen", 517, 518)
                .cleared(589)
                // Explains who rings the bell on 606.
                .typed(
                    "post_2",
                    "pics or it didn't happen\n\nyou know what? open your door.",
                    589,
                    590,
                )
                .camera(FULL, view(320.0, 280.0, 1.15)),
            Shot::new(606, "scenes/room.png")
                .caption("*ding dong*")
                .shake(606, 4.0)
                .camera(view(346.0, 250.0, 1.12), FULL)
                .actor(Actor::new("scenes/penguin-back.png", 346.0, 452.0)),
            Shot::new(694, "scenes/room.png").actor(
                Actor::new("scenes/penguin-walk.png", 346.0, 452.0)
                    .to(740.0, 452.0)
                    .frames(Frames::Walk)
                    .during(694, 742),
            ),
            Shot::new(770, "scenes/home.png")
                .camera(view(320.0, 240.0, 1.0), view(420.0, 246.0, 1.12))
                .camera_in(72, Ease::InOut)
                .actor(
                    Actor::new("scenes/penguin-walk.png", 304.0, 400.0)
                        .to(470.0, 404.0)
                        .frames(Frames::Walk)
                        .alpha(1.0, 1.0)
                        .during(800, 841),
                ),
            Shot::new(842, "scenes/crowd.png")
                .enter(Enter::White)
                .camera(view(320.0, 300.0, 1.5), view(320.0, 280.0, 1.3))
                .camera_in(118, Ease::Out)
                .actor(flash()),
            Shot::new(960, "scenes/home.png")
                .camera(view(420.0, 200.0, 1.0), view(420.0, 200.0, 1.06))
                .actor(dim(60))
                .actor(Actor {
                    at: [vec2(420.0, 226.0); 2],
                    ..closeup(SHOCK)
                })
                .actor(flash().alpha(0.7, 0.7)),
            Shot::new(1040, "scenes/crowd.png")
                .camera(view(320.0, 280.0, 1.3), FULL)
                .camera_in(300, Ease::InOut)
                .caption_at("It happened.", 1100, 0.6)
                .actor(flash()),
            party,
        ],
        sounds,
    }
}

fn pacifist(nuke: bool) -> Board {
    let dummy = || Actor::new("scenes/dummy-reentry.png", 0.0, 0.0).frames(Frames::Loop(8.0));
    let fly = |from: (f32, f32), to: (f32, f32), size: f32, start, end| {
        let turn = (to.1 - from.1).atan2(to.0 - from.0).to_degrees();
        let mut actor = dummy()
            .scale(size, size)
            .turn(turn, turn)
            .during(start, end)
            .tremble(1.5);
        actor.at = [vec2(from.0, from.1), vec2(to.0, to.1)];
        actor
    };
    let town = || view(320.0, 262.0, 1.1);
    let mut shots = vec![
        // The whoosh peaks 33 frames in.
        Shot::new(1, "scenes/stratosphere.png")
            .enter(Enter::Black)
            .camera(view(320.0, 240.0, 1.12), FULL)
            .actor(fly((-300.0, 340.0), (900.0, 90.0), 0.8, 8, 62))
            // Back again, far away over the horizon.
            .actor(fly((700.0, 170.0), (-60.0, 330.0), 0.13, 84, 232).tremble(0.3)),
        Shot::new(234, "scenes/stratosphere.png")
            .caption("Some fly for revenge.")
            .actor(fly((-240.0, 120.0), (880.0, 230.0), 0.5, 236, 268))
            .actor(fly((690.0, 60.0), (330.0, 200.0), 0.1, 280, 360).tremble(0.3)),
        Shot::new(360, "scenes/stratosphere.png")
            .caption_at("Some fly to break things.", 360, 0.45)
            .actor(fly((330.0, 200.0), (70.0, 360.0), 0.1, 360, 418).tremble(0.3))
            .actor(
                Actor::new("scenes/camera-flash.png", 70.0, 372.0)
                    .index(0)
                    .scale(0.1, 0.45)
                    .alpha(1.0, 0.0)
                    .ease(Ease::Out)
                    .during(418, 436)
                    .gone(436),
            ),
        // Right past the camera; loudest 33 frames in.
        Shot::new(444, "scenes/stratosphere.png")
            .shake(477, 14.0)
            .actor(fly((-900.0, 300.0), (1500.0, 210.0), 2.4, 460, 494)),
        Shot::new(521, "scenes/sunset.png")
            .enter(Enter::Black)
            .caption_at(
                "But one of them flew all this way without hurting anyone.",
                521,
                1.0,
            )
            .camera(view(320.0, 230.0, 1.1), view(320.0, 236.0, 1.05)),
        Shot::new(626, "scenes/sunset.png")
            .caption_at("Not one snowman. Not one iceberg. Until now.", 626, 0.27)
            .camera(view(320.0, 236.0, 1.05), FULL)
            .actor(fly((-160.0, 30.0), (470.0, 290.0), 0.7, 630, 818)),
        // Whoosh, and the card slams in 10 frames later.
        Shot::new(808, "scenes/sunset.png")
            .camera(FULL, view(440.0, 270.0, 2.2))
            .camera_in(10, Ease::In)
            .actor(fly((437.0, 276.0), (470.0, 290.0), 0.7, 808, 818)),
        Shot::new(818, "scenes/title-card.png")
            .enter(Enter::White)
            .shake(818, 16.0)
            .camera(view(330.0, 240.0, 1.12), FULL)
            .camera_in(136, Ease::Out),
        // He bounces off the snow behind the houses at 993, where the crash is in the sound, and
        // comes down a second time at 1106.
        Shot::new(954, "scenes/town.png")
            .camera(FULL, town())
            .camera_in(100, Ease::InOut)
            .shake(993, 13.0)
            .actor(fly((-260.0, -170.0), (96.0, 340.0), 0.7, 962, 993).gone(993))
            .actor(
                Actor::new("effects/snow-boom.png", 96.0, 372.0)
                    .scale(0.4, 1.7)
                    .alpha(1.0, 0.0)
                    .ease(Ease::Out)
                    .during(993, 1024)
                    .gone(1024),
            )
            .actor(fly((96.0, 340.0), (260.0, -260.0), 0.7, 993, 1022).gone(1022))
            .actor(fly((290.0, -300.0), (322.0, 270.0), 0.7, 1082, 1106).ease(Ease::In)),
    ];
    if nuke {
        shots.extend([
            // Half a second in which it could have been a dud.
            Shot::new(1281, "scenes/town-crash.png")
                .shake(1281, 12.0)
                .camera(town(), town()),
            Shot::new(1295, "scenes/town-nuke.png")
                .enter(Enter::White)
                .shake(1307, 14.0)
                .shake(1330, 14.0)
                .shake(1360, 12.0)
                .shake(1400, 8.0)
                .camera(view(320.0, 262.0, 1.25), FULL)
                .camera_in(170, Ease::Out)
                .actor(
                    Actor::new("scenes/mushroom-cloud.png", 320.0, 430.0)
                        .frames(Frames::Play(0, 4))
                        .scale(0.9, 1.05)
                        .during(1300, 1400),
                ),
        ]);
    } else {
        let mut hit = Shot::new(1107, "scenes/town-crash.png")
            .shake(1107, 16.0)
            .shake(1140, 7.0)
            .shake(1170, 5.0)
            .camera(town(), view(320.0, 280.0, 1.4))
            .caption_at("Oops.", 1190, 0.5);
        for i in 0..5 {
            let x = 250.0 + 36.0 * i as f32;
            hit = hit.actor(
                Actor::new("effects/white-smoke.png", x, 300.0)
                    .to(x + (noise(i, 3) - 0.5) * 120.0, 240.0 - 60.0 * noise(i, 4))
                    .frames(Frames::Play(0, 11))
                    .scale(0.8, 1.9)
                    .alpha(0.9, 0.0)
                    .during(1107, 1150 + i * 7)
                    .gone(1150 + i * 7),
            );
        }
        shots.push(hit);
    }
    shots.push(
        Shot::new(1500, "scenes/pacifist-finale.png")
            .enter(if nuke { Enter::White } else { Enter::Black })
            .caption_at(
                if nuke {
                    "At least it's quiet now."
                } else {
                    "Give peace a chance. And a new roof."
                },
                1512,
                0.7,
            )
            .camera(view(320.0, 280.0, 1.2), FULL),
    );
    let mut sounds = vec![
        play(1, "PACIFIST_whoosh"),
        play(234, "PACIFIST_whoosh2"),
        play(360, "INTRO_typing2"),
        play(444, "PACIFIST_flyBy"),
        play(521, "INTRO_typing2"),
        play(626, "typingLong"),
        play(808, "PACIFIST_borderlandsIntroSound"),
        play(954, "PACIFIST_whooshNCrash"),
    ];
    sounds.push(if nuke {
        play(1295, "PACIFIST_nuclear")
    } else {
        play(1107, "PACIFIST_houseCrash")
    });
    Board {
        end: Cutscene::Pacifist.length(),
        shots,
        sounds,
    }
}

/// Plays over the frozen flight (`!planetCrusher/planetCrusher.as`).
pub fn planet_crusher() -> Board {
    const IMPACT: (f32, f32) = (320.0, 125.0);
    let planet = |frames| Actor::new("scenes/planet.png", 320.0, 250.0).frames(frames);
    let mut breaking = Shot::new(62, "scenes/space.png")
        .shake(62, 9.0)
        .actor(planet(Frames::Play(0, 5)).during(62, 226))
        .actor(
            Actor::new("scenes/impact-ring.png", IMPACT.0, IMPACT.1)
                .frames(Frames::Play(0, 3))
                .scale(0.5, 1.6)
                .alpha(1.0, 0.0)
                .during(62, 92)
                .gone(92),
        );
    // Frame 85: 26 pieces with a random speed, size, spin and opacity.
    for piece in 0..=25 {
        let roll = |channel| noise(piece, channel);
        let speed = vec2(-2.0 + roll(1) * 4.0, -roll(2) * 3.0);
        // `vx *= 0.97` adds up to this over the 141 frames until the planet falls apart.
        let way = vec2(speed.x * 33.0, speed.y * 141.0);
        breaking = breaking.actor(
            Actor::new("effects/planet-particle.png", IMPACT.0, IMPACT.1)
                .to(IMPACT.0 + way.x, IMPACT.1 + way.y)
                .index(piece as usize % 4)
                .scale(0.2 + roll(3) * 0.6, 0.2 + roll(3) * 0.6)
                .alpha(0.2 + roll(4) * 0.8, 0.2 + roll(4) * 0.8)
                .turn(0.0, (-10.0 + roll(5) * 20.0) * 141.0)
                .during(85, 226),
        );
    }
    // Frames 136 to 161 shake harder and harder, then it calms down quickly.
    for (step, frame) in (136..161).step_by(3).enumerate() {
        breaking = breaking.shake(frame, 0.8 + step as f32 * 0.45);
    }
    let mut apart = Shot::new(226, "scenes/space.png")
        .enter(Enter::White)
        .shake(226, 12.0)
        .actor(
            Actor::new("effects/shockwave.png", 320.0, 250.0)
                .frames(Frames::Play(0, 5))
                .scale(0.6, 2.6)
                .alpha(1.0, 0.0)
                .during(226, 262)
                .gone(262),
        )
        .actor(
            Actor::new("scenes/planet-left.png", 320.0, 250.0)
                .to(236.0, 266.0)
                .turn(0.0, -16.0)
                .ease(Ease::Out),
        )
        .actor(
            Actor::new("scenes/planet-right.png", 320.0, 250.0)
                .to(404.0, 236.0)
                .turn(0.0, 14.0)
                .ease(Ease::Out),
        );
    for piece in 0..40 {
        let way = jitter(1000.0 + piece as f32) * vec2(300.0, 240.0);
        let size = 0.3 + noise(piece, 21) * 0.9;
        apart = apart.actor(
            Actor::new("effects/planet-particle.png", 320.0, 250.0)
                .to(320.0 + way.x, 250.0 + way.y)
                .index(piece as usize % 4)
                .scale(size, size)
                .turn(0.0, 400.0 * (noise(piece, 22) - 0.5))
                .ease(Ease::Out),
        );
    }
    Board {
        end: 276,
        shots: vec![
            Shot::new(1, "scenes/space.png")
                .enter(Enter::White)
                .actor(planet(Frames::One(0)))
                .actor(
                    Actor::new("scenes/dummy-reentry.png", 60.0, -200.0)
                        .to(316.0, 118.0)
                        .frames(Frames::Loop(10.0))
                        .turn(52.0, 52.0)
                        .scale(0.9, 0.12)
                        .during(6, 62),
                ),
            breaking,
            apart,
        ],
        sounds: vec![
            play(62, "planetCrusherDeep"),
            play(144, "planetCrusherSlow"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kit::prelude::art, story::board::Look};
    use serde_json::Value;

    fn boards() -> Vec<(&'static str, Board)> {
        vec![
            ("intro", board(Cutscene::Intro, false)),
            ("story_intro", board(Cutscene::StoryIntro, false)),
            ("story_outro", board(Cutscene::StoryOutro, false)),
            ("classic_outro", board(Cutscene::ClassicOutro, false)),
            ("pacifist", board(Cutscene::Pacifist, false)),
            ("pacifist", board(Cutscene::Pacifist, true)),
            ("planet_crusher", planet_crusher()),
        ]
    }

    fn json(path: &str) -> Value {
        serde_json::from_slice(art::asset(path).expect("embedded")).expect("valid")
    }

    #[test]
    fn everything_the_scenes_name_exists() {
        let cues = json("audio/cues.json");
        let cues: Vec<&str> = cues["cues"]
            .as_array()
            .expect("a list")
            .iter()
            .filter_map(|cue| cue["cue"].as_str())
            .collect();
        for (name, board) in boards() {
            for picture in board.pictures() {
                assert!(!art::info(picture).name.is_empty(), "{name}: {picture}");
            }
            for shot in &board.shots {
                for typed in &shot.typed {
                    let field = art::info(shot.background).text_box(&format!("/{}", typed.slot));
                    assert!(
                        field.is_some(),
                        "{name}: {} {}",
                        shot.background,
                        typed.slot
                    );
                }
                for actor in &shot.actors {
                    if let (Look::Art(picture), Frames::One(frame)) = (actor.look, actor.frames) {
                        assert!(
                            frame < art::info(picture).frames,
                            "{name}: {picture} {frame}"
                        );
                    }
                }
            }
            for cue in &board.sounds {
                if let Sound::Play(sound) | Sound::Music { name: sound, .. } = cue.sound {
                    assert!(cues.contains(&sound), "{name}: {sound}");
                }
                assert!(cue.frame <= board.end, "{name}: {cue:?}");
            }
            assert_eq!(board.shots[0].frame, 1, "{name}");
            assert!(
                board.shots.is_sorted_by(|a, b| a.frame < b.frame),
                "{name}: the shots are out of order"
            );
            assert!(
                board.shots.iter().all(|shot| shot.frame < board.end),
                "{name}"
            );
        }
    }

    /// A still that is jolted again and again looks as if its shot started over.
    #[test]
    fn the_montage_hits_once_per_picture() {
        let intro = board(Cutscene::Intro, false);
        let montage: Vec<&Shot> = intro
            .shots
            .iter()
            .filter(|shot| shot.background.starts_with("scenes/montage-"))
            .collect();
        assert_eq!(montage.len(), 3);
        for shot in montage {
            assert_eq!(shot.shakes.len(), 1, "{}", shot.background);
        }
    }

    /// Every picture of the storyboards that came with the art is used in its scene.
    #[test]
    fn nothing_of_the_storyboards_is_left_out() {
        let index = json("art/index.json");
        let mut missing = Vec::new();
        for (name, scene) in index["scenes"].as_object().expect("a map") {
            let used: Vec<&str> = boards()
                .iter()
                .filter(|(board, _)| board == name)
                .flat_map(|(_, board)| board.pictures().collect::<Vec<_>>())
                .collect();
            for shot in scene["shots"].as_array().expect("a list") {
                let actors = shot["actors"].as_array().into_iter().flatten();
                let named = std::iter::once(&shot["background"])
                    .chain(actors.map(|actor| &actor["art"]))
                    .filter_map(Value::as_str);
                missing.extend(
                    named
                        .filter(|picture| !used.contains(picture))
                        .map(|picture| format!("{name}: {picture}")),
                );
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
