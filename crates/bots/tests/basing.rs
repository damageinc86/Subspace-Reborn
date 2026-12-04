//! Trench Wars basing bots on the Trench Wars map and settings.

use bots::basing;
use bots::brain::{Brain, MapCache};
use bots::lineup::BringIn;
use bots::runner::Runner;
use bots::set::builtin_sets;
use bots::skill::Skill;
use bots::tree::{Blackboard, Ctx, Node, Status};
use sim::cfg::Cfg;
use sim::map::TileMap;
use sim::rng::VieRng;
use sim::settings::{ArenaSettings, ShipKind, ShipSettings};
use sim::ship::Input;
use sim::world::{Event, World};
use sim::UNITS_PER_TILE;

const TRENCH_CONF: &str = include_str!("../../../assets/ships/trench.conf");
const TRENCH_LVL: &[u8] = include_bytes!("../../../assets/maps/trench.lvl");
/// The flags' middle tile on the Trench Wars map.
const FLAG: (i64, i64) = (512, 269);

fn with_map(map: TileMap) -> World {
    let cfg = Cfg::parse(TRENCH_CONF);
    let mut w = World::new(map);
    w.arena = ArenaSettings::from_cfg(&cfg);
    // As the game loads a zone (the Nightwasp takes the Spider's section).
    w.ships = ShipSettings::all_from_cfg(&cfg);
    w
}

fn trench() -> World {
    with_map(TileMap::from_lvl(TRENCH_LVL).unwrap())
}

/// Tile `(x, y)` in position units (the tile's corner).
fn at(x: i64, y: i64) -> (i64, i64) {
    (x * UNITS_PER_TILE, y * UNITS_PER_TILE)
}

/// Add a ship and put it, still, at tile `(x, y)`.
fn place(w: &mut World, kind: ShipKind, freq: u16, x: i64, y: i64) -> u16 {
    let id = w.add_player(kind, freq);
    w.step(&vec![Input::NONE; w.players.len()]);
    put(w, id, x, y);
    id
}

fn put(w: &mut World, id: u16, x: i64, y: i64) {
    let s = &mut w.players[id as usize].ship;
    (s.x, s.y) = at(x, y);
    (s.vx, s.vy) = (0, 0);
}

/// Run one bot's tree for `ticks` ticks, everyone else idle (or with
/// `others` inputs). Calls `each` after every step.
fn run(
    w: &mut World,
    bot: u16,
    tree: Node,
    ticks: u32,
    mut each: impl FnMut(&World, &Input) -> bool,
) -> bool {
    let mut brain = Brain::with_tree(tree, Skill::Hard, 7);
    let mut cache = MapCache::new();
    for _ in 0..ticks {
        cache.searches = 0;
        let i = brain.think(w, bot, &mut cache);
        let mut inputs = vec![Input::NONE; w.players.len()];
        inputs[bot as usize] = i;
        w.step(&inputs);
        if each(w, &i) {
            return true;
        }
    }
    false
}

/// Run a node once for `me` with a fresh memory, target `target`.
fn once(
    w: &World,
    me: u16,
    target: Option<u16>,
    node: fn(&mut Ctx) -> Status,
) -> (Status, Blackboard) {
    let mut bb = Blackboard {
        target,
        target_seen_tick: w.tick,
        ..Blackboard::default()
    };
    let mut rng = VieRng::new(3);
    let mut cache = MapCache::new();
    let mut c = Ctx {
        world: w,
        me,
        bb: &mut bb,
        rng: &mut rng,
        skill: Skill::Hard,
        cache: &mut cache,
    };
    let s = node(&mut c);
    (s, bb)
}

/// An enemy Javelin at `from` that fires one bomb straight down at once.
fn bomb_from_above(w: &mut World, from: (i64, i64)) -> u16 {
    let jav = place(w, ShipKind::Javelin, 1, from.0, from.1);
    let s = &mut w.players[jav as usize].ship;
    s.rotation = 20_000; // facing down
    s.energy = s.max_energy;
    s.bombs = 1;
    let mut inputs = vec![Input::NONE; w.players.len()];
    inputs[jav as usize] = Input {
        bomb: true,
        ..Input::NONE
    };
    w.step(&inputs);
    assert!(
        w.weapons.list.iter().any(|x| x.kind.bomb().is_some()),
        "the bomb is on its way"
    );
    let s = &mut w.players[jav as usize].ship;
    s.energy = s.max_energy;
    jav
}

