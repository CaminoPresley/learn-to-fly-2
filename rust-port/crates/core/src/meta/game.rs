//! The root state: which screen is open, how to get to the others, and saving.
//! Navigation follows the frame scripts in `scripts/Main timeline.as` L289-L646.

use std::fmt;

use super::bonus::GREETINGS;
use super::cash::Budget;
use super::day::Today;
use super::equipment::{BOOSTS, NUCLEAR_WARHEAD, SLEIGHS};
use super::medals::{self, MEDALS, MedalRule, MedalView};
use super::options::Options;
use super::pick;
use super::results::{ChallengeReward, Results};
use super::save::{
    AUTO_SAVE_SLOT, Profile, Run, RunId, SAVE_SLOTS, SAVE_VERSION, SaveFile, SavedGame, SlotList,
    SlotView, Timestamp,
};
use super::story::{Cutscene, Ending, OBSTACLES, ObstacleInfo, PACIFIST_MEDAL, pacifist_frame};
use super::text::{MAP_HINTS, SHOP_NOTES, Tutorial, day_quote};
use crate::flight::config::GameMode;
use crate::flight::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The preloader with its two start buttons.
    Loading,
    /// Includes the "new game" and "load game" menus.
    MainMenu,
    /// Choice of the arcade budget.
    ArcadeBudget,
    /// The shop of Story and Classic, with catalogs, challenge board and save window.
    Shop,
    /// The shop of Arcade: no challenges or saving, but a "new budget" button.
    ArcadeShop,
    /// The map between shop and flight, in Story and Classic.
    Map,
    Flight,
    Results,
    Ending,
    BonusShop,
    Vhs,
    Medals,
    Cutscene {
        scene: Cutscene,
        /// Started from the VHS screen, and returning there.
        replay: bool,
    },
}

/// Why an action was not possible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The action belongs to another screen.
    WrongScreen,
    NotEnoughCash,
    NotEnoughPoints,
    /// The spending cap of the Bonus Shop, see [`SPENDING_CAP`](super::bonus::SPENDING_CAP).
    SpendingCap,
    SoldOut,
    /// Not available in this mode or without the Omega Catalog, or a level already owned.
    NotForSale,
    /// Classic, Arcade or a cutscene that isn't unlocked yet.
    Locked,
    EmptySlot,
    /// File 0 can't be written by hand.
    ReservedSlot,
    /// The file holds another unfinished game: ask, then save again with `overwrite`.
    NeedsConfirmation,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::WrongScreen => "not possible on this screen",
            Refusal::NotEnoughCash => "not enough cash",
            Refusal::NotEnoughPoints => "not enough Bonus Points",
            Refusal::SpendingCap => "the Bonus Shop's spending cap is reached",
            Refusal::SoldOut => "sold out",
            Refusal::NotForSale => "not for sale",
            Refusal::Locked => "still locked",
            Refusal::EmptySlot => "this file is empty",
            Refusal::ReservedSlot => "this file is reserved for auto-save",
            Refusal::NeedsConfirmation => "this file holds another game",
        })
    }
}

impl std::error::Error for Refusal {}

/// Something to slide in over the current screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Popup {
    Challenge {
        index: usize,
        name: &'static str,
        description: &'static str,
        /// Dollars, already paid.
        reward: i64,
    },
    Medal {
        index: usize,
        name: &'static str,
        description: &'static str,
        /// Bonus Points, already paid; a [`Popup::BonusPoints`] follows.
        reward: i64,
    },
    BonusPoints {
        before: i64,
        gained: i64,
    },
}

/// What should be heard. Tracks are named as in the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Music {
    /// Also for cutscenes, which bring their own sound.
    Silence,
    Track {
        name: &'static str,
        looped: bool,
    },
    /// Three tracks at once, mixed by the flight and scaled by [`Options::flight_music_gain`].
    Flight([&'static str; 3]),
}

/// The note with the day on the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DayNote {
    Plain(i32),
    /// Today, and the three days before it crossed out.
    Crossed([i32; 4]),
    Quote(String),
}

