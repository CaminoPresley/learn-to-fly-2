//! The 48 medals: names, rewards in Bonus Points, goals and progress.
//!
//! Tables from `scripts/Main timeline.as` L1571-L1757, progress texts from L2006-L2088. The checks
//! themselves run in [`Game`](super::Game), because earning one medal can pay for the next.
//! Descriptions were drawn in the medal box; they are quoted from the Learn To Fly Wiki, spelling
//! included.

use super::save::{Profile, Stats};

/// Frames in the medal box. Two of them are not medals, see [`Medal::is_real`].
pub const MEDAL_SLOTS: usize = 50;

/// What a medal looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MedalRule {
    Days,
    DistanceTotal,
    Altitude,
    Speed,
    SeaBounces,
    /// Obstacles destroyed in one flight.
    Combo,
    StoryChallenges,
    ClassicChallenges,
    DurationTotal,
    ObstaclesTotal,
    /// Every obstacle at least once in the current game.
    EachObstacle,
    BonusPoints,
    Cash,
    /// Sum of the best scores of the three budgets.
    ArcadeScore,
    PacifistDays,
    Crash,
    ReverseTotal,
    DiveTotal,
    /// Given by an event, by index.
    Event,
    /// Keeps the later indices in place; hidden.
    Unused,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medal {
    pub index: usize,
    pub name: &'static str,
    /// Bonus Points.
    pub reward: i64,
    pub rule: MedalRule,
    pub goal: f64,
    /// Description once earned.
    pub description: &'static str,
    /// Description before that; only the secret medals have a different one.
    pub locked_description: &'static str,
}

/// Indices of the medals given by events.
pub mod event {
    pub const STORY: usize = 24;
    pub const CLASSIC: usize = 25;
    /// Usually given by its rule on entering a shop, but the budget screen has its own check.
    pub const ARCADE: usize = 26;
    /// Flying over The Wall.
    pub const ICBP: usize = 31;
    pub const GIVE_AN_INCH: usize = 33;
    pub const TAKE_A_YARD: usize = 34;
    pub const BRICK: usize = 35;
    pub const BRICK_REVENGE: usize = 36;
    pub const ROB: usize = 37;
    pub const RISE: usize = 38;
    pub const EASY_WAY: usize = 39;
    pub const ACHIEVEMENT: usize = 40;
}

/// Index of Planet Crusher, whose cutscene interrupts the flight.
pub const PLANET_CRUSHER: usize = 45;

use MedalRule::{
    Altitude, ArcadeScore, BonusPoints, Cash, ClassicChallenges, Combo, Crash, Days, DistanceTotal,
    DiveTotal, DurationTotal, EachObstacle, Event, ObstaclesTotal, PacifistDays, ReverseTotal,
    SeaBounces, Speed, StoryChallenges, Unused,
};

const fn medal(
    index: usize,
    name: &'static str,
    reward: i64,
    rule: MedalRule,
    goal: f64,
    description: &'static str,
) -> Medal {
    secret(index, name, reward, rule, goal, description, description)
}

const fn secret(
    index: usize,
    name: &'static str,
    reward: i64,
    rule: MedalRule,
    goal: f64,
    description: &'static str,
    locked_description: &'static str,
) -> Medal {
    Medal {
        index,
        name,
        reward,
        rule,
        goal,
        description,
        locked_description,
    }
}

