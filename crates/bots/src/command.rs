//! The `?bot` chat commands: quick changes to an arena's bots in play.

use crate::behaviours::Behaviour;
use crate::lineup::{Lineup, State, Teams as TeamRule};
use crate::set::{parse_ship, BotSet, BotSpec, Freq as BotFreq};
use crate::skill::Skill as Level;
use sim::settings::ShipKind;

/// Which bots a command changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    All,
    Name(String),
}

/// A parsed `?bot` command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BotCommand {
    Help,
    List,
    Sets,
    Load(String),
    AddSet(String),
    Add {
        count: u8,
        ship: ShipKind,
        freq: BotFreq,
        skill: Level,
        behaviour: Behaviour,
    },
    Remove(String),
    RecallAll,
    DeployAll,
    Ship(Target, ShipKind),
    Freq(Target, u16),
    Skill(Target, Level),
    Do(Target, Behaviour),
    Keep(Option<u8>),
    Teams(TeamRule),
    Save(Option<String>),
}

/// What the game must do after a command, besides the lineup change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    /// Save the arena's lineup with the zone.
    SaveZone,
    /// Save the lineup as a bot set with this name.
    SaveSet(String),
}

/// One line per command, for `?bot` and `?bot help`.
pub const HELP: &[&str] = &[
    "?bot list - bots in this arena",
    "?bot sets - bot sets in the library",
    "?bot load <set> / ?bot addset <set> - replace with / add a set",
    "?bot add [n] <ship> [freq f] [easy/normal/hard] [behaviour] - add bots",
    "?bot remove <name> / ?bot recall all - send one / all out",
    "?bot deploy all - bring every waiting bot in",
    "?bot ship|freq|skill|do <name or all> <value> - change bots",
    "?bot keep <n or off> - keep n pilots in the arena",
    "?bot teams <even/one/own/set> - how auto teams are chosen",
    "?bot save [set name] - save the lineup (to the zone, or as a set)",
];

const ADD_USAGE: &str = "Usage: ?bot add [n] <ship> [freq f] [easy/normal/hard] [behaviour]";

/// Read a `?bot ...` line.
pub fn parse(line: &str) -> Result<BotCommand, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words
        .first()
        .is_none_or(|w| !w.eq_ignore_ascii_case("?bot"))
    {
        return Err("Not a ?bot command.".into());
    }
    let Some(sub) = words.get(1) else {
        return Ok(BotCommand::Help);
    };
    let rest = &words[2..];
    let joined = rest.join(" ");
    let sub = sub.to_lowercase();
    let usage = |u: &str| format!("Usage: ?bot {u}");
    match sub.as_str() {
        "help" => Ok(BotCommand::Help),
        "list" => Ok(BotCommand::List),
        "sets" => Ok(BotCommand::Sets),
        "load" | "addset" => {
            if joined.is_empty() {
                return Err(usage(&format!("{sub} <set>")));
            }
            Ok(if sub == "load" {
                BotCommand::Load(joined)
            } else {
                BotCommand::AddSet(joined)
            })
        }
        "add" => parse_add(rest).ok_or_else(|| ADD_USAGE.to_string()),
        "remove" => {
            if joined.is_empty() {
                return Err(usage("remove <name>"));
            }
            Ok(BotCommand::Remove(joined))
        }
        // "recall all" (or nothing) is everyone; "recall <name>" one bot.
        "recall" if joined.is_empty() || joined.eq_ignore_ascii_case("all") => {
            Ok(BotCommand::RecallAll)
        }
        "recall" => Ok(BotCommand::Remove(joined)),
        "deploy" if joined.is_empty() || joined.eq_ignore_ascii_case("all") => {
            Ok(BotCommand::DeployAll)
        }
        "deploy" => Err(usage("deploy all")),
        "ship" => {
            let (t, v) = split_last(rest, 1).ok_or_else(|| usage("ship <name or all> <ship>"))?;
            let ship = parse_ship(&v).ok_or_else(|| usage("ship <name or all> <ship>"))?;
            Ok(BotCommand::Ship(t, ship))
        }
        "freq" => {
            let (t, v) = split_last(rest, 1).ok_or_else(|| usage("freq <name or all> <number>"))?;
            let f = v
                .parse::<u16>()
                .ok()
                .filter(|f| *f <= 9999)
                .ok_or_else(|| usage("freq <name or all> <number>"))?;
            Ok(BotCommand::Freq(t, f))
        }
        "skill" => {
            let (t, v) = split_last(rest, 1)
                .ok_or_else(|| usage("skill <name or all> <easy/normal/hard>"))?;
            let k =
                Level::parse(&v).ok_or_else(|| usage("skill <name or all> <easy/normal/hard>"))?;
            Ok(BotCommand::Skill(t, k))
        }
        "do" => {
            for n in [2, 1] {
                if let Some((t, v)) = split_last(rest, n) {
                    if let Some(b) = Behaviour::parse(&v) {
                        return Ok(BotCommand::Do(t, b));
                    }
                }
            }
            Err(usage("do <name or all> <pub fighter/duelist/turret>"))
        }
        "keep" => match rest {
            [w] if w.eq_ignore_ascii_case("off") => Ok(BotCommand::Keep(None)),
            [w] => w
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=32).contains(n))
                .map(|n| BotCommand::Keep(Some(n)))
                .ok_or_else(|| usage("keep <1-32 or off>")),
            _ => Err(usage("keep <1-32 or off>")),
        },
        "teams" => TeamRule::parse(&joined)
            .map(BotCommand::Teams)
            .ok_or_else(|| usage("teams <even/one/own/set>")),
        "save" => Ok(BotCommand::Save((!joined.is_empty()).then_some(joined))),
        _ => Err(format!(
            "Unknown ?bot command \"{sub}\". Type ?bot for the list."
        )),
    }
}

