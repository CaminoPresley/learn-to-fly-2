//! Compares the tables in `meta` with the original script, entry by entry.

use std::collections::HashMap;
use std::path::Path;

use game_core::flight::config::GameMode;
use game_core::meta::bonus::{BonusItem, MUSIC_COST, MusicPack, SPENDING_CAP};
use game_core::meta::catalog::{Spread, spreads};
use game_core::meta::challenges::{CHALLENGES, ChallengeRule};
use game_core::meta::equipment::{
    BOOSTS, GLIDERS, MAX_UPGRADE_LEVEL, PAYLOADS, SLEIGHS, Slot, Upgrade,
};
use game_core::meta::medals::MEDALS;
use game_core::meta::options::KeyCode;

fn script() -> String {
    script_file("Main timeline.as")
}

fn script_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../scripts")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Everything between the first `start` and the next `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text
        .find(start)
        .unwrap_or_else(|| panic!("{start} not found"))
        + start.len();
    let length = text[from..]
        .find(end)
        .unwrap_or_else(|| panic!("{end} not found"));
    &text[from..from + length]
}

/// Splits at commas outside of quotes and drops the quotes.
fn values(list: &str) -> Vec<String> {
    let mut values = vec![String::new()];
    let mut quoted = false;
    let mut characters = list.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => values.last_mut().unwrap().extend(characters.next()),
            '"' => quoted = !quoted,
            ',' if !quoted => values.push(String::new()),
            _ => values.last_mut().unwrap().push(character),
        }
    }
    values.iter().map(|value| value.trim().to_owned()).collect()
}

/// The contents of `name = new Array(...)`.
fn strings(script: &str, name: &str) -> Vec<String> {
    let start = format!("\n{name} = new Array(");
    values(between(script, &start, ");"))
}

fn numbers(script: &str, name: &str) -> Vec<f64> {
    strings(script, name)
        .iter()
        .map(|value| value.parse().unwrap_or_else(|_| panic!("{name}: {value}")))
        .collect()
}

fn assert_table<T>(script: &str, name: &str, items: &[T], stat: fn(&T) -> f64) {
    let ours: Vec<f64> = items.iter().map(stat).collect();
    let mut theirs = numbers(script, name);
    assert!(theirs.len() >= ours.len(), "{name}");
    // Some tables have spare entries that no item uses.
    theirs.truncate(ours.len());
    assert_eq!(ours, theirs, "{name}");
}

#[test]
fn equipment_names_and_prices() {
    let script = script();
    for (slot, name) in [
        (Slot::Sleigh, "sleigh"),
        (Slot::Glider, "glider"),
        (Slot::Boost, "boost"),
        (Slot::Payload, "payload"),
    ] {
        let names: Vec<_> = slot.items().map(|item| item.name.to_owned()).collect();
        assert_eq!(names, strings(&script, &format!("stat_{name}_name")));
        let costs: Vec<_> = slot.items().map(|item| item.cost as f64).collect();
        assert_eq!(costs, numbers(&script, &format!("stat_{name}_cost")));
        for (index, item) in slot.items().enumerate() {
            assert_eq!((item.slot, item.index), (slot, index));
            assert!(!item.description.is_empty(), "{}", item.name);
        }
    }
}

#[test]
fn sleigh_stats() {
    let s = script();
    assert_table(&s, "stat_sleigh_speed", &SLEIGHS, |i| i.stats.speed);
    assert_table(&s, "stat_sleigh_friction", &SLEIGHS, |i| i.stats.friction);
    assert_table(&s, "stat_takeoff_mult", &SLEIGHS, |i| i.stats.takeoff_mult);
    assert_table(&s, "stat_sleigh_jump", &SLEIGHS, |i| i.stats.jump);
    assert_table(&s, "stat_sleigh_takeoff", &SLEIGHS, |i| i.stats.takeoff);
    assert_table(&s, "stat_sleigh_spin", &SLEIGHS, |i| i.stats.spin);
    assert_table(&s, "stat_sleigh_gravity", &SLEIGHS, |i| i.stats.gravity);
    assert_table(&s, "stat_sleigh_resistance", &SLEIGHS, |i| {
        i.stats.resistance
    });
}