/// What is pinned to the map (`scripts/Library/!Stage/stage.as`).
#[derive(Clone, Debug, PartialEq)]
pub struct MapBoard {
    /// Story only: the next obstacle that was never destroyed. Back to the first one when all
    /// were.
    pub target: Option<&'static ObstacleInfo>,
    /// Story only: which obstacles are crossed out.
    pub destroyed: [bool; 5],
    pub hint: &'static str,
    /// Tilt of the hint, -10 to 10 degrees.
    pub hint_rotation: f64,
    pub day: DayNote,
}

/// The whole game outside the flight.
#[derive(Clone, Debug)]
pub struct Game {
    pub(super) profile: Profile,
    pub(super) games: [Option<SavedGame>; SAVE_SLOTS],
    pub(super) run: Run,
    screen: Screen,
    clock: Timestamp,
    rng: Rng,
    popups: Vec<Popup>,
    tutorial: Option<Tutorial>,
    save_requested: bool,
    shop_notes: [usize; 2],
    greeting: usize,
    map: Option<MapBoard>,
    pub(super) today: Today,
    /// `playerPayload`: what the last flight of this session carried (L4509).
    flown_payload: usize,
    pub(super) results: Option<Results>,
    pub(super) ending: Option<Ending>,
}

impl Game {
    /// Starts at the loading screen. `save` is what [`Self::save_file`] returned last time, or the
    /// default for a new player; it is checked and repaired here. If reading it failed, tell the
    /// player why and leave the file alone; it may come from a newer version ([`SaveFile`]).
    pub fn new(save: SaveFile, seed: u64) -> Self {
        let save = save.validated();
        Self {
            profile: save.profile,
            games: save.games,
            // Replaced before any screen shows it. No real game has the number 0.
            run: Run::new(RunId::Active(0), GameMode::Story, 1),
            screen: Screen::Loading,
            clock: Timestamp::default(),
            rng: Rng::new(seed),
            popups: Vec::new(),
            tutorial: None,
            save_requested: false,
            shop_notes: [0, 1],
            greeting: 0,
            map: None,
            today: Today::default(),
            flown_payload: 0,
            results: None,
            ending: None,
        }
    }

    // ----- State -----

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// The current game. Only meaningful after the main menu.
    pub fn run(&self) -> &Run {
        &self.run
    }

    pub fn map(&self) -> Option<&MapBoard> {
        self.map.as_ref()
    }

    pub fn results(&self) -> Option<&Results> {
        self.results.as_ref()
    }

    pub fn ending(&self) -> Option<&Ending> {
        self.ending.as_ref()
    }

    /// The two sticky notes in the shop.
    pub fn shop_notes(&self) -> [&'static str; 2] {
        self.shop_notes.map(|note| SHOP_NOTES[note])
    }