/// Split off the last `n` words as the value; the words before name the
/// bots ("all" = every bot). `None` if there is no target or value.
fn split_last(rest: &[&str], n: usize) -> Option<(Target, String)> {
    if rest.len() < n + 1 {
        return None;
    }
    let (t, v) = rest.split_at(rest.len() - n);
    let name = t.join(" ");
    let target = if name.eq_ignore_ascii_case("all") {
        Target::All
    } else {
        Target::Name(name)
    };
    Some((target, v.join(" ")))
}

fn parse_add(rest: &[&str]) -> Option<BotCommand> {
    let mut i = 0;
    let mut count = 1u8;
    if let Some(n) = rest.first().and_then(|w| w.parse::<u8>().ok()) {
        if !(1..=32).contains(&n) {
            return None;
        }
        count = n;
        i = 1;
    }
    let ship = parse_ship(rest.get(i)?)?;
    i += 1;
    let mut freq = BotFreq::Auto;
    let mut skill = Level::Normal;
    let mut behaviour = Behaviour::PubFighter;
    while i < rest.len() {
        let w = rest[i];
        if w.eq_ignore_ascii_case("freq") {
            freq = BotFreq::parse(rest.get(i + 1)?)?;
            i += 2;
        } else if let Some(k) = Level::parse(w) {
            skill = k;
            i += 1;
        } else if let Some(b) = rest
            .get(i + 1)
            .and_then(|n| Behaviour::parse(&format!("{w} {n}")))
        {
            behaviour = b;
            i += 2;
        } else {
            behaviour = Behaviour::parse(w)?;
            i += 1;
        }
    }
    Some(BotCommand::Add {
        count,
        ship,
        freq,
        skill,
        behaviour,
    })
}

/// The bots a target names, or a message.
fn targets(lineup: &Lineup, t: &Target) -> Result<Vec<usize>, String> {
    match t {
        Target::All => Ok((0..lineup.bots.len()).collect()),
        Target::Name(n) => lineup.find(n).map(|i| vec![i]),
    }
}

/// A set by name: exact (any letter case), else the only one starting so.
fn find_set<'a>(library: &'a [BotSet], name: &str) -> Option<&'a BotSet> {
    let n = name.trim().to_lowercase();
    if let Some(s) = library.iter().find(|s| s.name.to_lowercase() == n) {
        return Some(s);
    }
    let hits: Vec<&BotSet> = library
        .iter()
        .filter(|s| s.name.to_lowercase().starts_with(&n))
        .collect();
    (hits.len() == 1).then(|| hits[0])
}

fn who(lineup: &Lineup, ids: &[usize]) -> String {
    if ids.len() == 1 {
        lineup.bots[ids[0]].spec.name.clone()
    } else {
        "All bots".into()
    }
}