#[test]
fn glider_stats() {
    let s = script();
    let table = |name: &str, stat| assert_table(&s, &format!("stat_{name}"), &GLIDERS, stat);
    table("glider_flight", |i| i.flight);
    table("glider_speed", |i| i.stats.red_zone);
    table("gliding_speed", |i| i.stats.gliding_speed);
    table("falling_speed", |i| i.stats.falling_speed);
    table("glider_control", |i| i.stats.control);
    table("glider_catch", |i| i.stats.catch);
    table("glider_upcatch", |i| i.stats.upcatch);
    table("glider_lift_max", |i| i.stats.lift_max);
    table("glider_lift_min", |i| i.stats.lift_min);
    table("glider_prop_lift", |i| i.stats.prop_lift);
    table("glider_prop_resist_x", |i| i.stats.prop_resist_x);
    table("glider_prop_resist_y", |i| i.stats.prop_resist_y);
    table("glider_prop_fuel", |i| i.stats.prop_fuel);
    table("glider_prop_decay", |i| i.stats.prop_decay);
    table("glider_spin", |i| i.stats.spin);
    table("glider_spin_red", |i| i.stats.spin_red_zone);
    table("glider_gravity", |i| i.stats.gravity);
    table("glider_float", |i| i.stats.float);
    table("glider_pile_offset", |i| i.stats.pile_offset);
    table("glider_hud", |i| f64::from(i.stats.hud));
}

#[test]
fn boost_and_payload_stats() {
    let s = script();
    assert_table(&s, "stat_boost_type", &BOOSTS, |i| f64::from(i.stats.kind));
    assert_table(&s, "stat_boost_thrust", &BOOSTS, |i| i.stats.thrust);
    assert_table(&s, "stat_boost_economy", &BOOSTS, |i| i.stats.economy);
    assert_table(&s, "stat_payload_power", &PAYLOADS, |i| i.stats.power);
    assert_table(&s, "stat_payload_weight", &PAYLOADS, |i| i.weight);
    assert_table(&s, "stat_payload_boom", &PAYLOADS, |i| i.stats.boom);
    assert_table(&s, "stat_payload_boom_out", &PAYLOADS, |i| i.stats.boom_out);
    assert_table(&s, "stat_payload_resist", &PAYLOADS, |i| i.stats.resist);
}

#[test]
fn upgrades() {
    let script = script();
    for (upgrade, name) in [
        (Upgrade::RampLength, "test_upg_length"),
        (Upgrade::RampHeight, "test_upg_height"),
        (Upgrade::Fuel, "test_upg_fuel"),
    ] {
        let costs = numbers(&script, &format!("{name}_cost"));
        let effects = numbers(&script, name);
        for level in 0..=MAX_UPGRADE_LEVEL {
            assert_eq!(upgrade.cost(level) as f64, costs[usize::from(level)]);
            assert_eq!(upgrade.value(level), effects[usize::from(level)]);
        }
    }
}

/// The arguments of all `list.push(...)` calls in a piece of the script.
fn pushed(text: &str, list: &str) -> Vec<String> {
    let call = format!("{list}.push(");
    text.lines()
        .filter_map(|line| line.trim().strip_prefix(call.as_str()))
        .map(|rest| values(&rest[..rest.rfind(')').unwrap()]).remove(0))
        .collect()
}

#[test]
fn challenges() {
    let script = script();
    let body = between(&script, "\nresetChallenges = function", "\n};");
    // One block for Story, one for the rest.
    let (story, classic) = body.rsplit_once("} else {").unwrap();

    let goals = pushed(story, "challengeGoals");
    let names = pushed(story, "challengeName");
    let difficulty = pushed(story, "challengeDiff");
    let classic_goals = pushed(classic, "challengeGoals");
    let classic_names = pushed(classic, "challengeName");
    let classic_difficulty = pushed(classic, "challengeDiff");
    for list in [
        &goals,
        &names,
        &difficulty,
        &classic_goals,
        &classic_names,
        &classic_difficulty,
    ] {
        assert_eq!(list.len(), CHALLENGES.len());
    }
    for challenge in &CHALLENGES {
        let i = challenge.index;
        assert_eq!(challenge.name, names[i]);
        assert_eq!(
            challenge.goal,
            goals[i].parse::<f64>().unwrap(),
            "{}",
            names[i]
        );
        assert_eq!(
            challenge.difficulty.to_string(),
            difficulty[i],
            "{}",
            names[i]
        );
        let obstacles = matches!(
            challenge.rule,
            ChallengeRule::Destroy(_) | ChallengeRule::Combo
        );
        assert_eq!(challenge.available_in(GameMode::Classic), !obstacles);
        assert_eq!(challenge.name, classic_names[i]);
        if obstacles {
            assert_eq!(classic_goals[i], "99999", "{}", names[i]);
        } else {
            assert_eq!(challenge.goal, classic_goals[i].parse::<f64>().unwrap());
            assert_eq!(challenge.difficulty.to_string(), classic_difficulty[i]);
        }
    }

    for (name, mode) in [
        ("challengeRewards", GameMode::Story),
        ("challengeRewardsClassic", GameMode::Classic),
    ] {
        let rewards = numbers(&script, name);
        for challenge in &CHALLENGES {
            let reward = rewards[usize::from(challenge.difficulty) - 1];
            assert_eq!(challenge.reward(mode) as f64, reward);
        }
    }
}