    /// The line of the Bonus Shop's keeper before an item is hovered.
    pub fn bonus_greeting(&self) -> &'static str {
        GREETINGS[self.greeting]
    }

    pub fn medal_box(&self) -> Vec<MedalView> {
        medals::medal_box(&self.profile)
    }

    /// The tutorial to show. Everything else has to wait until [`Self::close_tutorial`].
    pub fn tutorial(&self) -> Option<Tutorial> {
        self.tutorial
    }

    pub fn close_tutorial(&mut self) {
        self.tutorial = None;
    }

    /// Returns what to announce, oldest first, and forgets it.
    pub fn take_popups(&mut self) -> Vec<Popup> {
        std::mem::take(&mut self.popups)
    }

    /// The music for the current screen. The Bonus Shop's previews are up to the UI.
    pub fn music(&self) -> Music {
        let looped = |name| Music::Track { name, looped: true };
        match self.screen {
            Screen::MainMenu => looped("basic_theme1"),
            // `musicShop` holds the same name for every pack (L3777).
            Screen::Shop | Screen::ArcadeShop | Screen::Map => looped("basic_theme2"),
            Screen::BonusShop => looped("bonus_shop"),
            Screen::Flight => Music::Flight(self.profile.music.flight_tracks()),
            Screen::Results => {
                self.results
                    .as_ref()
                    .map_or(Music::Silence, |results| Music::Track {
                        name: results.jingle.track(),
                        looped: false,
                    })
            }
            Screen::Loading
            | Screen::ArcadeBudget
            | Screen::Ending
            | Screen::Vhs
            | Screen::Medals
            | Screen::Cutscene { .. } => Music::Silence,
        }
    }

    // ----- Options -----

    pub fn options(&self) -> &Options {
        &self.profile.options
    }

    /// Asks for a save, since options are usually opened to change something.
    pub fn options_mut(&mut self) -> &mut Options {
        self.save_requested = true;
        &mut self.profile.options
    }

    /// "Clear data": forgets everything and starts over at the loading screen. Whether the game may
    /// update itself is not the kind of data meant, so that stays.
    pub fn clear_data(&mut self) {
        let clock = self.clock;
        let rng = self.rng.clone();
        let auto_update = self.profile.options.auto_update;
        *self = Self::new(SaveFile::default(), 0);
        self.profile.options.auto_update = auto_update;
        self.clock = clock;
        self.rng = rng;
        self.save_requested = true;
    }

    /// "Quit" in the options. The current day is lost, as only leaving the results saves it.
    pub fn quit_to_menu(&mut self) -> Result<(), Refusal> {
        if matches!(self.screen, Screen::Loading | Screen::MainMenu) {
            return Err(Refusal::WrongScreen);
        }
        self.win();
        self.save_requested = true;
        self.goto(Screen::MainMenu);
        Ok(())
    }

    // ----- Saving -----

    /// Sets the time written into saves. The original kept the time at which it was started.
    pub fn set_clock(&mut self, now: Timestamp) {
        self.clock = now;
    }

    /// Everything to write to disk. The unsaved current day is not part of it, but a won game is,
    /// from the start of its outro: closing the window there must not lose the win.
    pub fn save_file(&self) -> SaveFile {
        if self.has_unclaimed_win() {
            let mut won = self.clone();
            won.win();
            return won.save_file();
        }
        SaveFile {
            version: SAVE_VERSION,
            profile: self.profile.clone(),
            games: self.games.clone(),
        }
    }

    /// True once after something worth keeping has changed.
    ///
    /// The original only wrote after a day, an ending or a manual save. This also asks after the
    /// Bonus Shop, medals and options, which used to be lost when quitting before the next day.
    pub fn take_save_request(&mut self) -> bool {
        std::mem::take(&mut self.save_requested)
    }

    pub(super) fn request_save(&mut self) {
        self.save_requested = true;
    }

    pub fn save_slots(&self, list: SlotList) -> [SlotView; SAVE_SLOTS] {
        std::array::from_fn(|slot| SlotView::new(slot, self.games[slot].as_ref(), list))
    }

    /// Saves to one of the files 1 to 3. Another unfinished game is only replaced with `overwrite`;
    /// a completed one is replaced without asking (L7888).
    pub fn save_game(&mut self, slot: usize, overwrite: bool) -> Result<(), Refusal> {
        self.expect(Screen::Shop)?;
        if slot == AUTO_SAVE_SLOT {
            return Err(Refusal::ReservedSlot);
        }
        let held = self.games.get(slot).ok_or(Refusal::EmptySlot)?;
        if let Some(saved) = held
            && saved.run.id != RunId::Completed
            && saved.run.id != self.run.id
            && !overwrite
        {
            return Err(Refusal::NeedsConfirmation);
        }
        self.write_slot(slot);
        Ok(())
    }

    /// Continues a saved game in the shop.
    pub fn load_game(&mut self, slot: usize) -> Result<(), Refusal> {
        self.expect(Screen::MainMenu)?;
        let saved = self
            .games
            .get(slot)
            .and_then(Option::as_ref)
            .ok_or(Refusal::EmptySlot)?;
        self.run = saved.run.clone();
        self.run.after_loading();
        self.goto(Screen::Shop);
        Ok(())
    }

    pub(super) fn write_slot(&mut self, slot: usize) {
        self.games[slot] = Some(SavedGame {
            saved_at: self.clock,
            run: self.run.clone(),
        });
        self.save_requested = true;
    }

    /// `completeAndSave` (L2382): marks this game as completed in every file. That doesn't stop a
    /// Classic game from being won again, see [`Run::goal_reached`].
    pub(super) fn complete_and_save(&mut self) {
        for saved in self.games.iter_mut().flatten() {
            if saved.run.id == self.run.id {
                saved.run.id = RunId::Completed;
            }
        }
        self.run.id = RunId::Completed;
        self.write_slot(AUTO_SAVE_SLOT);
    }

    // ----- Loading screen, main menu and cutscenes -----

    /// One of the two start buttons: with or without sound.
    pub fn start(&mut self, muted: bool) -> Result<(), Refusal> {
        self.expect(Screen::Loading)?;
        self.profile.options.muted = muted;
        self.play(Cutscene::Intro);
        Ok(())
    }

    /// Can this mode be chosen in the "new game" menu?
    pub fn is_mode_unlocked(&self, mode: GameMode) -> bool {
        mode == GameMode::Story || self.profile.modes_unlocked
    }

    /// Story starts with its cutscene, Classic flies right away: the first day has no shop.
    pub fn new_game(&mut self, mode: GameMode) -> Result<(), Refusal> {
        self.expect(Screen::MainMenu)?;
        if !self.is_mode_unlocked(mode) {
            return Err(Refusal::Locked);
        }
        self.start_run(mode);
        match mode {
            GameMode::Story => self.play(Cutscene::StoryIntro),
            GameMode::Classic => self.goto(Screen::Flight),
            GameMode::Arcade => self.goto(Screen::ArcadeBudget),
        }
        Ok(())
    }

    /// The secret button on the title screen: the penguin's beak.
    pub fn click_beak(&mut self) -> Result<(), Refusal> {
        self.expect(Screen::MainMenu)?;
        self.profile.modes_unlocked = true;
        self.award_medal(medals::event::EASY_WAY);
        self.save_requested = true;
        Ok(())
    }

    /// A click during a cutscene, `elapsed` ticks after its start: ticks, not frames, which differ
    /// for the Pacifist movie. False if it is too early.
    pub fn skip_cutscene(&mut self, elapsed: u32) -> bool {
        match self.screen {
            Screen::Cutscene { scene, .. } if elapsed > scene.skippable_after() => {
                let frame = pacifist_frame(elapsed, self.pacifist_has_nuke());
                self.leave_cutscene(frame >= PACIFIST_MEDAL).is_ok()
            }
            _ => false,
        }
    }

    /// The cutscene has played to its end.
    pub fn end_cutscene(&mut self) -> Result<(), Refusal> {
        self.leave_cutscene(true)
    }

    /// `medal_seen`: the Pacifist movie got as far as the frame that gives its medal. That works
    /// in a replay too; the first time, skipping gives the medal as well (L611).
    fn leave_cutscene(&mut self, medal_seen: bool) -> Result<(), Refusal> {
        let Screen::Cutscene { scene, replay } = self.screen else {
            return Err(Refusal::WrongScreen);
        };
        if replay {
            if scene == Cutscene::Pacifist && medal_seen {
                self.award_medal(medals::event::ICBP);
            }
            self.goto(Screen::Vhs);
            return Ok(());
        }
        match scene {
            Cutscene::Intro => self.goto(Screen::MainMenu),
            Cutscene::StoryIntro => self.goto(Screen::Flight),
            Cutscene::StoryOutro | Cutscene::ClassicOutro => self.goto(Screen::Ending),
            Cutscene::Pacifist => {
                self.award_medal(medals::event::ICBP);
                self.show_results();
            }
        }
        Ok(())
    }

    /// The Pacifist movie has a different second half with the Nuclear Warhead on board
    /// (`Library/!Cutscenes/!Pacifist.as`, frame 1106), and with it another length:
    /// [`Cutscene::ticks`].
    ///
    /// Asks for the last flight since the game was started, also in a replay. What is equipped now
    /// doesn't matter; without a flight so far there is no nuke.
    pub fn pacifist_has_nuke(&self) -> bool {
        self.flown_payload == NUCLEAR_WARHEAD
    }

    // ----- Moving between screens -----

    /// Starts an arcade game. Any budget, even the same one, gives an empty shop.
    pub fn pick_budget(&mut self, budget: Budget) -> Result<(), Refusal> {
        self.expect(Screen::ArcadeBudget)?;
        self.start_run(GameMode::Arcade);
        self.run.budget = Some(budget);
        self.run.cash = budget.cash();
        self.goto(Screen::ArcadeShop);
        Ok(())
    }

    /// "Pick new budget" in the arcade shop.
    pub fn change_budget(&mut self) -> Result<(), Refusal> {
        self.expect(Screen::ArcadeShop)?;
        self.goto(Screen::ArcadeBudget);
        Ok(())
    }

    /// The "Ready" button. Arcade has no map.
    pub fn ready(&mut self) -> Result<(), Refusal> {
        match self.screen {
            Screen::Shop => self.goto(Screen::Map),
            Screen::ArcadeShop => self.goto(Screen::Flight),
            _ => return Err(Refusal::WrongScreen),
        }
        Ok(())
    }

    /// Leaves the map for the flight.
    pub fn launch(&mut self) -> Result<(), Refusal> {
        self.expect(Screen::Map)?;
        self.goto(Screen::Flight);
        Ok(())
    }

    pub fn open_medals(&mut self) -> Result<(), Refusal> {
        self.expect_any_shop()?;
        self.goto(Screen::Medals);
        Ok(())
    }

    /// Clicking an icon in the medal box. One of them likes that (L97).
    pub fn click_medal(&mut self, index: usize) -> Result<(), Refusal> {
        self.expect(Screen::Medals)?;
        if index == medals::event::ACHIEVEMENT {
            self.award_medal(index);
        }
        Ok(())
    }

    pub fn open_bonus_shop(&mut self) -> Result<(), Refusal> {
        self.expect_any_shop()?;
        self.goto(Screen::BonusShop);
        Ok(())
    }

    /// Replays a cutscene from the VHS screen.
    pub fn replay(&mut self, scene: Cutscene) -> Result<(), Refusal> {
        self.expect(Screen::Vhs)?;
        if !self.profile.cutscenes_seen[scene.index()] {
            return Err(Refusal::Locked);
        }
        self.goto(Screen::Cutscene {
            scene,
            replay: true,
        });
        Ok(())
    }

    /// The back button of the map, the medal box, the Bonus Shop and the VHS screen.
    pub fn back(&mut self) -> Result<(), Refusal> {
        match self.screen {
            Screen::Map => self.goto(Screen::Shop),
            Screen::Medals | Screen::BonusShop => {
                self.save_requested = true;
                self.goto(self.home());
            }
            Screen::Vhs => self.goto(Screen::BonusShop),
            _ => return Err(Refusal::WrongScreen),
        }
        Ok(())
    }

    /// The shop of the current mode.
    pub(super) fn home(&self) -> Screen {
        if self.run.mode == GameMode::Arcade {
            Screen::ArcadeShop
        } else {
            Screen::Shop
        }
    }

    pub(super) fn expect(&self, screen: Screen) -> Result<(), Refusal> {
        if self.screen == screen {
            Ok(())
        } else {
            Err(Refusal::WrongScreen)
        }
    }

    pub(super) fn expect_any_shop(&self) -> Result<(), Refusal> {
        if matches!(self.screen, Screen::Shop | Screen::ArcadeShop) {
            Ok(())
        } else {
            Err(Refusal::WrongScreen)
        }
    }

    pub(super) fn play(&mut self, scene: Cutscene) {
        self.goto(Screen::Cutscene {
            scene,
            replay: false,
        });
    }

    /// Changes the screen and runs what the original does on that frame.
    pub(super) fn goto(&mut self, screen: Screen) {
        self.screen = screen;
        self.tutorial = None;
        if screen != Screen::Results {
            self.results = None;
        }
        if screen != Screen::Ending {
            self.ending = None;
        }
        if screen != Screen::Map {
            self.map = None;
        }
        match screen {
            Screen::Shop => {
                self.check_shop_medals();
                // After the medals, so "Rich Bird" shows this progress one visit late (L343).
                let best = &mut self.profile.stats.best_cash;
                *best = (*best).max(self.run.cash);
                self.pin_shop_notes();
                self.show_tutorial(Tutorial::Shop);
            }
            Screen::ArcadeShop => {
                self.check_shop_medals();
                self.pin_shop_notes();
            }
            Screen::Map => self.map = Some(self.pin_map()),
            Screen::Flight => {
                self.today = Today::default();
                self.flown_payload = self.run.payload.equipped();
                if let Some(tutorial) = self.flight_tutorial() {
                    self.show_tutorial(tutorial);
                }
            }
            Screen::BonusShop => {
                self.greeting = pick(&mut self.rng, GREETINGS.len());
                self.show_tutorial(Tutorial::BonusShop);
            }
            Screen::Cutscene { scene, .. } => self.profile.cutscenes_seen[scene.index()] = true,
            Screen::Ending => self.begin_ending(),
            // Asks for more than the shop, which wants 12500 (`shop_arcade_budget_note.as` L18).
            Screen::ArcadeBudget => {
                if self.profile.stats.arcade_total() >= 15_000 {
                    self.award_medal(medals::event::ARCADE);
                }
            }
            Screen::Loading | Screen::MainMenu | Screen::Results | Screen::Vhs | Screen::Medals => {
            }
        }
    }

    fn start_run(&mut self, mode: GameMode) {
        let id = loop {
            let id = (self.rng.random() * 99.9 + 0.01).ceil() as u8;
            let mut saved = self.games.iter().flatten();
            if saved.all(|game| game.run.id != RunId::Active(id)) {
                break id;
            }
        };
        let calendar = self.profile.bonus_level(super::bonus::BonusItem::Calendar);
        self.run = Run::new(RunId::Active(id), mode, 1 - i32::from(calendar));
    }

    fn pin_shop_notes(&mut self) {
        let left = pick(&mut self.rng, SHOP_NOTES.len());
        let mut right = left;
        while right == left {
            right = pick(&mut self.rng, SHOP_NOTES.len());
        }
        self.shop_notes = [left, right];
    }

    fn pin_map(&mut self) -> MapBoard {
        let day = self.run.day;
        let hint = MAP_HINTS[pick(&mut self.rng, MAP_HINTS.len())];
        let hint_rotation = -10.0 + self.rng.random() * 20.0;
        let seed = self.rng.random();
        let note = if day <= 3 || seed <= 0.6 {
            DayNote::Plain(day)
        } else if seed <= 0.8 {
            DayNote::Crossed([day, day - 1, day - 2, day - 3])
        } else {
            DayNote::Quote(day_quote(pick(&mut self.rng, 3), day))
        };
        let story = self.run.mode == GameMode::Story;
        let kills = self.run.obstacles_destroyed;
        let next = kills.iter().position(|&count| count == 0).unwrap_or(0);
        MapBoard {
            target: story.then(|| &OBSTACLES[next]),
            destroyed: kills.map(|count| story && count > 0),
            hint,
            hint_rotation,
            day: note,
        }
    }

    // ----- Tutorials -----

    pub(super) fn show_tutorial(&mut self, tutorial: Tutorial) {
        let done = &mut self.profile.tutorials_done[tutorial.index()];
        if !*done {
            *done = true;
            self.tutorial = Some(tutorial);
        }
    }

    /// At most one per flight, in this order (L895-L913).
    fn flight_tutorial(&self) -> Option<Tutorial> {
        let run = &self.run;
        [
            (Tutorial::Story, run.mode == GameMode::Story),
            (Tutorial::Classic, run.mode == GameMode::Classic),
            (
                Tutorial::Sleigh,
                SLEIGHS[run.sleigh.equipped()].stats.jump > 0.0,
            ),
            (
                Tutorial::Boost,
                BOOSTS[run.boost.equipped()].stats.thrust > 0.0,
            ),
            // Every day so far was a peaceful one.
            (
                Tutorial::StoryReminder,
                run.day >= 10 && run.pacifist_days + 1 == run.day,
            ),
        ]
        .into_iter()
        .find(|&(tutorial, applies)| applies && !self.profile.tutorials_done[tutorial.index()])
        .map(|(tutorial, _)| tutorial)
    }

    // ----- Rewards -----

    /// `setBP`
    pub(super) fn add_points(&mut self, gained: i64) {
        self.popups.push(Popup::BonusPoints {
            before: self.profile.points,
            gained,
        });
        self.profile.points += gained;
        self.profile.stats.bonus_points += gained;
        self.request_save();
    }

    /// `triggerMedal(index)`: does nothing if it is owned already.
    pub(super) fn award_medal(&mut self, index: usize) {
        if std::mem::replace(&mut self.profile.medals[index], true) {
            return;
        }
        let medal = &MEDALS[index];
        self.popups.push(Popup::Medal {
            index,
            name: medal.name,
            description: medal.description,
            reward: medal.reward,
        });
        self.add_points(medal.reward);
    }

    /// `getChallenge("challenge", index)`: pays at once and remembers it for the results.
    pub(super) fn complete_challenge(&mut self, index: usize) {
        if std::mem::replace(&mut self.run.challenges[index], true) {
            return;
        }
        let challenge = &super::challenges::CHALLENGES[index];
        let reward = challenge.reward(self.run.mode);
        self.run.cash += reward;
        self.popups.push(Popup::Challenge {
            index,
            name: challenge.name,
            description: challenge.description,
            reward,
        });
        self.today.challenges.push(ChallengeReward {
            index,
            name: challenge.name,
            reward,
        });
    }

    /// `triggerMedal()` without an index (L1877-L1996), on entering either shop. One pass in index
    /// order: the points of an earlier medal count for "Bounty Hunter", later ones only next time.
    fn check_shop_medals(&mut self) {
        if self.profile.medals[medals::event::STORY] {
            self.profile.modes_unlocked = true;
        }
        let done = self.run.challenges_done();
        for medal in &MEDALS {
            let stats = &mut self.profile.stats;
            let mode = self.run.mode;
            let value = match medal.rule {
                MedalRule::Days => f64::from(stats.days),
                MedalRule::DistanceTotal => stats.distance,
                MedalRule::DurationTotal => stats.duration,
                MedalRule::StoryChallenges if mode == GameMode::Story => {
                    stats.best_story_challenges = stats.best_story_challenges.max(done);
                    f64::from(done)
                }
                MedalRule::ClassicChallenges if mode == GameMode::Classic => {
                    stats.best_classic_challenges = stats.best_classic_challenges.max(done);
                    f64::from(done)
                }
                MedalRule::ArcadeScore => stats.arcade_total() as f64,
                MedalRule::BonusPoints => stats.bonus_points as f64,
                MedalRule::Cash if mode != GameMode::Arcade => self.run.cash as f64,
                MedalRule::PacifistDays => f64::from(self.run.pacifist_days),
                MedalRule::ReverseTotal => stats.reverse,
                MedalRule::DiveTotal => stats.dive,
                _ => continue,
            };
            if value >= medal.goal {
                self.award_medal(medal.index);
            }
        }
    }
}