#[test]
fn base_spider_dodges_and_finishes_low_energy_rusher() {
    // A bomb coming at a Spider in the flag room: it dodges.
    let mut w = trench();
    let spider = place(&mut w, ShipKind::Spider, 0, FLAG.0, FLAG.1 + 15);
    let jav = bomb_from_above(&mut w, (FLAG.0, FLAG.1 + 5));
    let (s, bb) = once(&w, spider, Some(jav), basing::spider_defence);
    assert_eq!(s, Status::Success, "dodges");
    let to = bb.wish.move_to.expect("moves");
    let here = at(FLAG.0, FLAG.1 + 15);
    assert!(
        (to.0 - here.0).abs() >= 2 * UNITS_PER_TILE,
        "sideways off the line"
    );

    // The same bomb, but its owner is low on energy and close: no dodge,
    // the Spider goes for the kill.
    w.players[jav as usize].ship.energy = 300 * 1000;
    let (s, _) = once(&w, spider, Some(jav), basing::spider_defence);
    assert_eq!(s, Status::Failure, "doesn't dodge a weak rusher");

    // And it finishes a weak enemy in the flag room.
    let mut w = trench();
    let spider = place(&mut w, ShipKind::Spider, 0, FLAG.0 - 4, FLAG.1 + 5);
    let foe = place(&mut w, ShipKind::Terrier, 1, FLAG.0 + 4, FLAG.1 + 5);
    w.players[foe as usize].ship.energy = 300 * 1000;
    // The flags are already ours, so there's nothing to claim first.
    for f in &mut w.flag_game.flags {
        if let sim::flaggame::FlagState::OnMap { owner, .. } = f {
            *owner = Some(0);
        }
    }
    assert_eq!(w.flag_game.flags.len(), 3, "turf flags are up");
    let killed = run(&mut w, spider, basing::spider(), 1000, |w, _| {
        w.events
            .iter()
            .any(|e| matches!(e, Event::Killed { player, .. } if *player == foe))
    });
    assert!(killed, "the weak Terrier dies");
}

#[test]
fn base_shark_repels_incoming_bomb() {
    let mut w = trench();
    let shark = place(&mut w, ShipKind::Shark, 0, FLAG.0, FLAG.1 + 15);
    bomb_from_above(&mut w, (FLAG.0, FLAG.1 + 5));
    let repelled = run(&mut w, shark, basing::shark(), 100, |_, i| i.repel);
    assert!(repelled, "repel pressed");
}

#[test]
fn base_shark_mines_entrance_and_flags_not_near_own_terrier() {
    // Alone in the flag room: mines go on the flags.
    let mut w = trench();
    let shark = place(&mut w, ShipKind::Shark, 0, FLAG.0, FLAG.1 + 12);
    let flag = at(FLAG.0, FLAG.1);
    let mined = run(&mut w, shark, basing::shark(), 1500, |w, _| {
        w.weapons.list.iter().any(|m| {
            m.kind.bomb().is_some_and(|b| b.mine)
                && m.frequency == 0
                && (m.x - flag.0).abs() <= 4 * UNITS_PER_TILE
                && (m.y - flag.1).abs() <= 4 * UNITS_PER_TILE
        })
    });
    assert!(mined, "a mine on the flags");

    // An enemy 5 tiles off, but our Terrier is beside us: no mine, no bomb.
    let mut w = trench();
    let shark = place(&mut w, ShipKind::Shark, 0, FLAG.0, FLAG.1 + 8);
    place(&mut w, ShipKind::Terrier, 0, FLAG.0 + 1, FLAG.1 + 6);
    place(&mut w, ShipKind::Spider, 1, FLAG.0 + 5, FLAG.1 + 6);
    let fired = run(&mut w, shark, basing::shark(), 300, |_, i| i.mine || i.bomb);
    assert!(!fired, "holds fire beside its Terrier");
}

