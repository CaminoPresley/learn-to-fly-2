//! One day: the input for the flight, the checks while flying, and what happens afterwards.

use super::bonus::BonusItem;
use super::challenges::CHALLENGES;
use super::equipment::{BOOSTS, BRICK, GLIDERS, PAYLOADS, SLEIGHS, Upgrade};
use super::game::{Game, Refusal, Screen};
use super::medals::{MEDALS, MedalRule, PLANET_CRUSHER, event};
use super::results::{ChallengeReward, Results, ResultsPage, finite};
use super::sane;
use super::save::{AUTO_SAVE_SLOT, RunId};
use super::story::{Cutscene, Ending as GameEnding};
use crate::flight::config::{BonusLevels, FlightConfig, GameMode, ObstacleState, RampConfig};
use crate::flight::{Cutscene as FlightCutscene, Ending, Event, FlightResult, FlightStats};

/// `secretRatioRise` and `secretRatioRob64` (L12)
const SECRET_ODDS: f64 = 0.005;

/// State of the current flight.
#[derive(Clone, Debug, Default)]
pub(super) struct Today {
    /// Challenges completed today, in order.
    pub challenges: Vec<ChallengeReward>,
    /// Left the ramp. Nothing is checked before that (L4773).
    airborne: bool,
    /// Stuck in an obstacle or the planet: only medals are checked any more (L6735).
    stuck: bool,
    /// Counters already added to the totals.
    sea_bounces: u32,
    destroyed: [bool; 5],
    /// The figures of the tick before.
    before: FlightStats,
    /// The flight's figures, kept while the Pacifist movie plays.
    stats: FlightStats,
}

impl Game {
    /// The input of the next flight, for the equipment and progress as they are now.
    pub fn flight_config(&self) -> FlightConfig {
        let run = &self.run;
        let profile = &self.profile;
        let level = |item| u32::from(profile.bonus_level(item));
        // Until a secret was seen once, its odds grow with the days played (L2414-L2430).
        let odds = |medal: usize, per_day: f64| {
            if profile.medals[medal] {
                SECRET_ODDS
            } else {
                SECRET_ODDS * (f64::from(profile.stats.days) * per_day).min(50.0)
            }
        };
        FlightConfig {
            mode: run.mode,
            control: profile.options.control,
            transitions: profile.options.transitions,
            day: run.day,
            sleigh: SLEIGHS[run.sleigh.equipped()].stats,
            glider: GLIDERS[run.glider.equipped()].stats,
            boost: BOOSTS[run.boost.equipped()].stats,
            payload: PAYLOADS[run.payload.equipped()].stats,
            ramp: RampConfig {
                length_level: u32::from(run.ramp_length),
                length: Upgrade::RampLength.value(run.ramp_length),
                height_level: u32::from(run.ramp_height),
                height: Upgrade::RampHeight.value(run.ramp_height),
                jump_angle: f64::from(profile.ramp_angle.degrees()),
                lip_frame: profile.ramp_angle.lip_frame(),
            },
            fuel: Upgrade::Fuel.value(run.fuel),
            bonus: BonusLevels {
                air_resistance: level(BonusItem::PhoenixFeather),
                boost_power: level(BonusItem::BoostBooster),
                obstacle_health: level(BonusItem::GlobalWarming),
                red_zone: level(BonusItem::AirGlide),
                gravity: level(BonusItem::GravityReducer),
                fuel: level(BonusItem::FuelTank),
                hud: level(BonusItem::HudInfo),
            },
            obstacles: std::array::from_fn(|i| ObstacleState {
                health_left: run.obstacle_health[i],
                destroyed_before: run.obstacles_destroyed[i] > 0,
            }),
            story_completed: run.id == RunId::Completed,
            mode_goal_reached: run.goal_reached,
            pacifist_medal: profile.medals[event::ICBP],
            planet_crusher_medal: profile.medals[PLANET_CRUSHER],
            secret_rise_odds: odds(event::RISE, 0.5),
            secret_rob_odds: odds(event::ROB, 0.7),
        }
    }