/// Carry out a command on the lineup. Returns the chat replies and what
/// else the game must do.
pub fn apply(cmd: &BotCommand, lineup: &mut Lineup, library: &[BotSet]) -> (Vec<String>, Effect) {
    let one = |s: String| (vec![s], Effect::None);
    match cmd {
        BotCommand::Help => (HELP.iter().map(|s| s.to_string()).collect(), Effect::None),
        BotCommand::List => {
            if lineup.bots.is_empty() {
                return one("No bots in this arena. Type ?bot sets, then ?bot load <set>.".into());
            }
            let lines = lineup
                .bots
                .iter()
                .map(|b| {
                    let (freq, state) = match b.state {
                        State::InPlay { freq, .. } => (freq.to_string(), "In play"),
                        State::Waiting => (b.spec.freq.text(), "Waiting"),
                    };
                    format!(
                        "{}  {}  freq {freq}  {}  {}  {state}",
                        b.spec.name,
                        b.spec.ship.section_name(),
                        b.spec.skill.name(),
                        b.spec.behaviour.shown_name(b.spec.ship)
                    )
                })
                .collect();
            (lines, Effect::None)
        }
        BotCommand::Sets => {
            let names: Vec<&str> = library.iter().map(|s| s.name.as_str()).collect();
            one(format!("Sets: {}", names.join(", ")))
        }
        BotCommand::Load(n) | BotCommand::AddSet(n) => {
            let Some(set) = find_set(library, n) else {
                return one(format!("No set called {n}. Type ?bot sets."));
            };
            if matches!(cmd, BotCommand::Load(_)) {
                lineup.load(set);
                one(format!(
                    "Loaded {}: {} bots waiting. Type ?bot deploy all to bring them in.",
                    set.name,
                    set.bots.len()
                ))
            } else {
                lineup.add_set(set);
                one(format!("Added {} bots from {}.", set.bots.len(), set.name))
            }
        }
        BotCommand::Add {
            count,
            ship,
            freq,
            skill,
            behaviour,
        } => {
            let mut names = Vec::new();
            for _ in 0..*count {
                let base = ship.section_name();
                let name = (1..)
                    .map(|k| format!("{base} {k}"))
                    .find(|n| lineup.unique_name(n) == *n)
                    .expect("free");
                lineup.add(BotSpec {
                    name: name.clone(),
                    ship: *ship,
                    freq: *freq,
                    skill: *skill,
                    behaviour: *behaviour,
                });
                names.push(name);
            }
            let then = if lineup.deploy_all {
                "coming in"
            } else {
                "waiting; ?bot deploy all brings them in"
            };
            one(format!("Added {} ({then}).", names.join(", ")))
        }
        BotCommand::Remove(n) => match lineup.find(n) {
            Ok(i) => {
                lineup.bots[i].held = true;
                one(format!("{} recalled.", lineup.bots[i].spec.name))
            }
            Err(e) => one(e),
        },
        BotCommand::RecallAll => {
            lineup.deploy_all = false;
            lineup.dispersal.keep = None;
            lineup.bots.iter_mut().for_each(|b| b.held = true);
            one("All bots recalled.".into())
        }
        BotCommand::DeployAll => {
            lineup.deploy_all = true;
            lineup.bots.iter_mut().for_each(|b| b.held = false);
            one(format!("Bringing in {} bots.", lineup.waiting()))
        }
        BotCommand::Ship(t, ship) => match targets(lineup, t) {
            Ok(ids) => {
                ids.iter().for_each(|&i| lineup.bots[i].spec.ship = *ship);
                one(format!(
                    "{} now fly {}.",
                    who(lineup, &ids),
                    ship.section_name()
                ))
            }
            Err(e) => one(e),
        },
        BotCommand::Freq(t, f) => match targets(lineup, t) {
            Ok(ids) => {
                ids.iter()
                    .for_each(|&i| lineup.bots[i].spec.freq = BotFreq::Fixed(*f));
                one(format!("{} now on freq {f}.", who(lineup, &ids)))
            }
            Err(e) => one(e),
        },
        BotCommand::Skill(t, k) => match targets(lineup, t) {
            Ok(ids) => {
                ids.iter().for_each(|&i| lineup.bots[i].spec.skill = *k);
                one(format!("{} now {}.", who(lineup, &ids), k.name()))
            }
            Err(e) => one(e),
        },
        BotCommand::Do(t, b) => match targets(lineup, t) {
            Ok(ids) => {
                ids.iter().for_each(|&i| lineup.bots[i].spec.behaviour = *b);
                one(format!("{} now {}.", who(lineup, &ids), b.name()))
            }
            Err(e) => one(e),
        },
        BotCommand::Keep(k) => {
            lineup.dispersal.keep = *k;
            match k {
                Some(n) => one(format!("Keeping {n} pilots in the arena.")),
                None => one("No longer keeping a pilot count.".into()),
            }
        }
        BotCommand::Teams(t) => {
            lineup.dispersal.teams = *t;
            one(format!("Teams: {}.", t.name()))
        }
        BotCommand::Save(None) => (vec!["Saved this arena's lineup.".into()], Effect::SaveZone),
        BotCommand::Save(Some(n)) => (
            vec![format!("Saved as set \"{n}\".")],
            Effect::SaveSet(n.clone()),
        ),
    }
}