#[rustfmt::skip]
pub static MEDALS: [Medal; MEDAL_SLOTS] = [
    medal(0, "Milestone 1", 50, Days, 10.0, "Play the game for a total of 10 game days"),
    medal(1, "Milestone 2", 100, Days, 25.0, "Play the game for a total of 25 game days"),
    medal(2, "Milestone 3", 150, Days, 75.0, "Play the game for a total of 75 game days"),
    medal(3, "Milestone 4", 250, Days, 150.0, "Play the game for a total of 150 game days"),
    medal(4, "Traveler 1", 50, DistanceTotal, 500.0, "Fly a total distance of 500 feet"),
    medal(5, "Traveler 2", 100, DistanceTotal, 5000.0, "Fly a total distance of 5000 feet"),
    medal(6, "Traveler 3", 150, DistanceTotal, 50000.0, "Fly a total distance of 50000 feet"),
    medal(7, "Traveler 4", 250, DistanceTotal, 150000.0, "Fly a total distance of 150000 feet"),
    medal(8, "High Flyer 1", 50, Altitude, 250.0, "Reach the altitude of 250 feet"),
    medal(9, "High Flyer 2", 150, Altitude, 1000.0, "Reach the altitude of 1000 feet"),
    medal(10, "Speedster 1", 50, Speed, 100.0, "Reach speeds of 100 mph"),
    medal(11, "Speedster 2", 150, Speed, 500.0, "Reach speeds of 500 mph"),
    medal(12, "Master Bouncer", 200, SeaBounces, 100.0, "Bounce a total of 100 times"),
    medal(13, "C-C-C-Combo", 200, Combo, 5.0, "Destroy all 5 obstacles in a single run"),
    medal(14, "Achiever 1", 250, StoryChallenges, 35.0, "Complete every achievement in a single game in Story Mode"),
    medal(15, "Achiever 2", 250, ClassicChallenges, 26.0, "Complete every achievement in a single game in Classic Mode"),
    medal(16, "Duration 1", 50, DurationTotal, 60.0, "Fly for a total of 60 seconds"),
    medal(17, "Duration 2", 100, DurationTotal, 300.0, "Fly for a total of 5 minutes"),
    medal(18, "Duration 3", 150, DurationTotal, 1500.0, "Fly for a total of 25 minutes"),
    medal(19, "Duration 4", 250, DurationTotal, 3600.0, "Fly for a total of 1 hour"),
    medal(20, "Destruction 1", 50, ObstaclesTotal, 1.0, "Get revenge by destroying 1 obstacle"),
    medal(21, "Destruction 2", 100, EachObstacle, 1.0, "Get revenge by destroying each obstacle at least once"),
    medal(22, "Destruction 3", 150, ObstaclesTotal, 25.0, "Get revenge by destroying 25 obstacles"),
    medal(23, "Destruction 4", 250, ObstaclesTotal, 75.0, "Get revenge by destroying 75 obstacles"),
    medal(24, "Story Mode", 500, Event, 1.0, "Complete Story Mode"),
    medal(25, "Classic Mode", 500, Event, 1.0, "Complete Classic Mode"),
    medal(26, "Arcade Mode", 500, ArcadeScore, 12500.0, "Score a total of 12,500 points or more in Arcade Mode"),
    medal(27, "Bounty Hunter 1", 100, BonusPoints, 1000.0, "Earn a total of 1000 Bonus Points"),
    medal(28, "Bounty Hunter 2", 200, BonusPoints, 5000.0, "Earn a total of 5000 Bonus Points"),
    medal(29, "Rich Bird 1", 100, Cash, 25000.0, "At some point in the game have 25,000$"),
    medal(30, "Rich Bird 2", 200, Cash, 100000.0, "At some point in the game have 100,000$"),
    medal(31, "I.C.B.P.", 250, Event, 1.0, "Intercontinental Ballistic Penguin"),
    medal(32, "", 0, Unused, 0.0, ""),
    secret(33, "Give an inch", 100, Event, 1.0, "Click on your money when in the shop to earn a dollar!", "Click something at the shop screen..."),
    secret(34, "He'll take a yard", 100, Event, 1.0, "You clicked again? You greedy bird...", "Click something at the shop screen..."),
    secret(35, "The Brick", 100, Event, 1.0, "Purchase the hidden glider, the brick", "Something's hidden in the gliders catalog..."),
    secret(36, "Revenge of The Brick", 100, Event, 1.0, "Destroy an obstacle using the brick", "Destroy an obstacle With the worst glider"),
    secret(37, "It's ROB!", 100, Event, 1.0, "Location confirmed... sending supplies", "Sometimes, when you run out of fuel at high altitudes..."),
    secret(38, "Rise!", 100, Event, 1.0, "Get some help from Zeus, because even Gods love penguins", "Sometimes, when you land on the ground..."),
    secret(39, "The easy way", 100, Event, 1.0, "Unlock Classic and Arcade Mode using the shortcut", "Know the secret handshake! (Complete the game to learn this secret)"),
    secret(40, "Achievement!", 100, Event, 1.0, "You clicked this medal!", "Something with the mouse... and this medal..."),
    medal(41, "Secret disabled", 100, Unused, 0.0, ""),
    medal(42, "Pacifist 1", 100, PacifistDays, 10.0, "In story mode, spend 10 days in a row not damaging anything"),
    medal(43, "Pacifist 2", 250, PacifistDays, 25.0, "In story mode, spend 25 days in a row not damaging anything"),
    medal(44, "Skull Crusher", 100, Crash, 350.0, "Crash to the ground with great force"),
    medal(45, "Planet Crusher", 250, Crash, 2500.0, "Crash to the ground with enough force to scar the earth!"),
    medal(46, "Reverse 1", 50, ReverseTotal, 250.0, "Fly the wrong way for a total of 250 feet"),
    medal(47, "Reverse 2", 150, ReverseTotal, 15000.0, "Fly the wrong way for a total of 15000 feet"),
    medal(48, "Dive 1", 50, DiveTotal, 100.0, "Dive into the sea for a total of 100 feet"),
    medal(49, "Dive 2", 150, DiveTotal, 1000.0, "Dive into the sea for a total of 1000 feet"),
];