    /// Runs `verifyChallenge` and `verifyMedal` (L1455, L1764). Call it after every tick with
    /// [`Flight::stats`](crate::flight::Flight::stats) and that tick's
    /// [`Flight::events`](crate::flight::Flight::events).
    pub fn observe_flight(&mut self, stats: &FlightStats, events: &[Event]) {
        if self.screen() != Screen::Flight {
            return;
        }
        // What `verifyChallenge` gets to see when it runs.
        let mut checked = *stats;
        let mut killed_by_hit = false;
        let mut crushed = false;
        for event in events {
            match event {
                Event::Takeoff { .. } => self.today.airborne = true,
                // The end of the day adds one, so the streak restarts at 0.
                Event::ObstacleHit { obstacle, .. } => {
                    self.run.pacifist_days = -1;
                    self.today.stuck |= stats.destroyed.get(*obstacle) == Some(&false);
                }
                Event::ObstacleDestroyed { by_explosion, .. } => killed_by_hit = !by_explosion,
                Event::PlanetCrusher => {
                    crushed = true;
                    if killed_by_hit {
                        // The planet broke inside the collision (L6655), before `runStatsReturn`
                        // had its turn, and there is no later check.
                        checked = FlightStats {
                            altitude: self.today.before.altitude,
                            distance: self.today.before.distance,
                            speed: self.today.before.speed,
                            duration: self.today.before.duration,
                            ..*stats
                        };
                    }
                }
                Event::SecretRise => self.award_medal(event::RISE),
                Event::SecretRob => self.award_medal(event::ROB),
                Event::PlanetCrusherMedal => self.award_medal(PLANET_CRUSHER),
                _ => {}
            }
        }

        let totals = &mut self.profile.stats;
        let bounces = stats.sea_bounces.saturating_sub(self.today.sea_bounces);
        totals.sea_bounces = totals.sea_bounces.saturating_add(bounces);
        self.today.sea_bounces = stats.sea_bounces;
        totals.best_crash = totals.best_crash.max(sane(stats.best_crash));

        let mut destroyed_any = false;
        for obstacle in 0..5 {
            if stats.destroyed[obstacle] && !self.today.destroyed[obstacle] {
                self.today.destroyed[obstacle] = true;
                destroyed_any = true;
                self.on_destroyed(obstacle);
            }
        }

        // Destroying something runs both checks at once, even if the player got stuck by it.
        if destroyed_any || (self.today.airborne && !self.today.stuck) {
            self.check_challenges(&checked);
        }
        // The medal that breaks the planet is checked after the challenges (L4773).
        self.today.stuck |= crushed;
        self.today.before = *stats;
        if destroyed_any || self.today.airborne {
            self.check_flight_medals(stats);
        }
    }

    fn on_destroyed(&mut self, obstacle: usize) {
        if self.run.glider.equipped() == BRICK {
            self.award_medal(event::BRICK_REVENGE);
        }
        for count in [
            &mut self.run.obstacles_destroyed[obstacle],
            &mut self.profile.stats.obstacles_destroyed,
        ] {
            *count = count.saturating_add(1);
        }
        // The kill itself comes first in the list, then the combo and the rest.
        self.complete_challenge(20 + obstacle);
    }

    fn check_challenges(&mut self, now: &FlightStats) {
        let mode = self.run.mode;
        for challenge in &CHALLENGES {
            if challenge.available_in(mode) && challenge.is_met(now) {
                self.complete_challenge(challenge.index);
            }
        }
    }

    /// Planet Crusher is missing here: the flight plays its cutscene first and then sends
    /// [`Event::PlanetCrusherMedal`].
    fn check_flight_medals(&mut self, now: &FlightStats) {
        for medal in &MEDALS {
            let stats = &self.profile.stats;
            let value = match medal.rule {
                MedalRule::Altitude => now.altitude,
                MedalRule::Speed => now.speed,
                MedalRule::SeaBounces => f64::from(stats.sea_bounces),
                MedalRule::Combo => f64::from(now.destroyed_count),
                MedalRule::ObstaclesTotal => f64::from(stats.obstacles_destroyed),
                MedalRule::EachObstacle => f64::from(
                    self.run
                        .obstacles_destroyed
                        .iter()
                        .copied()
                        .min()
                        .unwrap_or(0),
                ),
                // Not `crash_strength`, which the flight clears when the planet breaks.
                MedalRule::Crash if medal.index != PLANET_CRUSHER => now.best_crash,
                _ => continue,
            };
            if value >= medal.goal {
                self.award_medal(medal.index);
            }
        }
    }

    /// Ends the day. Goes on to the results, or to a cutscene when a goal was reached.
    ///
    /// The two outros interrupt the flight: that day never counts, so its cash is not paid and the
    /// day number stays.
    pub fn finish_flight(&mut self, result: &FlightResult) -> Result<(), Refusal> {
        self.expect(Screen::Flight)?;
        self.today.stats = result.stats;
        if result.touched_obstacle {
            self.run.pacifist_days = -1;
        }
        if self.run.mode == GameMode::Story {
            self.run.obstacle_health = result.obstacle_health.map(sane);
        }
        self.run.goal_reached = result.mode_goal_reached;
        match result.ending {
            Ending::Results => self.show_results(),
            Ending::Cutscene(FlightCutscene::StoryOutro) => self.play(Cutscene::StoryOutro),
            Ending::Cutscene(FlightCutscene::ClassicOutro) => self.play(Cutscene::ClassicOutro),
            Ending::Cutscene(FlightCutscene::Pacifist) => self.play(Cutscene::Pacifist),
        }
        if self.has_unclaimed_win() {
            self.request_save();
        }
        Ok(())
    }

