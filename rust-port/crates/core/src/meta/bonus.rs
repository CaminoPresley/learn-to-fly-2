//! The Bonus Shop: permanent upgrades, music packs and the ramp-angle tool.
//!
//! Prices and rules from `scripts/Main timeline.as` L3751-L3990. The keeper's lines were drawn in
//! the shop; they are quoted from the Learn To Fly Wiki (the version without swearing that some
//! sites used), spelling included. New here are the four greetings, the lines for items that are
//! already owned, and the pack names.

use serde::{Deserialize, Serialize};

/// `bonusPointSpendingCap` (L9). Once this many points are spent, the levelled items, the Omega
/// Catalog and the HUD are blocked. The ramp tool, the VHS and music are not (L3840-L3880).
pub const SPENDING_CAP: i64 = 2500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BonusItem {
    Calendar,
    MoneyGuide,
    PhoenixFeather,
    BoostBooster,
    GlobalWarming,
    AirGlide,
    GravityReducer,
    FuelTank,
    RampAngle,
    OmegaCatalog,
    Vhs,
    HudInfo,
}

pub const BONUS_ITEM_COUNT: usize = 12;

impl BonusItem {
    /// Shop order, which is also the order of `bonusItemOwn`.
    pub const ALL: [BonusItem; BONUS_ITEM_COUNT] = [
        BonusItem::Calendar,
        BonusItem::MoneyGuide,
        BonusItem::PhoenixFeather,
        BonusItem::BoostBooster,
        BonusItem::GlobalWarming,
        BonusItem::AirGlide,
        BonusItem::GravityReducer,
        BonusItem::FuelTank,
        BonusItem::RampAngle,
        BonusItem::OmegaCatalog,
        BonusItem::Vhs,
        BonusItem::HudInfo,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            BonusItem::Calendar => "Misprinted calendar",
            BonusItem::MoneyGuide => "Money making guide",
            BonusItem::PhoenixFeather => "Phoenix feather",
            BonusItem::BoostBooster => "Boost Efficiency Booster",
            BonusItem::GlobalWarming => "Global warming upgrade",
            BonusItem::AirGlide => "\"Air Glide\"",
            BonusItem::GravityReducer => "Gravity reducer",
            BonusItem::FuelTank => "Bigger fuel tank",
            BonusItem::RampAngle => "Ramp angle adjustment tool",
            BonusItem::OmegaCatalog => "The Omega Catalog",
            BonusItem::Vhs => "VHS",
            BonusItem::HudInfo => "Extra HUD information",
        }
    }

    /// `bonusItemCost`: the price of each level.
    pub fn costs(self) -> &'static [i64] {
        match self {
            BonusItem::RampAngle => &[250],
            BonusItem::OmegaCatalog => &[1000],
            BonusItem::Vhs => &[50],
            BonusItem::HudInfo => &[100, 150, 250],
            _ => &[100, 250, 500],
        }
    }

    pub fn max_level(self) -> u8 {
        self.costs().len() as u8
    }

    /// Price of the next level when `owned` levels are bought, `None` when sold out.
    pub fn next_cost(self, owned: u8) -> Option<i64> {
        self.costs().get(usize::from(owned)).copied()
    }

    pub fn is_capped(self) -> bool {
        !matches!(self, BonusItem::RampAngle | BonusItem::Vhs)
    }

    /// The keeper's pitch for the next level, or his line once there is nothing left to sell.
    pub fn pitch(self, owned: u8) -> &'static str {
        let lines: &[&str] = match self {
            BonusItem::Calendar => &[
                "Would you like to have more days in a month? This calendar starts on day zero! Now, you'll complete everything one day quicker! ...in theory anyway.",
                "Forget about that misprinted calendar you got there, I got this little beauty here, starts at -1 ! Just imagine how much you'll do with 2 extra days!",
                "Alright, my rarest item, super misprinted calendar starts at -2 ! Nobody will buy this junk, so I'll make you a deal. Come on, that's 3 days that don't even count! (In your head, at least!)",
            ],
            BonusItem::MoneyGuide => &[
                "Nobody gets rich by earning their money. The real way to make the big bucks is knowing how to make more from what you got. 5% more cash on every run, what do you say?",
                "You look like you're ready for \"volume 2. Making money out of the extra money you already make with the first book\". 10% more, everytime... think about it!",
                "Best of the bunch, \"Volume 3 : Making 15% more money from your flight attempts\". Why am I selling this instead of using it myself you say? You talk too much kid... You want the book or what?",
            ],
            BonusItem::PhoenixFeather => &[
                "Genuine Phoenix feather. This will reduce the speed loss when flying by 10%! Whoops... I'll just remove this made in china sticker... doesn't belong to this item, obviously!",
                "That feather you got there just comes from around the butt of a phoenix. Take this one, its from its wings I think. I give you a discount, you get rid of the phoenix butt stink, and you reduce drag by 20%, how's that!",
                "This item is on fire dude! If that's not enough to convince you into buying it at any cost, I don't know what will! Oh, you'll also get 30% less speed loss from air friction.",
            ],
            BonusItem::BoostBooster => &[
                "Boost Efficiency Booster, it's like a turbo, but it works on engines, rockets, thrusters, heck it'll work on air balloons! 5% increase in power, and you can't beat the price!",
                "5% is good and all... but real manly penguins won't settle for just that. 10% is what you'll get from this baby. More power means better results, better money, and definitely gets the women's attention... trust me.",
                "It's a nice booster you got there, but you know what's better than a sweet turbo? 2 sweet turbos! Hey, it's okay if you're not enough of a penguin to handle 15% more power! I'll just sell it to a better customer, that's all...",
            ],
            BonusItem::GlobalWarming => &[
                "So I heard you're on a quest for revenge against icebergs? Make you a deal, you give me those bonus points and I'll buy a Hummer, let it run on idle all day long. That'll make these icebergs 15% weaker if I'm correct...",
                "Global warming takes money and gas, you know? Listen, for some more points, I'm getting a second car and making sure it has leaking gaskets, burning some oil and all that... 30% weaker icebergs I'd say...",
                "Final offer, I start a \"Kill the planet\" ad campaign, everyone contributes and the ice fellows are sure to melt, that'll make them 45% weaker for sure.",
            ],
            BonusItem::AirGlide => &[
                "Flying in the redzone can really reduce your flying speed, that's why the fellows at SuperSprays developed the \"Air Glide I\", they claim a 10% reduction of the drag effect associated with redzones.",
                "SuperSprays just came up with a better product for dealing with redzones. \"Air Glide II\" is the name! You should feel 20% less drag when going so fast.",
                "I might've sorta lied to you... There's this stuff, \"Air Glide III\" already on the market, 30% redzone drag reduction. Forget about the stuff I sold you earlier, this is the real deal.",
            ],
            BonusItem::GravityReducer => &[
                "\"Obey gravity, it's the law\" Forget about that! With this item, you won't feel gravity anymore! Well... you won't feel 3.3% of gravity actually, but hey, it's still worth it!",
                "You see these two blues orbs next to the big one? Well I don't know what they do, but they sure make this item look better than the one you bought! Says here you'll get 6.6% gravity reduction, so it really is better than yours!",
                "Silver and blue is good, but black and green, now we're talking gravity thing! And look at the price, un-believable! Feel 10% less gravity! I can't believe I'm selling such a good looking item, but you're a good customer...",
            ],
            BonusItem::FuelTank => &[
                "Rockets, propellers, boosters... Ever felt like having a little extra fuel with those? 5% increase in fuel capacity for boost units and 10% for propelled gliders.",
                "What, still want more fuel? Here, I kind of \"borrowed\" this one from a friend's car just now. Hold 10% more fuel than stock rocket tank, 20% more than stock propelled gliders.",
                "Still want more!?! Ever heard of fuel efficient driving? Anyway, got this really big gas tank right here, don't ask how I got it... 15% more boosts fuel and 30% more propelled glider fuel, that's the most you'll get.",
            ],
            BonusItem::RampAngle => &[
                "If for some reason you feel like the developer did a bad job at setting the angle of the ramp, here's your chance to adjust it to suit your needs.",
                "Changed your mind about the angle already? Go ahead, bend it again. No extra charge.",
            ],
            BonusItem::OmegaCatalog => &[
                "The omega catalog... they say It was written by the aztecs, it was found next to a printing press not far from here. One extra upgrade in every possible aspect will be available in the shop once you buy this thing!",
                "You already have the only copy. Go look in your shop, the good stuff is on the last pages.",
            ],
            BonusItem::Vhs => &[
                "Behold. The VHS! Generations witnessed its incredible power (until those freaking DVDs and blu-thing came out), and now, you too can watch all those cutscenes again if you want!",
                "Back for a rerun? Be kind, rewind.",
            ],
            BonusItem::HudInfo => &[
                "Information can be extremely valuable. With this thing here, you'll be able to see how far you've traveled! Information has a price, though...",
                "Sure, you can use your eyes as you only flight instrument, but knowing how much resistance you get can prove very useful.",
                "Redzone... losing speed because you're going too fast can be a problem, so knowing exatcly when to stop accelerating will help!",
            ],
        };
        lines.get(usize::from(owned)).copied().unwrap_or(
            "Sold out! You cleaned me out of those, kid. Go spend some points on something else.",
        )
    }
}