#[test]
fn base_terrier_moves_to_safest_partition() {
    // The Terrier in the north-east quarter with two enemies; one enemy
    // south-east, nobody north-west: it goes north-west.
    let mut w = trench();
    let terrier = place(&mut w, ShipKind::Terrier, 0, FLAG.0 + 8, FLAG.1 - 2);
    place(&mut w, ShipKind::Spider, 1, FLAG.0 + 10, FLAG.1 - 3);
    place(&mut w, ShipKind::Spider, 1, FLAG.0 + 12, FLAG.1 - 1);
    place(&mut w, ShipKind::Spider, 1, FLAG.0 + 10, FLAG.1 + 6);
    let (s, bb) = once(&w, terrier, None, basing::move_to_safe_quarter);
    assert_eq!(s, Status::Success);
    assert_eq!(bb.goal, Some(at(FLAG.0 - 15, FLAG.1 - 5)));
    let moved = run(&mut w, terrier, basing::terrier(), 1500, |w, _| {
        let p = &w.players[terrier as usize].ship;
        p.x < at(FLAG.0, 0).0 && p.y <= at(0, FLAG.1).1
    });
    assert!(moved, "reaches the north-west quarter");
}

#[test]
fn base_javelin_predicts_bounce_explosion() {
    // A box room: the enemy sits near the left wall, the Javelin faces
    // the right wall. Its bomb bounces back across into the enemy.
    let mut map = TileMap::empty();
    for y in 490..540 {
        map.set(520, y, 1);
        map.set(500, y, 1);
    }
    let mut w = with_map(map);
    let jav = place(&mut w, ShipKind::Javelin, 0, 512, 515);
    let foe = place(&mut w, ShipKind::Spider, 1, 503, 515);
    let s = &mut w.players[jav as usize].ship;
    s.rotation = 10_000; // facing right, away from the enemy
    s.energy = s.max_energy;
    s.bombs = 1;
    let (hit, _) = once(&w, jav, Some(foe), basing::bomb_hits_target);
    assert_eq!(hit, Status::Success, "the bounce lands on the enemy");
    // Facing up, the bomb flies off into open space.
    w.players[jav as usize].ship.rotation = 0;
    let (miss, _) = once(&w, jav, Some(foe), basing::bomb_hits_target);
    assert_eq!(miss, Status::Failure);
}

fn tw_runner(seed: i32) -> Runner {
    let set = builtin_sets()
        .into_iter()
        .find(|s| s.name == "TW base (16)")
        .unwrap();
    let mut r = Runner::new(seed);
    r.lineup.load(&set);
    r.lineup.dispersal.bring_in = BringIn::AllAtOnce;
    r.lineup.deploy_all = true;
    r
}

fn tick(w: &mut World, r: &mut Runner) {
    r.manage(w, &[]);
    let mut inputs = vec![Input::NONE; w.players.len()];
    for (id, i) in r.inputs(w) {
        inputs[id as usize] = i;
    }
    w.step(&inputs);
}

#[test]
fn basing_bots_reach_flag_room() {
    let mut w = trench();
    let mut r = tw_runner(5);
    let room = bots::sector::flag_room(&w.map).unwrap();
    let in_room = |w: &World, team: u16| {
        w.players.iter().any(|p| {
            p.frequency == team
                && p.in_game
                && !p.is_dead()
                && room.contains(p.ship.x / UNITS_PER_TILE, p.ship.y / UNITS_PER_TILE)
        })
    };
    for t in 0..6000 {
        tick(&mut w, &mut r);
        if in_room(&w, 0) && in_room(&w, 1) {
            println!("both teams in the flag room after {} s", t / 100);
            return;
        }
    }
    panic!(
        "after 60 s: team 0 in room {}, team 1 in room {}",
        in_room(&w, 0),
        in_room(&w, 1)
    );
}

#[test]
#[ignore = "timing: run with --release -- --ignored"]
fn bots_stay_within_cpu_budget() {
    let mut w = trench();
    let mut r = tw_runner(9);
    for _ in 0..200 {
        tick(&mut w, &mut r);
    }
    let mut spent = std::time::Duration::ZERO;
    for _ in 0..1000 {
        let start = std::time::Instant::now();
        r.manage(&mut w, &[]);
        let inputs = r.inputs(&w);
        spent += start.elapsed();
        let mut all = vec![Input::NONE; w.players.len()];
        for (id, i) in inputs {
            all[id as usize] = i;
        }
        w.step(&all);
    }
    let per_tick = spent / 1000;
    println!("16 basing bots: {per_tick:?} per tick");
    assert!(
        per_tick.as_micros() < 2000,
        "{per_tick:?} per tick is over the 2 ms budget"
    );
}

