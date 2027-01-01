//! Buying things: the cash shops, their challenge board, and the Bonus Shop.

use super::bonus::{BonusItem, MUSIC_COST, MusicPack, RampAngle, SPENDING_CAP};
use super::catalog::{Card, CardState, Page, spreads};
use super::challenges::CHALLENGES;
use super::equipment::{Item, MAX_UPGRADE_LEVEL, Slot, Upgrade};
use super::game::{Game, Refusal, Screen};
use super::medals::event;
use super::text::Tutorial;
use crate::flight::config::GameMode;

/// What the shop shows while the mouse is over a level of an upgrade bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradePreview {
    pub level: u8,
    pub cost: i64,
    /// Printed in red when negative.
    pub cash_after: i64,
    pub affordable: bool,
    /// The highest level the player could buy right now: the arrow is green up to here and red
    /// beyond. Equal to the current level when nothing is affordable.
    pub reachable: u8,
}

/// What a click on a catalog card did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    /// Paid and put on (sound "cash").
    Bought,
    /// Owned before, put on (sound "equip").
    Equipped,
    /// It was already on.
    Unchanged,
}

/// One challenge on the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChallengeCard {
    pub index: usize,
    pub name: &'static str,
    pub description: &'static str,
    pub difficulty: &'static str,
    pub stars: u8,
    pub done: bool,
    /// Only shown for completed ones.
    pub reward: Option<i64>,
}

/// One item of the Bonus Shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BonusCard {
    pub item: BonusItem,
    pub name: &'static str,
    pub level: u8,
    pub max_level: u8,
    /// Price of the next level, `None` when there is none.
    pub cost: Option<i64>,
    pub pitch: &'static str,
}

/// What a click in the Bonus Shop did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusAction {
    Bought,
    /// Show the slider of the ramp-angle tool.
    OpenRampTool,
    /// The VHS screen is open now.
    OpenedVhs,
}