impl Medal {
    /// False for the reserved index 32 and the "Secret disabled" index 41, which can't be earned
    /// and shouldn't be shown.
    pub fn is_real(&self) -> bool {
        self.rule != Unused
    }

    /// `getMedalProgress`, e.g. "37/100". Medals that are won in one go have none.
    pub fn progress(&self, profile: &Profile) -> Option<String> {
        let best = self.best(&profile.stats)?;
        Some(format!("{}/{}", best.min(self.goal).floor(), self.goal))
    }

    fn best(&self, stats: &Stats) -> Option<f64> {
        Some(match self.rule {
            Days => f64::from(stats.days),
            DistanceTotal => stats.distance,
            Altitude => stats.best_altitude,
            Speed => stats.best_speed,
            SeaBounces => f64::from(stats.sea_bounces),
            StoryChallenges => f64::from(stats.best_story_challenges),
            ClassicChallenges => f64::from(stats.best_classic_challenges),
            DurationTotal => stats.duration,
            ObstaclesTotal => f64::from(stats.obstacles_destroyed),
            BonusPoints => stats.bonus_points as f64,
            Cash => stats.best_cash as f64,
            ArcadeScore => stats.arcade_total() as f64,
            PacifistDays => f64::from(stats.best_pacifist_days),
            Crash => stats.best_crash,
            ReverseTotal => stats.reverse,
            DiveTotal => stats.dive,
            Combo | EachObstacle | Event | Unused => return None,
        })
    }
}

/// One medal as the medal box shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct MedalView {
    pub index: usize,
    pub name: &'static str,
    pub description: &'static str,
    pub earned: bool,
    /// E.g. "250 BP".
    pub reward: String,
    /// E.g. "37/100", or empty.
    pub progress: String,
}

/// The medal box, without the two hidden slots.
pub fn medal_box(profile: &Profile) -> Vec<MedalView> {
    MEDALS
        .iter()
        .filter(|medal| medal.is_real())
        .map(|medal| {
            let earned = profile.medals.get(medal.index) == Some(&true);
            MedalView {
                index: medal.index,
                name: medal.name,
                description: if earned {
                    medal.description
                } else {
                    medal.locked_description
                },
                earned,
                reward: format!("{} BP", medal.reward),
                progress: medal.progress(profile).unwrap_or_default(),
            }
        })
        .collect()
}