#[test]
fn lone_bot_of_every_ship_reaches_flag_room_from_either_start() {
    // Nobody to push it out of a narrow gap: it must get through itself.
    let room = bots::sector::flag_room(&TileMap::from_lvl(TRENCH_LVL).unwrap()).unwrap();
    let mut slow = Vec::new();
    for kind in [
        ShipKind::Spider,
        ShipKind::Shark,
        ShipKind::Terrier,
        ShipKind::Javelin,
    ] {
        for team in [0u16, 1] {
            let mut w = trench();
            let bot = w.add_player(kind, team);
            let reached = run(
                &mut w,
                bot,
                bots::tree::leaf(bots::nodes::go_to_flag_room),
                12_000,
                |w, _| {
                    let s = &w.players[bot as usize].ship;
                    room.contains(s.x / UNITS_PER_TILE, s.y / UNITS_PER_TILE)
                },
            );
            if !reached {
                let s = &w.players[bot as usize].ship;
                slow.push((kind, team, s.x / UNITS_PER_TILE, s.y / UNITS_PER_TILE));
            }
        }
    }
    assert!(slow.is_empty(), "not in the room after 120 s: {slow:?}");
}

#[test]
fn backing_off_a_teammate_does_not_reverse_the_route() {
    // A teammate right beside us: avoid_team wants us away from it, but
    // the route to the flag room that follows must fly forward.
    let mut w = trench();
    let me = w.add_player(ShipKind::Spider, 0);
    w.step(&[Input::NONE]);
    let (x, y) = {
        let s = &w.players[me as usize].ship;
        (s.x / UNITS_PER_TILE, s.y / UNITS_PER_TILE)
    };
    place(&mut w, ShipKind::Spider, 0, x + 1, y);
    put(&mut w, me, x, y);
    let mut bb = Blackboard::default();
    let mut rng = VieRng::new(3);
    let mut cache = MapCache::new();
    let mut c = Ctx {
        world: &w,
        me,
        bb: &mut bb,
        rng: &mut rng,
        skill: Skill::Hard,
        cache: &mut cache,
    };
    assert_eq!(basing::avoid_team(&mut c), Status::Success);
    assert!(c.bb.wish.away);
    assert_ne!(bots::nodes::go_to_flag_room(&mut c), Status::Failure);
    assert!(!c.bb.wish.away, "flies the route forward");
}

/// Diagnostics: seconds each lone ship takes to reach the flag room, wall
/// bounces and ticks spent nearly still on the way.
/// `cargo test --release -p bots --test basing flight_report -- --ignored --nocapture`
#[test]
#[ignore = "report: run with --release -- --ignored --nocapture"]
fn flight_report() {
    let room = bots::sector::flag_room(&TileMap::from_lvl(TRENCH_LVL).unwrap()).unwrap();
    for kind in [
        ShipKind::Spider,
        ShipKind::Shark,
        ShipKind::Terrier,
        ShipKind::Javelin,
    ] {
        for team in [0u16, 1] {
            let mut w = trench();
            let bot = w.add_player(kind, team);
            let (mut bounces, mut still, mut ticks) = (0, 0, 0);
            let reached = run(
                &mut w,
                bot,
                bots::tree::leaf(bots::nodes::go_to_flag_room),
                12_000,
                |w, _| {
                    let s = &w.players[bot as usize].ship;
                    ticks += 1;
                    bounces += s.bounced as u32;
                    // Under 1 tile per second.
                    still += (s.vx.abs().max(s.vy.abs()) < 160) as u32;
                    room.contains(s.x / UNITS_PER_TILE, s.y / UNITS_PER_TILE)
                },
            );
            println!(
                "{kind:?} team {team}: {} in {:.1} s, {bounces} bounces, {:.1} s nearly still",
                if reached { "reached" } else { "NOT reached" },
                ticks as f32 / 100.0,
                still as f32 / 100.0
            );
        }
    }
}