/// The short name of a command, for permission checks ("list", "add"...).
pub fn sub_name(cmd: &BotCommand) -> &'static str {
    match cmd {
        BotCommand::Help => "help",
        BotCommand::List => "list",
        BotCommand::Sets => "sets",
        BotCommand::Load(_) => "load",
        BotCommand::AddSet(_) => "addset",
        BotCommand::Add { .. } => "add",
        BotCommand::Remove(_) => "remove",
        BotCommand::RecallAll => "recall",
        BotCommand::DeployAll => "deploy",
        BotCommand::Ship(..) => "ship",
        BotCommand::Freq(..) => "freq",
        BotCommand::Skill(..) => "skill",
        BotCommand::Do(..) => "do",
        BotCommand::Keep(_) => "keep",
        BotCommand::Teams(_) => "teams",
        BotCommand::Save(_) => "save",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behaviours::Behaviour;
    use crate::lineup::{Lineup, State, Teams};
    use crate::set::builtin_sets;
    use crate::skill::Skill;
    use sim::settings::ShipKind;

    #[test]
    fn parse_every_command() {
        use BotCommand::*;
        let cases: Vec<(&str, BotCommand)> = vec![
            ("?bot", Help),
            ("?bot help", Help),
            ("?bot list", List),
            ("?bot sets", Sets),
            ("?bot load svs pub (8)", Load("svs pub (8)".into())),
            (
                "?bot addset Target practice",
                AddSet("Target practice".into()),
            ),
            (
                "?bot add warbird",
                Add {
                    count: 1,
                    ship: ShipKind::Warbird,
                    freq: crate::set::Freq::Auto,
                    skill: crate::skill::Skill::Normal,
                    behaviour: Behaviour::PubFighter,
                },
            ),
            (
                "?bot add 3 shark freq 1 hard duelist",
                Add {
                    count: 3,
                    ship: ShipKind::Shark,
                    freq: crate::set::Freq::Fixed(1),
                    skill: crate::skill::Skill::Hard,
                    behaviour: Behaviour::Duelist,
                },
            ),
            (
                "?BOT ADD 2 Javelin Easy Pub Fighter",
                Add {
                    count: 2,
                    ship: ShipKind::Javelin,
                    freq: crate::set::Freq::Auto,
                    skill: crate::skill::Skill::Easy,
                    behaviour: Behaviour::PubFighter,
                },
            ),
            ("?bot remove Raptor", Remove("Raptor".into())),
            ("?bot recall all", RecallAll),
            ("?bot recall", RecallAll),
            ("?bot recall Raptor", Remove("Raptor".into())),
            ("?bot deploy", DeployAll),
            ("?bot deploy all", DeployAll),
            (
                "?bot ship Raptor shark",
                Ship(Target::Name("Raptor".into()), ShipKind::Shark),
            ),
            ("?bot ship all 1", Ship(Target::All, ShipKind::Warbird)),
            (
                "?bot freq Turret 1 0",
                Freq(Target::Name("Turret 1".into()), 0),
            ),
            (
                "?bot skill all hard",
                Skill(Target::All, crate::skill::Skill::Hard),
            ),
            (
                "?bot do Raptor pub fighter",
                Do(Target::Name("Raptor".into()), Behaviour::PubFighter),
            ),
            ("?bot do all turret", Do(Target::All, Behaviour::Turret)),
            ("?bot keep 8", Keep(Some(8))),
            ("?bot keep off", Keep(None)),
            ("?bot teams even", Teams(crate::lineup::Teams::Even)),
            ("?bot teams own", Teams(crate::lineup::Teams::Own)),
            ("?bot save", Save(None)),
            ("?bot save My pub", Save(Some("My pub".into()))),
        ];
        for (line, want) in cases {
            assert_eq!(parse(line), Ok(want), "{line}");
        }
    }

    #[test]
    fn parse_errors_give_usage() {
        for (line, starts) in [
            ("?bot add", "Usage: ?bot add"),
            ("?bot add 3 zeppelin", "Usage: ?bot add"),
            ("?bot add 40 warbird", "Usage: ?bot add"),
            ("?bot keep lots", "Usage: ?bot keep"),
            ("?bot teams purple", "Usage: ?bot teams"),
            ("?bot ship Raptor", "Usage: ?bot ship"),
            ("?bot fly", "Unknown ?bot command"),
            ("?bot load", "Usage: ?bot load"),
            ("?bot deploy Raptor", "Usage: ?bot deploy all"),
        ] {
            let e = parse(line).unwrap_err();
            assert!(e.starts_with(starts), "{line}: {e}");
        }
    }

    fn lineup() -> Lineup {
        let mut l = Lineup::default();
        l.load(&builtin_sets()[0]);
        l
    }

    #[test]
    fn apply_add_names_unique() {
        let mut l = Lineup::default();
        let lib = builtin_sets();
        let (r, e) = apply(&parse("?bot add 2 warbird").unwrap(), &mut l, &lib);
        assert_eq!(e, Effect::None);
        apply(&parse("?bot add warbird").unwrap(), &mut l, &lib);
        let names: Vec<&str> = l.bots.iter().map(|b| b.spec.name.as_str()).collect();
        assert_eq!(names, ["Warbird 1", "Warbird 2", "Warbird 3"]);
        assert!(r[0].contains("Warbird 1, Warbird 2"), "{r:?}");
    }

    #[test]
    fn apply_skill_all() {
        let mut l = lineup();
        apply(
            &parse("?bot skill all easy").unwrap(),
            &mut l,
            &builtin_sets(),
        );
        assert!(l.bots.iter().all(|b| b.spec.skill == Skill::Easy));
    }

    #[test]
    fn apply_load_unknown_set_says_so() {
        let mut l = lineup();
        let (r, _) = apply(
            &parse("?bot load nonsense").unwrap(),
            &mut l,
            &builtin_sets(),
        );
        assert_eq!(r, ["No set called nonsense. Type ?bot sets."]);
        assert_eq!(l.bots.len(), 8, "lineup unchanged");
        let (r, _) = apply(&parse("?bot load target").unwrap(), &mut l, &builtin_sets());
        assert_eq!(l.bots.len(), 4, "{r:?}");
    }

    #[test]
    fn apply_remove_ambiguous() {
        let mut l = lineup();
        l.add_set(&crate::set::BotSet {
            name: "x".into(),
            bots: vec![crate::set::BotSpec {
                name: "Rascal".into(),
                ..l.bots[0].spec.clone()
            }],
        });
        let (r, _) = apply(&parse("?bot remove ra").unwrap(), &mut l, &builtin_sets());
        assert_eq!(r, ["ra matches Raptor, Rascal: type more of the name."]);
        let (r, _) = apply(&parse("?bot remove rap").unwrap(), &mut l, &builtin_sets());
        assert_eq!(r, ["Raptor recalled."]);
        assert!(l.bots[0].held);
    }

    #[test]
    fn apply_list_lines() {
        let mut l = lineup();
        l.entered(0, 3, 1, 10);
        let (r, _) = apply(&BotCommand::List, &mut l, &builtin_sets());
        assert_eq!(r[0], "Raptor  Warbird  freq 1  Hard  Pub fighter  In play");
        assert_eq!(
            r[6],
            "Moth  Weasel  freq auto  Normal  Pub fighter  Waiting"
        );
        assert_eq!(r.len(), 8);
        let (r, _) = apply(&BotCommand::List, &mut Lineup::default(), &builtin_sets());
        assert_eq!(
            r,
            ["No bots in this arena. Type ?bot sets, then ?bot load <set>."]
        );
    }

    #[test]
    fn apply_deploy_recall_keep_teams_save() {
        let mut l = lineup();
        let lib = builtin_sets();
        apply(&BotCommand::DeployAll, &mut l, &lib);
        assert!(l.deploy_all);
        l.entered(0, 3, 1, 10);
        apply(&BotCommand::RecallAll, &mut l, &lib);
        assert!(!l.deploy_all && l.bots.iter().all(|b| b.held));
        assert_eq!(
            l.bots[0].state,
            State::InPlay {
                id: 3,
                freq: 1,
                since: 10
            },
            "the runner moves it out"
        );
        apply(&parse("?bot keep 6").unwrap(), &mut l, &lib);
        assert_eq!(l.dispersal.keep, Some(6));
        apply(&parse("?bot teams one").unwrap(), &mut l, &lib);
        assert_eq!(l.dispersal.teams, Teams::One);
        assert_eq!(
            apply(&parse("?bot save").unwrap(), &mut l, &lib).1,
            Effect::SaveZone
        );
        assert_eq!(
            apply(&parse("?bot save Mine").unwrap(), &mut l, &lib).1,
            Effect::SaveSet("Mine".into())
        );
    }
}