/// `bonusShopBlocked` at the spending cap. New text.
pub const CAP_MESSAGE: &str = "Whoa, slow down, big spender! You've used up all the points I can take for upgrades. The ramp tool, the VHS and the music are still for sale.";

/// What the keeper says before the first item is hovered; one of four at random. New texts.
pub const GREETINGS: [&str; 4] = [
    "Welcome, welcome! Everything you see fell off a truck. I mean, off a very reputable truck.",
    "No cash in here, kid. Bonus Points only. Earn some medals, then we'll talk.",
    "Take your time, look around. Just don't touch the green one, it leaks.",
    "All sales are final, and whatever you buy stays yours, even in your next game. How's that for service?",
];

/// The heading and text for the music packs.
pub const MUSIC_TITLE: &str = "Music packs";
pub const MUSIC_PITCH: &str = "Bored with the backround music? Try something new!";

/// The eight music packs, 150 points each (L3775-L3777).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MusicPack {
    #[default]
    Basic,
    Rock,
    Surf,
    Funk,
    Techno,
    HipHop,
    Smooth,
    Old,
}

pub const MUSIC_COST: i64 = 150;

impl MusicPack {
    pub const ALL: [MusicPack; 8] = [
        MusicPack::Basic,
        MusicPack::Rock,
        MusicPack::Surf,
        MusicPack::Funk,
        MusicPack::Techno,
        MusicPack::HipHop,
        MusicPack::Smooth,
        MusicPack::Old,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        [
            "Basic", "Rock", "Surf", "Funk", "Techno", "Hip Hop", "Smooth", "Old",
        ][self.index()]
    }