/// Diagnostics: in the 16-bot lineup, each spell a bot spends nearly still
/// (under 1 tile/s) for over a second outside the flag room, with what it
/// was doing.
#[test]
#[ignore = "report: run with --release -- --ignored --nocapture"]
fn stall_report() {
    let mut w = trench();
    let mut r = tw_runner(5);
    let room = bots::sector::flag_room(&w.map).unwrap();
    let mut still: std::collections::HashMap<u16, u32> = Default::default();
    let mut total = 0u32;
    for t in 0..9000u32 {
        tick(&mut w, &mut r);
        for p in w
            .players
            .iter()
            .filter(|p| p.in_game && !p.is_dead() && !p.left)
        {
            let s = &p.ship;
            let (tx, ty) = (s.x / UNITS_PER_TILE, s.y / UNITS_PER_TILE);
            let slow = s.vx.abs().max(s.vy.abs()) < 160 && p.attached_to.is_none();
            let n = still.entry(p.id).or_default();
            if slow && !room.contains(tx, ty) {
                *n += 1;
                if *n == 100 {
                    total += 1;
                }
                if *n == 100 || (*n).is_multiple_of(500) {
                    let b = r.brain(p.id).unwrap();
                    let z = b.zero.as_ref().unwrap();
                    println!(
                        "t={:>5.1}s id {:>2} {:?} f{} at ({tx},{ty}) still {:.0}s path {} force {:?} keys {:?}",
                        t as f32 / 100.0, p.id, p.kind, p.frequency, *n as f32 / 100.0,
                        z.bot.mover.path.points.len(), z.bot.steering.force, z.bot.input
                    );
                }
            } else {
                *n = 0;
            }
        }
    }
    println!("{total} spells of over 1 s nearly still outside the flag room in 90 s");
}

/// Diagnostics: what 16 basing bots do in 3 minutes.
#[test]
#[ignore = "report: run with --release -- --ignored --nocapture"]
fn game_report() {
    use sim::world::Event;
    let mut w = trench();
    let mut r = tw_runner(5);
    let room = bots::sector::flag_room(&w.map).unwrap();
    let (mut kills, mut claims, mut attaches, mut repels) = (0, 0, 0, 0);
    let mut fired: std::collections::BTreeMap<String, u32> = Default::default();
    let mut in_room = [0u64; 2];
    for _ in 0..18000 {
        tick(&mut w, &mut r);
        for e in &w.events {
            match e {
                Event::Killed { .. } => kills += 1,
                Event::FlagClaimed { .. } => claims += 1,
                Event::Attached { .. } => attaches += 1,
                Event::Repelled { .. } => repels += 1,
                Event::Fired { player, kind } => {
                    let k = format!(
                        "{:?} {}",
                        w.players[*player as usize].kind,
                        match kind {
                            sim::weapon::WeaponKind::Bomb(b)
                            | sim::weapon::WeaponKind::ProximityBomb(b)
                                if b.mine =>
                                "mine",
                            sim::weapon::WeaponKind::Bomb(_)
                            | sim::weapon::WeaponKind::ProximityBomb(_) => "bomb",
                            sim::weapon::WeaponKind::Burst { .. } => "burst",
                            sim::weapon::WeaponKind::Repel => "repel",
                            _ => "bullet",
                        }
                    );
                    *fired.entry(k).or_default() += 1;
                }
                _ => {}
            }
        }
        for p in w.players.iter().filter(|p| p.in_game && !p.is_dead()) {
            if room.contains(p.ship.x / UNITS_PER_TILE, p.ship.y / UNITS_PER_TILE) {
                in_room[p.frequency as usize % 2] += 1;
            }
        }
    }
    println!("kills {kills}, flag claims {claims}, attaches {attaches}, repel pushes {repels}");
    println!(
        "average bots in the flag room: team 0 {:.1}, team 1 {:.1}",
        in_room[0] as f32 / 18000.0,
        in_room[1] as f32 / 18000.0
    );
    for (k, v) in fired {
        println!("  {k}: {v}");
    }
}

