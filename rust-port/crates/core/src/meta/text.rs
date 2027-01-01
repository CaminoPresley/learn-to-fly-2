//! Notes, hints, tutorials and other words that only decorate the rules.
//!
//! The original drew nearly all of these inside its artwork, so the scripts don't contain them.
//! [`LOADING_COMMENTS`], [`LOADING_DONE`], the first two [`SHOP_NOTES`] and the first four
//! [`MAP_HINTS`] are quoted from the Learn To Fly Wiki, and the two spoken secrets and two of the
//! three day quotes come from the scripts. Everything else is new and written to fit; the counts
//! match the original (25 notes, 22 hints, 8 ending comments per mode, tutorial pages).

use serde::{Deserialize, Serialize};

use super::pick;
use crate::flight::rng::Rng;

/// Shown while loading, a new one every 6 seconds.
pub static LOADING_COMMENTS: [&str; 29] = [
    "Recovering from violent crash...",
    "Rebuilding confidence...",
    "Clinging to old dreams...",
    "Finding new hope...",
    "Planning evil revenge...",
    "Waiting on global warming...",
    "Waking out of coma...",
    "Fueling HATRED TOWARDS ICEBERGS...",
    "Healing a fractured flipper...",
    "Replacing bandage...",
    "Just sleeping now...",
    "Being unconscious...",
    "Healing from ego injury...",
    "Actually we're just loading the game...\n...how boring is that?",
    "Applying makeup...   wait, what?",
    "\"Penguin? PENGUIIIIIIIIIIIIIN!\"\nColonel Campbell",
    "\"It's time to kick *** and chew bubble gum...\n...but you're in a coma.\"\nDuke Nukem",
    "\"They came from - - - - - - - - behind!!!\"\nFamous last words of a penguin\nbefore falling into a coma.",
    "\"all your flyings are belong to us.\"\nIcebergs",
    "\"I'll be back\"\nPenguin",
    "\"I did not fail! I just found a way to\nviolently crash into an iceberg.\"\nPretty sure that's from Thomas A. Edison",
    "\"...................................\"\nGordon Freeman",
    "\"Wait for the game to load, would you kindly.\"\nAtlas",
    "\"Pills here!\"\nBut it was too late, louis...",
    "\"Hey! Hey! Listen! Hey! Hey!  ...   hey!\"\nSome fairy who tried to wake  you up...",
    "\"Try a somersault!\"\nValuable advice from Peppy Hare",
    "\"You want the truth? YOU CAN'T HANDLE THE TRUTH!\nPENGUINS - DON'T - FLY!\"\nPenguin Jessep",
    "\"Rise from your grave!\"\nZeus",
    "\"It's a trap!\"\nAdmiral Ackbar",
];

pub const LOADING_DONE: &str = "The Emperor strikes back";

/// Picks a loading comment other than `current`.
pub fn next_loading_comment(current: Option<usize>, rng: &mut Rng) -> usize {
    loop {
        let next = pick(rng, LOADING_COMMENTS.len());
        if Some(next) != current {
            return next;
        }
    }
}