impl Game {
    /// The equipment boxes of the current mode. Payloads only make sense with obstacles.
    pub fn slots(&self) -> &'static [Slot] {
        if self.run.mode == GameMode::Story {
            &Slot::ALL
        } else {
            &[Slot::Sleigh, Slot::Glider, Slot::Boost]
        }
    }

    /// `None` for levels that are owned already or don't exist.
    pub fn preview_upgrade(&self, upgrade: Upgrade, level: u8) -> Option<UpgradePreview> {
        let current = self.run.upgrade_level(upgrade);
        if level <= current || level > MAX_UPGRADE_LEVEL {
            return None;
        }
        let cost = upgrade.cost(level);
        let cash = self.run.cash;
        Some(UpgradePreview {
            level,
            cost,
            cash_after: cash - cost,
            affordable: cost <= cash,
            // Prices only go up with the level.
            reachable: (current + 1..=MAX_UPGRADE_LEVEL)
                .take_while(|&level| upgrade.cost(level) <= cash)
                .last()
                .unwrap_or(current),
        })
    }

    /// Buys a level directly. Levels in between are neither needed nor charged (L2583).
    pub fn buy_upgrade(&mut self, upgrade: Upgrade, level: u8) -> Result<(), Refusal> {
        self.expect_any_shop()?;
        let preview = self
            .preview_upgrade(upgrade, level)
            .ok_or(Refusal::NotForSale)?;
        if !preview.affordable {
            return Err(Refusal::NotEnoughCash);
        }
        self.run.cash = preview.cash_after;
        self.run.set_upgrade_level(upgrade, level);
        Ok(())
    }

    /// Call when a catalog is opened: the first one ever comes with a tutorial.
    pub fn open_catalog(&mut self) -> Result<(), Refusal> {
        self.expect_any_shop()?;
        self.show_tutorial(Tutorial::Catalog);
        Ok(())
    }

    /// All pages of a slot's catalog.
    pub fn catalog(&self, slot: Slot) -> Vec<Page> {
        let card = |index: Option<usize>| -> Option<Card> { self.card(slot.item(index?)) };
        spreads(slot, self.has_omega_catalog())
            .iter()
            .map(|spread| Page {
                left: spread.left.map(card),
                right: spread.right.map(card),
            })
            .collect()
    }

    /// The item worn in a slot, for the box in the shop.
    pub fn equipped(&self, slot: Slot) -> &'static Item {
        slot.item(self.run.locker(slot).equipped())
    }

    /// Buys an item, or puts it on if it is owned (L2767).
    pub fn choose_item(&mut self, slot: Slot, index: usize) -> Result<Purchase, Refusal> {
        self.expect_any_shop()?;
        if index == 0 || index >= slot.len() || !self.slots().contains(&slot) {
            return Err(Refusal::NotForSale);
        }
        let item = slot.item(index);
        if !self.is_sold(item) {
            return Err(Refusal::NotForSale);
        }
        let locker = self.run.locker(slot);
        if locker.owns(index) {
            if locker.equipped() == index {
                return Ok(Purchase::Unchanged);
            }
            self.wear(item);
            return Ok(Purchase::Equipped);
        }
        if self.run.cash < item.cost {
            return Err(Refusal::NotEnoughCash);
        }
        self.run.cash -= item.cost;
        self.wear(item);
        Ok(Purchase::Bought)
    }

    /// Clicking the money: 1 $ up, then 1 $ down, each once per profile. In Arcade it's the other
    /// way round (L2473-L2497). Returns the change.
    pub fn click_money(&mut self) -> Result<i64, Refusal> {
        self.expect_any_shop()?;
        let (medal, change) = if !self.profile.medals[event::GIVE_AN_INCH] {
            (event::GIVE_AN_INCH, 1)
        } else if !self.profile.medals[event::TAKE_A_YARD] {
            (event::TAKE_A_YARD, -1)
        } else {
            return Ok(0);
        };
        let change = if self.run.mode == GameMode::Arcade {
            -change
        } else {
            change
        };
        self.award_medal(medal);
        self.run.cash += change;
        Ok(change)
    }

    /// The challenge board of the current mode.
    pub fn challenge_board(&self) -> Vec<ChallengeCard> {
        CHALLENGES
            .iter()
            .filter(|challenge| challenge.available_in(self.run.mode))
            .map(|challenge| {
                let done = self.run.challenges[challenge.index];
                ChallengeCard {
                    index: challenge.index,
                    name: challenge.name,
                    description: challenge.description,
                    difficulty: challenge.difficulty_name(),
                    stars: challenge.stars(),
                    done,
                    reward: done.then(|| challenge.board_reward()),
                }
            })
            .collect()
    }

    fn has_omega_catalog(&self) -> bool {
        self.profile.bonus_level(BonusItem::OmegaCatalog) > 0
    }

    fn is_sold(&self, item: &Item) -> bool {
        (!item.is_omega() || self.has_omega_catalog())
            && (!item.is_secret() || self.run.mode == GameMode::Story)
    }

    fn card(&self, item: &'static Item) -> Option<Card> {
        if !self.is_sold(item) {
            return None;
        }
        let locker = self.run.locker(item.slot);
        let owned = locker.owns(item.index);
        Some(Card {
            item,
            state: if owned && locker.equipped() == item.index {
                CardState::Equipped
            } else if owned {
                CardState::Owned
            } else if item.is_secret() {
                CardState::Hidden
            } else if item.cost <= self.run.cash {
                CardState::ForSale
            } else {
                CardState::CannotAfford
            },
            gauges: item.slot.gauges(item.index),
            price: (!owned).then_some(item.cost),
        })
    }

    fn wear(&mut self, item: &Item) {
        if item.is_secret() {
            self.award_medal(event::BRICK);
        }
        self.run.locker_mut(item.slot).equip(item.index);
    }

    // ----- Bonus Shop -----

    /// Has the player spent so much that most of the shop is blocked?
    pub fn is_bonus_shop_capped(&self) -> bool {
        self.profile.stats.bonus_points - self.profile.points >= SPENDING_CAP
    }

    pub fn bonus_cards(&self) -> [BonusCard; BonusItem::ALL.len()] {
        BonusItem::ALL.map(|item| {
            let level = self.profile.bonus_level(item);
            BonusCard {
                item,
                name: item.name(),
                level,
                max_level: item.max_level(),
                cost: item.next_cost(level),
                pitch: item.pitch(level),
            }
        })
    }

    /// A click on an item: buys the next level. The ramp tool and the VHS open right after, and on
    /// every later click.
    pub fn choose_bonus(&mut self, item: BonusItem) -> Result<BonusAction, Refusal> {
        self.expect(Screen::BonusShop)?;
        if item.is_capped() && self.is_bonus_shop_capped() {
            return Err(Refusal::SpendingCap);
        }
        let cost = item.next_cost(self.profile.bonus_level(item));
        if let Some(cost) = cost {
            self.spend_points(cost)?;
            self.profile.bonus[item.index()] += 1;
        }
        match item {
            BonusItem::RampAngle => Ok(BonusAction::OpenRampTool),
            BonusItem::Vhs => {
                self.goto(Screen::Vhs);
                Ok(BonusAction::OpenedVhs)
            }
            _ if cost.is_some() => Ok(BonusAction::Bought),
            _ => Err(Refusal::SoldOut),
        }
    }

    /// Buys a music pack if needed and uses it for the flights from now on.
    pub fn choose_music(&mut self, pack: MusicPack) -> Result<(), Refusal> {
        self.expect(Screen::BonusShop)?;
        if !self.profile.music_owned[pack.index()] {
            self.spend_points(MUSIC_COST)?;
            self.profile.music_owned[pack.index()] = true;
        }
        self.profile.music = pack;
        self.request_save();
        Ok(())
    }

    /// The handle of the ramp tool was dragged to `y`, from [`RampAngle::SLIDER_TOP`] to
    /// [`RampAngle::SLIDER_BOTTOM`].
    pub fn set_ramp_slider(&mut self, y: f64) -> Result<(), Refusal> {
        self.set_ramp_angle(RampAngle::from_slider(y))
    }

    pub fn reset_ramp_angle(&mut self) -> Result<(), Refusal> {
        self.set_ramp_angle(RampAngle::reset())
    }

    fn set_ramp_angle(&mut self, angle: RampAngle) -> Result<(), Refusal> {
        self.expect(Screen::BonusShop)?;
        if self.profile.bonus_level(BonusItem::RampAngle) == 0 {
            return Err(Refusal::Locked);
        }
        self.profile.ramp_angle = angle;
        self.request_save();
        Ok(())
    }

    fn spend_points(&mut self, cost: i64) -> Result<(), Refusal> {
        if self.profile.points < cost {
            return Err(Refusal::NotEnoughPoints);
        }
        self.profile.points -= cost;
        self.request_save();
        Ok(())
    }
}