#[test]
fn zero_commands_by_private_message() {
    use bots::brain::Reply;
    use bots::zero::commands::{ChatType, DEFAULT_SECURITY_LEVEL, OPERATOR_LEVEL};
    let mut w = trench();
    let mut r = tw_runner(5);
    for _ in 0..200 {
        tick(&mut w, &mut r);
    }
    let bot = w
        .players
        .iter()
        .find(|p| p.kind == ShipKind::Spider)
        .unwrap()
        .id;
    let texts = |v: Vec<(u16, Reply)>| -> Vec<String> {
        v.into_iter()
            .map(|(_, r)| match r {
                Reply::Private { text, .. } | Reply::Public(text) => text,
            })
            .collect()
    };
    // A player (level 0) can't change behaviours; nothing happens.
    let out = r.hear(
        &w,
        None,
        "Joe",
        DEFAULT_SECURITY_LEVEL,
        ChatType::Private,
        Some(bot),
        "!behavior solo",
    );
    assert!(out.is_empty());
    // (Even asking which needs level 1 in zero.)
    assert!(r
        .hear(
            &w,
            None,
            "Joe",
            DEFAULT_SECURITY_LEVEL,
            ChatType::Private,
            Some(bot),
            "!behavior"
        )
        .is_empty());
    let out = texts(r.hear(
        &w,
        None,
        "You",
        OPERATOR_LEVEL,
        ChatType::Private,
        Some(bot),
        "!behavior",
    ));
    assert_eq!(out, vec!["Current: basing".to_string()]);
    let out = texts(r.hear(
        &w,
        None,
        "Joe",
        DEFAULT_SECURITY_LEVEL,
        ChatType::Private,
        Some(bot),
        "!behaviors",
    ));
    assert_eq!(
        out,
        vec![
            "Current: basing".to_string(),
            "none, basing, solo, turret, team".to_string()
        ]
    );
    // Zone Admin: solo.
    let out = texts(r.hear(
        &w,
        None,
        "You",
        OPERATOR_LEVEL,
        ChatType::Private,
        Some(bot),
        "!b solo",
    ));
    assert_eq!(out, vec!["Behavior set to 'solo'.".to_string()]);
    for _ in 0..1500 {
        tick(&mut w, &mut r);
    }
    // Owner (2026-12-03): solo keeps the lineup's ship and frequency
    // (zero's solo would take a Warbird and its own frequency), and gets
    // off a carrier it was riding.
    let p = &w.players[bot as usize];
    assert_eq!(p.kind, ShipKind::Spider, "solo keeps the menu's ship");
    let lineup_freq = r
        .lineup
        .bots
        .iter()
        .find_map(|b| match b.state {
            bots::lineup::State::InPlay { id, freq, .. } if id == bot => Some(freq),
            _ => None,
        })
        .unwrap();
    assert_eq!(p.frequency, lineup_freq, "solo keeps the menu's frequency");
    assert_eq!(p.attached_to, None, "solo rides no carrier");
    // !setfreq.
    let out = r.hear(
        &w,
        None,
        "You",
        OPERATOR_LEVEL,
        ChatType::Private,
        Some(bot),
        "!setfreq 5",
    );
    assert!(out.is_empty());
    tick(&mut w, &mut r);
    assert_eq!(w.players[bot as usize].frequency, 5);
    // Bad usage gets zero's message.
    let out = texts(r.hear(
        &w,
        None,
        "You",
        OPERATOR_LEVEL,
        ChatType::Private,
        Some(bot),
        "!sf",
    ));
    assert_eq!(out, vec!["Usage: !setfreq [freq]".to_string()]);
    // A private message reaches only that bot.
    let out = r.hear(
        &w,
        None,
        "You",
        OPERATOR_LEVEL,
        ChatType::Private,
        Some(bot),
        "!info",
    );
    assert_eq!(out.len(), 2);
    assert!(out.iter().all(|(id, _)| *id == bot));
}

#[test]
fn every_zero_behaviour_runs() {
    use bots::zero::commands::{ChatType, OPERATOR_LEVEL};
    for b in ["turret", "team", "solo", "none", "basing"] {
        let mut w = trench();
        let mut r = tw_runner(7);
        for _ in 0..100 {
            tick(&mut w, &mut r);
        }
        // A public command: every zero bot hears it.
        let out = r.hear(
            &w,
            None,
            "You",
            OPERATOR_LEVEL,
            ChatType::Public,
            None,
            &format!("!behavior {b}"),
        );
        assert_eq!(out.len(), 16, "{b}: every bot answers");
        let (mut attached, mut kills) = (0, 0);
        for _ in 0..3000 {
            tick(&mut w, &mut r);
            attached += w.players.iter().filter(|p| p.attached_to.is_some()).count();
            kills += w
                .events
                .iter()
                .filter(|e| matches!(e, sim::world::Event::Killed { .. }))
                .count();
        }
        println!("{b}: ticks attached {attached}, kills {kills}");
    }
}