/// Sticky notes on the shop's wall. Two different ones are up at a time.
pub static SHOP_NOTES: [&str; 25] = [
    "They say there are no icebergs in Africa! But I can't fly there...",
    "Maybe just wait for Global Warming...",
    "To do:\n1. Learn to fly\n2. Revenge\n3. Buy milk",
    "Dear Iceberg,\nThis isn't over.\n- Penguin",
    "Flightless bird?\nWe'll see about that.",
    "Doctor said no flying for 6 weeks.\nThe dummy didn't hear a thing.",
    "Reminder: the dummy is NOT insured.",
    "Newton had an apple.\nI have an iceberg.",
    "Duct tape: 3 rolls\nMore duct tape: 5 rolls",
    "Landing is easy.\nLanding twice is the hard part.",
    "Physics homework:\ndrag, lift, gravity, regret",
    "Lost: one flipper bandage.\nReward: 1 fish.",
    "Ask the seal about renting a crane.",
    "It's not falling if you do it on purpose.",
    "Idea: bigger rocket.\nBetter idea: TWO bigger rockets.",
    "Titanic: 0\nIceberg: 1\nPenguin: loading...",
    "Return the library book on aerodynamics.\n(Due 3 years ago.)",
    "Remember: helmet on the dummy,\nnot on the lunch box.",
    "Ostriches gave up.\nI won't.",
    "Snow in the engine again. Thanks, South Pole.",
    "If it moves and shouldn't: duct tape.\nIf it doesn't and should: rocket.",
    "Mom called. Told her I work in aviation.",
    "The pigeon next door won't stop showing off.",
    "Fish budget: 5 $\nRocket budget: everything else",
    "Day 1 was a warm-up.\nSo was every day after that.",
];

/// Tips pinned to the map before a flight.
pub static MAP_HINTS: [&str; 22] = [
    "Complete Challenges to earn some extra cash along with your regular earnings.",
    "Obstacles too hard to destroy? Try Global Warming at the Bonus Shop!",
    "Beat the game to unlock Classic and Arcade Mode",
    "Arcade Mode is perfect to earn more Bonus Points and challenge your friends to beat your scores!",
    "Damage stays! An obstacle you hit today is still hurt tomorrow.",
    "Hit obstacles as fast as you can. Speed times payload equals pain.",
    "Heavier payloads hit harder. Explosives go off when the hit alone wasn't enough.",
    "Flying above your glider's top speed? That's the redzone, and it slows you down.",
    "Point your nose down to gain speed, then pull up to trade it for altitude.",
    "Keep some fuel for later. The best moment to boost is when you're already fast.",
    "Every Medal pays Bonus Points. Spend them on upgrades you keep forever.",
    "Bonus Shop upgrades stay with you, even when you start a new game.",
    "Hit the water fast and flat and you'll bounce like a stone.",
    "Active sleighs need your help: press a key at the very end of the ramp.",
    "You can skip levels when upgrading the ramp. You only pay for the one you pick.",
    "A 4-shot boost has four stages. Spread them out!",
    "Destroy more than one obstacle in a single flight for a Combo.",
    "Your game is saved by itself after every day. Use the other files to keep more than one.",
    "Propelled gliders carry their own fuel and don't need speed to stay up.",
    "A longer ramp gives you speed, a higher one gives you time.",
    "Prefer the mouse? Change your controls in the options menu.",
    "The faster you finish the game, the more Bonus Points you get at the end.",
];

/// What the thrown-back dummy hears (`Library/!Secrets/!riseFromYourGrave.as`), typed out one
/// letter every two ticks.
pub const RISE_SPEECH: &str = "I command you to rise\nfrom the snow\nand fly some more";
/// What the robot says before dropping fuel.
pub const ROB_SPEECH: &str = "Location confirmed... sending supplies";

/// The tutorials, each shown once per profile. Order of `tutorialsDone`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tutorial {
    Shop,
    Catalog,
    BonusShop,
    Story,
    Classic,
    Sleigh,
    Boost,
    StoryReminder,
}

pub const TUTORIAL_COUNT: usize = 8;