    /// The "result" frame (L293-L331) and the figures.
    pub(super) fn show_results(&mut self) {
        let flown = finite(self.today.stats);
        let stats = &mut self.profile.stats;
        if flown.distance >= 0.0 {
            stats.distance += flown.distance;
        } else {
            stats.reverse -= flown.distance;
        }
        stats.duration += flown.duration;
        stats.dive -= flown.max_depth;
        stats.best_altitude = stats.best_altitude.max(flown.max_altitude);
        stats.best_speed = stats.best_speed.max(flown.max_speed);
        stats.days = stats.days.saturating_add(1);

        let run = &mut self.run;
        let flown_day = run.day;
        if run.mode != GameMode::Arcade {
            run.day += 1;
            run.pacifist_days = if run.mode == GameMode::Story {
                run.pacifist_days + 1
            } else {
                0
            };
            stats.best_pacifist_days = stats.best_pacifist_days.max(run.pacifist_days);
        }

        let results = Results::new(
            &self.run,
            &self.profile,
            &self.today.stats,
            self.today.challenges.clone(),
            flown_day,
        );
        if let (GameMode::Arcade, Some(budget)) = (self.run.mode, self.run.budget) {
            let best = &mut self.profile.stats.arcade_scores[budget.index()];
            *best = (*best).max(results.total);
        }
        self.results = Some(results);
        self.goto(Screen::Results);
    }

    /// The click that leaves the current page of the results.
    ///
    /// Leaving the figures pays the cash; the save happens on the way to the shop, before the shop
    /// hands out its medals.
    pub fn next_results_page(&mut self) -> Result<(), Refusal> {
        self.expect(Screen::Results)?;
        let results = self.results.as_mut().ok_or(Refusal::WrongScreen)?;
        let arcade = results.mode == GameMode::Arcade;
        if results.page == ResultsPage::Figures {
            self.run.records = results.new_records;
            if arcade {
                results.page = ResultsPage::BonusPoints;
                let points = results.bonus_points;
                self.add_points(points);
                return Ok(());
            }
            self.run.cash += results.total;
            if !results.challenges.is_empty() {
                results.page = ResultsPage::Challenges;
                return Ok(());
            }
        }
        if arcade {
            self.request_save();
        } else {
            self.write_slot(AUTO_SAVE_SLOT);
        }
        // Loadout and leftover cash stay, in Arcade too, until a new budget is picked.
        self.goto(self.home());
        Ok(())
    }

    /// The outro or the ending is on, and its reward is not paid yet.
    pub(super) fn has_unclaimed_win(&self) -> bool {
        let won = match self.screen() {
            Screen::Cutscene { scene, replay } => {
                !replay && matches!(scene, Cutscene::StoryOutro | Cutscene::ClassicOutro)
            }
            Screen::Ending => true,
            _ => false,
        };
        won && !self.ending.as_ref().is_some_and(|ending| ending.claimed)
    }

    /// Pays a won game at once, also when its ending was not shown yet.
    pub(super) fn win(&mut self) {
        if self.has_unclaimed_win() {
            if self.ending.is_none() {
                self.begin_ending();
            }
            self.claim_ending();
        }
    }

    /// The "endGame" frame (L416-L485).
    pub(super) fn begin_ending(&mut self) {
        let run = &self.run;
        let ending = GameEnding::new(
            run.mode,
            run.day,
            run.challenges_done(),
            !self.profile.modes_unlocked,
        );
        self.ending = Some(ending);
        self.award_medal(if self.run.mode == GameMode::Classic {
            event::CLASSIC
        } else {
            event::STORY
        });
    }

    /// Pays the Bonus Points, marks the game as completed in all files and unlocks the other modes.
    /// The original does it when the reward text appears; later calls do nothing.
    pub fn claim_ending(&mut self) {
        let Some(ending) = self.ending.as_mut().filter(|ending| !ending.claimed) else {
            return;
        };
        ending.claimed = true;
        let (mode, days, reward) = (ending.mode, ending.days, ending.total_reward());
        self.add_points(reward);
        self.profile.modes_unlocked = true;
        let stats = &mut self.profile.stats;
        let best = if mode == GameMode::Classic {
            &mut stats.best_classic_days
        } else {
            &mut stats.best_story_days
        };
        *best = Some(best.map_or(days, |best| best.min(days)));
        self.complete_and_save();
    }

    /// Back to the main menu. Pays the reward if that hasn't happened: the original forgot it when
    /// the player clicked too fast.
    pub fn finish_ending(&mut self) -> Result<(), Refusal> {
        self.expect(Screen::Ending)?;
        self.claim_ending();
        self.goto(Screen::MainMenu);
        Ok(())
    }
}