/// A runner whose lineup is `bots` (name, ship, freq, behaviour), all
/// brought in at once.
fn lineup_runner(seed: i32, bots: &[(&str, ShipKind, u16, bots::behaviours::Behaviour)]) -> Runner {
    use bots::set::{BotSpec, Freq};
    let mut r = Runner::new(seed);
    for &(name, ship, freq, behaviour) in bots {
        r.lineup.add(BotSpec {
            name: name.into(),
            ship,
            freq: Freq::Fixed(freq),
            skill: Skill::Hard,
            behaviour,
        });
    }
    r.lineup.dispersal.bring_in = BringIn::AllAtOnce;
    r.lineup.deploy_all = true;
    r
}

fn current_behaviour(w: &World, r: &mut Runner, bot: u16) -> String {
    use bots::brain::Reply;
    use bots::zero::commands::{ChatType, OPERATOR_LEVEL};
    match r
        .hear(
            w,
            None,
            "You",
            OPERATOR_LEVEL,
            ChatType::Private,
            Some(bot),
            "!behavior",
        )
        .pop()
    {
        Some((_, Reply::Private { text, .. })) => text,
        other => panic!("no answer: {other:?}"),
    }
}

/// Owner (2026-12-03): a zero solo bot keeps the ship and frequency the
/// menu gives it (zero's solo would take a Warbird and hop to a private
/// frequency when it shares one).
#[test]
fn menu_solo_keeps_its_ship_and_freq() {
    use bots::behaviours::Behaviour::ZeroSolo;
    let mut w = trench();
    let mut r = lineup_runner(
        3,
        &[
            ("Solo A", ShipKind::Shark, 5, ZeroSolo),
            ("Solo B", ShipKind::Lancaster, 5, ZeroSolo),
            ("Solo C", ShipKind::Javelin, 6, ZeroSolo),
        ],
    );
    for _ in 0..3000 {
        tick(&mut w, &mut r);
    }
    let want = [
        (ShipKind::Shark, 5),
        (ShipKind::Lancaster, 5),
        (ShipKind::Javelin, 6),
    ];
    for (i, (kind, freq)) in want.into_iter().enumerate() {
        let bots::lineup::State::InPlay { id, .. } = r.lineup.bots[i].state else {
            panic!("bot {i} is in play");
        };
        let p = &w.players[id as usize];
        assert_eq!((p.kind, p.frequency), (kind, freq), "bot {i}");
        assert_eq!(current_behaviour(&w, &mut r, id), "Current: solo");
    }
}

/// Owner (2026-12-03): zero's bomber turrets (Javelin, Leviathan, Shark)
/// never fought; now they fire bullets and bombs while riding a Terrier.
#[test]
fn bomber_turrets_fire_bullets_and_bombs_while_attached() {
    use bots::behaviours::Behaviour::{ZeroSolo, ZeroTurret};
    let mut w = trench();
    let mut r = lineup_runner(
        11,
        &[
            ("Carrier", ShipKind::Terrier, 0, ZeroTurret),
            ("Jav", ShipKind::Javelin, 0, ZeroTurret),
            ("Levi", ShipKind::Leviathan, 0, ZeroTurret),
            ("Shark", ShipKind::Shark, 0, ZeroTurret),
            ("Enemy 1", ShipKind::Warbird, 1, ZeroSolo),
            ("Enemy 2", ShipKind::Spider, 1, ZeroSolo),
        ],
    );
    let (mut bullets, mut bombs, mut attached) = (0, 0, 0);
    for _ in 0..9000 {
        r.manage(&mut w, &[]);
        let mut inputs = vec![Input::NONE; w.players.len()];
        for (id, i) in r.inputs(&w) {
            inputs[id as usize] = i;
            let p = &w.players[id as usize];
            let bomber = matches!(
                p.kind,
                ShipKind::Javelin | ShipKind::Leviathan | ShipKind::Shark
            );
            if bomber && p.attached_to.is_some() {
                attached += 1;
                bullets += i.bullet as u32;
                bombs += i.bomb as u32;
            }
        }
        w.step(&inputs);
    }
    for i in 0..4 {
        let bots::lineup::State::InPlay { id, .. } = r.lineup.bots[i].state else {
            panic!("turret {i} is in play");
        };
        assert_eq!(current_behaviour(&w, &mut r, id), "Current: turret");
    }
    println!("attached ticks {attached}, bullets {bullets}, bombs {bombs}");
    assert!(attached > 0, "the bombers ride the Terrier");
    assert!(bullets > 0, "they fire bullets");
    assert!(bombs > 0, "they fire bombs");
}