impl Tutorial {
    pub const ALL: [Tutorial; TUTORIAL_COUNT] = [
        Tutorial::Shop,
        Tutorial::Catalog,
        Tutorial::BonusShop,
        Tutorial::Story,
        Tutorial::Classic,
        Tutorial::Sleigh,
        Tutorial::Boost,
        Tutorial::StoryReminder,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The screens of text. A click or key turns the page; the game stands still meanwhile.
    pub fn pages(self) -> &'static [&'static str] {
        match self {
            Tutorial::Shop => &[
                "Welcome to the shop! This is where you turn your cash into better flights.",
                "On the left are your upgrades. Move over the ramp length, ramp height or fuel bar and click the level you want. You only pay for that level.",
                "Below them is your equipment. Click a box to open its catalog.",
                "On the right are your challenges, medals, the Bonus Shop and your save files. When you're done, hit Ready!",
            ],
            Tutorial::Catalog => &[
                "This is the catalog. Every card is something you can strap to a penguin.",
                "The two bars on a card compare it with the best one money can buy.",
                "Click a card to buy it. You put it on right away.",
                "Anything you own stays yours. Click it again whenever you want to switch back.",
                "Turn the pages at the corners, and close the catalog when you're done.",
            ],
            Tutorial::BonusShop => &[
                "This is the Bonus Shop. Cash is worthless here, you pay with Bonus Points.",
                "You earn Bonus Points with medals, by finishing the game and by playing Arcade Mode.",
                "Whatever you buy here works in every game you play from now on.",
            ],
            Tutorial::Story => &[
                "Time to fly! Well, time for the dummy to fly. Let's not hurry anything.",
                "Turn left and right to tilt in the air. Nose down to go faster, nose up to climb.",
                "Between you and freedom stand five obstacles. Crash into them as hard as you can.",
                "They stay damaged from one day to the next, so every hit counts.",
                "The last one is The Wall. Bring it down and you win. Good luck!",
            ],
            Tutorial::Classic => &[
                "This is Classic Mode. No walls, no payloads, just you and the sky.",
                "Turn left and right to tilt in the air. Nose down to go faster, nose up to climb.",
                "Every flight earns cash for distance, altitude, duration and speed.",
                "Fly 6000 feet in a single flight to win!",
            ],
            Tutorial::Sleigh => &[
                "You have an active sleigh! It can throw you off the ramp, but only if you tell it when.",
                "Watch the marker as you slide and press a key when it reaches the end of the ramp. The closer, the better.",
            ],
            Tutorial::Boost => &[
                "You have a boost! Use the boost key in the air to push yourself wherever you are pointing.",
                "The gauge shows your fuel. Some boosts burn while you hold the key, others fire once or four times.",
            ],
            Tutorial::StoryReminder => &[
                "Ten days, and not a scratch on anything out there. You know you're supposed to break those, right?",
                "Crash into the obstacles to destroy them. Or don't. Maybe there's something waiting for a peaceful penguin...",
            ],
        }
    }
}

/// Comments at the end of a game, best first. New texts.
pub(super) static STORY_COMMENTS: [&str; 8] = [
    "Is that even possible? The Wall never saw you coming.",
    "Incredible! Icebergs will tell stories about you to scare their children.",
    "Excellent flying! That wall didn't stand a chance.",
    "Great job! Revenge is a dish best served cold.",
    "Well done! A few bruises, but look at the other guy.",
    "Not bad! The Wall was starting to feel safe.",
    "You took your time, but down it went.",
    "Slow and steady melts the iceberg. Try to be faster than global warming next time!",
];
pub(super) static CLASSIC_COMMENTS: [&str; 8] = [
    "Are you sure you're a penguin?",
    "Incredible! Eagles are taking notes.",
    "Excellent flying! The pigeon next door is speechless.",
    "Great job! Who said penguins can't fly?",
    "Well done! That's a long way for a flightless bird.",
    "Not bad! You got there, and you even landed. Sort of.",
    "You took your time, but the sky doesn't run away.",
    "Walking would have been faster, but where's the fun in that?",
];

/// Quotes on the day note. The first one is new, the others are from
/// `Library/!Stage/stage_day_quote.as`.
pub(super) fn day_quote(variant: usize, day: i32) -> String {
    let before = day - 1;
    match variant {
        0 => format!("Day {day}. Just like day {before}, only this time it will work!"),
        1 => format!(
            "I have not failed {before} times, I just found {day} ways NOT to kill an iceberg!"
        ),
        _ => format!(
            "A journey of a thousand miles begins with a single step... and {day} crashes..."
        ),
    }
}