    /// The three layers of the flight music, slow to fast. The first one is also the preview.
    pub fn flight_tracks(self) -> [&'static str; 3] {
        [
            ["basic1", "basic2", "basic3"],
            ["rock1", "rock2", "rock3"],
            ["surf1", "surf2", "surf3"],
            ["funk1", "funk2", "funk3"],
            ["techno1", "techno2", "techno3"],
            ["hiphop1", "hiphop2", "hiphop3"],
            ["smooth1", "smooth2", "smooth3"],
            ["old1", "old2", "old3"],
        ][self.index()]
    }
}

/// The setting of the ramp-angle tool (`Library/!Bonus Shop/!Ramp Angle/bonusShop_rampAngle.as`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RampAngle {
    /// `RAMP_ANGLE_SLIDER_Y`; `None` until the slider is touched.
    slider: Option<i32>,
    /// `RAMP_JUMP_ANGLE` in degrees; negative is up.
    degrees: i32,
    /// `RAMP_JUMP_ANGLE_OVER`: which drawing of the ramp's lip to use, 1 being the stock one.
    lip_frame: u32,
}

impl Default for RampAngle {
    fn default() -> Self {
        Self {
            slider: None,
            degrees: -40,
            lip_frame: 1,
        }
    }
}

impl RampAngle {
    /// Range of the slider handle, in pixels.
    pub const SLIDER_TOP: f64 = 2.0;
    pub const SLIDER_BOTTOM: f64 = 114.0;
    const SLIDER_STOCK: i32 = 40;

    /// The setting for a handle dragged to `y`.
    pub fn from_slider(y: f64) -> Self {
        let y = if y.is_finite() {
            y.clamp(Self::SLIDER_TOP, Self::SLIDER_BOTTOM)
        } else {
            f64::from(Self::SLIDER_STOCK)
        };
        let rounded = (y + 0.5).floor();
        Self {
            slider: Some(rounded as i32),
            degrees: (-156.0 * (-0.00415 * rounded + 1.0).ln() - 60.0).ceil() as i32,
            lip_frame: Self::frame_at(y),
        }
    }

    /// The "reset" button.
    pub fn reset() -> Self {
        Self {
            slider: Some(Self::SLIDER_STOCK),
            ..Self::default()
        }
    }

    pub fn degrees(self) -> i32 {
        self.degrees
    }

    pub fn lip_frame(self) -> u32 {
        self.lip_frame
    }

    /// Where to draw the handle.
    pub fn slider(self) -> f64 {
        f64::from(self.slider.unwrap_or(Self::SLIDER_STOCK))
    }

    /// Which drawing of the lip the tool itself shows; never the stock one.
    pub fn preview_frame(self) -> u32 {
        Self::frame_at(self.slider())
    }

    /// Recomputes the setting from the slider, so that an edited save can't hold another angle.
    pub(super) fn validated(self) -> Self {
        match self.slider {
            None => Self::default(),
            Some(_) if self.lip_frame == 1 => Self::reset(),
            Some(y) => Self {
                lip_frame: self.lip_frame.clamp(2, 102),
                ..Self::from_slider(f64::from(y))
            },
        }
    }

    fn frame_at(y: f64) -> u32 {
        // The original divides by the bottom position, not by the length of the track.
        let frame = 101.0 * ((y - Self::SLIDER_TOP) / Self::SLIDER_BOTTOM) + 1.0;
        (frame + 0.5).floor().clamp(2.0, 102.0) as u32
    }
}