/// Owner (2026-12-03): the Nightwasp is ship 9 for bots too. `!setship 9`
/// makes a bot a Nightwasp; `!setship S` sends it to spectate (zero's 9
/// meant spectator); a ship number brings it back.
#[test]
fn setship_9_is_the_nightwasp_and_s_spectates() {
    use bots::behaviours::Behaviour::{ZeroSolo, ZeroTurret};
    use bots::brain::Reply;
    use bots::zero::commands::{ChatType, OPERATOR_LEVEL};
    let mut w = trench();
    let mut r = lineup_runner(
        9,
        &[
            ("Wasp", ShipKind::Nightwasp, 4, ZeroSolo),
            ("Carrier", ShipKind::Terrier, 5, ZeroTurret),
            ("Rider", ShipKind::Nightwasp, 5, ZeroTurret),
            ("Foe", ShipKind::Warbird, 6, ZeroSolo),
        ],
    );
    for _ in 0..1500 {
        tick(&mut w, &mut r);
    }
    let id = |r: &Runner, i: usize| match r.lineup.bots[i].state {
        bots::lineup::State::InPlay { id, .. } => id,
        _ => panic!("bot {i} in play"),
    };
    // A Nightwasp solo bot flies (zero's solo tree), a Nightwasp turret
    // rides its Terrier.
    let wasp = id(&r, 0);
    assert_eq!(w.players[wasp as usize].kind, ShipKind::Nightwasp);
    let start = (
        w.players[wasp as usize].ship.x,
        w.players[wasp as usize].ship.y,
    );
    for _ in 0..500 {
        tick(&mut w, &mut r);
    }
    let p = &w.players[wasp as usize];
    assert_ne!((p.ship.x, p.ship.y), start, "the Nightwasp moves");
    assert_eq!(
        w.players[id(&r, 2) as usize].attached_to,
        Some(id(&r, 1)),
        "the Nightwasp rider rides"
    );
    let say = |w: &World, r: &mut Runner, bot: u16, text: &str| -> Vec<String> {
        r.hear(
            w,
            None,
            "You",
            OPERATOR_LEVEL,
            ChatType::Private,
            Some(bot),
            text,
        )
        .into_iter()
        .map(|(_, reply)| match reply {
            Reply::Private { text, .. } | Reply::Public(text) => text,
        })
        .collect()
    };
    // !setship 9 on a Warbird: a Nightwasp.
    let foe = id(&r, 3);
    assert!(say(&w, &mut r, foe, "!setship 9").is_empty());
    for _ in 0..400 {
        tick(&mut w, &mut r);
    }
    assert_eq!(w.players[foe as usize].kind, ShipKind::Nightwasp);
    assert!(!w.players[foe as usize].spectating);
    // !setship S: spectating.
    assert!(say(&w, &mut r, foe, "!setship S").is_empty());
    for _ in 0..400 {
        tick(&mut w, &mut r);
    }
    assert!(w.players[foe as usize].spectating, "spectating");
    assert_eq!(
        w.players[foe as usize].frequency, w.arena.spectator_frequency,
        "on the spectator freq (trench.conf: 9999)"
    );
    // Back in a ship.
    assert!(say(&w, &mut r, foe, "!setship 1").is_empty());
    for _ in 0..400 {
        tick(&mut w, &mut r);
    }
    let p = &w.players[foe as usize];
    assert!(!p.spectating && p.in_game, "playing again");
    assert_eq!(p.kind, ShipKind::Warbird);
    assert_eq!(p.frequency, 6, "back on its menu freq");
    // The usage names S.
    assert_eq!(
        say(&w, &mut r, foe, "!setship x"),
        vec!["Usage: !setship [shipNum 1-9|S|previous]".to_string()]
    );
}