#[test]
fn medals() {
    let script = script();
    let body = between(&script, "\nresetMedals = function", "\n};");
    let goals = pushed(body, "medalGoals");
    let names = pushed(body, "medalName");
    let rewards = pushed(body, "medalReward");
    assert_eq!((goals.len(), names.len(), rewards.len()), (50, 50, 50));
    for (index, medal) in MEDALS.iter().enumerate() {
        assert_eq!(medal.index, index);
        assert_eq!(medal.name, names[index]);
        assert_eq!(medal.reward.to_string(), rewards[index], "{}", medal.name);
        match goals[index].as_str() {
            // The arcade goal is in the check (L1955), not in the table.
            "true" if index == 26 => assert_eq!(medal.goal, 12500.0),
            "true" | "false" => {}
            goal => assert_eq!(medal.goal, goal.parse::<f64>().unwrap(), "{}", medal.name),
        }
    }
    assert_eq!(MEDALS.iter().filter(|medal| medal.is_real()).count(), 48);
}

#[test]
fn bonus_shop() {
    let script = script();
    // Four entries per item: three levels and a 0.
    let costs = numbers(&script, "bonusItemCost");
    assert_eq!(costs.len(), 4 * BonusItem::ALL.len());
    for (item, theirs) in BonusItem::ALL.into_iter().zip(costs.chunks(4)) {
        for (level, &cost) in theirs.iter().enumerate() {
            let ours = item.next_cost(level as u8).unwrap_or(0);
            assert_eq!(ours as f64, cost, "{}", item.name());
        }
    }
    let packs = strings(&script, "musicFlight");
    assert_eq!(packs.len(), MusicPack::ALL.len());
    for (pack, name) in MusicPack::ALL.into_iter().zip(&packs) {
        let tracks = pack.flight_tracks().map(str::to_owned);
        assert_eq!(tracks, [1, 2, 3].map(|layer| format!("{name}{layer}")));
    }
    // The same four entries, but packs have a single level.
    let music_costs = numbers(&script, "musicCost");
    assert_eq!(music_costs.len(), 4 * MusicPack::ALL.len());
    for (pack, theirs) in MusicPack::ALL.into_iter().zip(music_costs.chunks(4)) {
        assert_eq!(theirs, [MUSIC_COST as f64, 0.0, 0.0, 0.0], "{pack:?}");
    }
    let cap = between(&script, "bonusPointSpendingCap:Number = ", ";");
    assert_eq!(SPENDING_CAP.to_string(), cap);
}

/// The two cards of every page in `shop_mag_page_*.as`, by page label such as "glider4".
fn pages(file: &str) -> HashMap<String, [Option<usize>; 2]> {
    let script = script_file(&format!("Library/!Shop/!mc/{file}.as"));
    script
        .split("// ---- layer ")
        .filter_map(|section| section.strip_prefix("\"Page Label\", frame "))
        .map(|section| {
            let label = between(section, "(\"", "\")").to_owned();
            // Blank cards have their line commented out.
            let card = |icon: &str| {
                let lines = section.lines().map(str::trim);
                let mut levels = lines.filter_map(|line| line.strip_prefix(icon));
                levels
                    .next()
                    .map(|level| level.trim_end_matches(';').parse().unwrap())
            };
            (label, [card("icon1.lvl = "), card("icon2.lvl = ")])
        })
        .collect()
}

#[test]
fn catalog_pages() {
    for (omega, suffix, count) in [(false, "", 11), (true, "_OMEGA", 13)] {
        let left = pages(&format!("shop_mag_page_left{suffix}"));
        let right = pages(&format!("shop_mag_page_right{suffix}"));
        assert_eq!((left.len(), right.len()), (count, count));
        let mut seen = 0;
        for (slot, name) in [
            (Slot::Sleigh, "sleigh"),
            (Slot::Glider, "glider"),
            (Slot::Boost, "boost"),
            (Slot::Payload, "payload"),
        ] {
            for (number, spread) in (1..).zip(spreads(slot, omega)) {
                let label = format!("{name}{number}");
                let theirs = Spread {
                    left: left[&label],
                    right: right[&label],
                };
                assert_eq!(*spread, theirs, "{label}{suffix}");
                seen += 1;
            }
        }
        assert_eq!(seen, count);
    }
}

#[test]
fn key_names() {
    let script = script();
    let names: HashMap<u16, String> = script
        .lines()
        .filter_map(|line| line.trim().strip_prefix("keycode_array["))
        .filter_map(|line| line.split_once("] = "))
        .filter_map(|(code, name)| {
            let name = name.trim_end_matches(';');
            Some((code.parse().ok()?, values(name).remove(0)))
        })
        .collect();
    assert!(names.len() > 80);
    for code in 0..=255 {
        let theirs = names.get(&code).map_or("unknown", String::as_str);
        assert_eq!(KeyCode(code).name(), theirs, "key {code}");
    }
}
