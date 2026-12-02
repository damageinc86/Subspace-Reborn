//! Trench Wars basing: Spider, Shark, Terrier and Javelin trees after
//! plushmonkey's zero (`zones/trenchwars/basing/*`, MIT), built from this
//! crate's nodes plus the base-specific ones below.
//!
//! Where zero's nodes have no counterpart here, the closest existing node
//! stands in (see `docs/DESIGN.md`, "Trench Wars bots").

use crate::nodes::*;
use crate::tree::{leaf, not, ok as succeed, par, sel, seq, Ctx, Node, Status, Timer};
use sim::flaggame::FlagState;
use sim::settings::ShipKind;
use sim::weapon::{project_bomb, WeaponKind};
use sim::{UNITS_PER_PIXEL, UNITS_PER_TILE};
use Status::{Failure, Running, Success};

/// zero `CreateBaseAttachTree`: attach only this far (tiles) from the flags.
const NEAR_FLAG_ROOM_TILES: i64 = 50;
/// Ticks between attaching and detaching.
const ATTACH_COOLDOWN: u32 = 100;
/// An enemy below this energy (points) is rushed, not dodged.
const LOW_ENERGY_POINTS: u64 = 450;
/// ...when within this many tiles.
const RUSH_NEAR_TILES: i64 = 20;
const SPIDER_LEASH_TILES: i64 = 30;
const JAV_LEASH_TILES: i64 = 35;
const AVOID_TEAM_TILES: i64 = 2;

// ------------------------------------------------------------- the trees

/// zero `CreateSpiderBasingTree` (also its Warbird, Weasel and Lancaster).
pub fn spider() -> Node {
    sel(vec![
        travel(spider_offensive, claim_flag),
        seq(vec![
            leaf(pick_nearest_enemy),
            sel(vec![
                leaf(spider_defence),
                fight_in_flag_room(spider_offensive),
            ]),
        ]),
    ])
}

/// zero `CreateSharkBasingTree`.
pub fn shark() -> Node {
    sel(vec![
        leaf(shark_defence),
        // No enemies above us near the base: lay mines unless an enemy is
        // already in the flag room.
        seq(vec![
            not(leaf(enemies_above)),
            leaf(near_flag_room),
            succeed(leaf(pick_nearest_enemy)),
            not(leaf(target_in_flag_room)),
            leaf(mine_area),
        ]),
        seq(vec![
            succeed(seq(vec![
                not(leaf(in_flag_room)),
                leaf(afterburner_threshold),
            ])),
            sel(vec![
                leaf(base_attach),
                seq(vec![not(leaf(in_flag_room)), leaf(go_to_flag_room)]),
            ]),
        ]),
        seq(vec![
            leaf(pick_nearest_enemy),
            sel(vec![
                leaf(shark_defence),
                fight_in_flag_room(shark_offensive),
                leaf(mine_area),
            ]),
        ]),
    ])
}

/// zero `CreateTerrierBasingTree`, shortened: dodge or portal out, wait
/// below the entrance while the room is the enemy's, then hold the safest
/// quarter of the room and shoot what comes close.
pub fn terrier() -> Node {
    sel(vec![
        leaf(terrier_defence),
        seq(vec![
            not(leaf(in_flag_room)),
            succeed(leaf(afterburner_threshold)),
            sel(vec![leaf(wait_below_entrance), leaf(go_to_flag_room)]),
        ]),
        // In the flag room.
        seq(vec![
            succeed(leaf(lay_portal)),
            succeed(seq(vec![
                leaf(pick_nearest_enemy),
                leaf(target_near_10),
                leaf(compute_aim),
                par(vec![
                    leaf(face_aim),
                    succeed(seq(vec![
                        leaf(near_wall),
                        leaf(target_near_10),
                        leaf(use_burst),
                    ])),
                    succeed(leaf(fire_bomb_if_hits)),
                    succeed(seq(vec![leaf(energy_above_30), leaf(fire_bullet_if_hits)])),
                ]),
            ])),
            sel(vec![leaf(move_to_safe_quarter), leaf(hold_in_room)]),
        ]),
    ])
}

/// zero `CreateJavelinBasingTree` (also its Leviathan).
pub fn javelin() -> Node {
    sel(vec![
        travel(jav_offensive, claim_near_flag),
        seq(vec![
            leaf(pick_nearest_enemy),
            sel(vec![
                leaf(spider_defence),
                seq(vec![
                    leaf(target_in_flag_room),
                    succeed(leaf(stay_near_terrier)),
                    sel(vec![
                        seq(vec![leaf(target_in_line), leaf(jav_offensive)]),
                        leaf(path_to_target),
                    ]),
                ]),
            ]),
        ]),
    ])
}

/// zero `CreateFlagroomTravelBehavior` (Spider and Javelin): fight
/// enemies met in the base on the way, else ride a Terrier, fly to the
/// flag room, and claim a flag when we're the one nearest it.
fn travel(offensive: fn(&mut Ctx) -> Status, claim: fn(&mut Ctx) -> Status) -> Node {
    sel(vec![
        seq(vec![
            not(leaf(in_flag_room)),
            leaf(pick_nearest_enemy),
            leaf(target_in_base),
            succeed(leaf(detach_when_ready)),
            leaf(offensive),
        ]),
        seq(vec![
            succeed(seq(vec![
                not(leaf(in_flag_room)),
                leaf(afterburner_threshold),
            ])),
            sel(vec![
                leaf(base_attach),
                seq(vec![
                    not(leaf(in_flag_room)),
                    succeed(leaf(avoid_team)),
                    leaf(go_to_flag_room),
                ]),
                leaf(claim),
            ]),
        ]),
    ])
}

/// Go for an enemy in the flag room: fight it when in line, else path.
fn fight_in_flag_room(offensive: fn(&mut Ctx) -> Status) -> Node {
    seq(vec![
        leaf(target_in_flag_room),
        sel(vec![
            seq(vec![leaf(target_in_line), leaf(offensive)]),
            leaf(path_to_target),
        ]),
    ])
}

// ------------------------------------------------------------ flag room

fn ok(b: bool) -> Status {
    if b {
        Success
    } else {
        Failure
    }
}

fn flag_px(c: &mut Ctx) -> Option<(i64, i64)> {
    c.cache
        .flag_room(&c.world.map)
        .map(|r| (r.flag.0 * UNITS_PER_TILE, r.flag.1 * UNITS_PER_TILE))
}

fn room_contains(c: &mut Ctx, at: (i64, i64)) -> bool {
    let (tx, ty) = (at.0 / UNITS_PER_TILE, at.1 / UNITS_PER_TILE);
    c.cache
        .flag_room(&c.world.map)
        .is_some_and(|r| r.contains(tx, ty))
}

pub fn target_in_flag_room(c: &mut Ctx) -> Status {
    let Some(t) = target(c).map(pos) else {
        return Failure;
    };
    ok(room_contains(c, t))
}

/// Within 50 tiles of the flags.
pub fn near_flag_room(c: &mut Ctx) -> Status {
    let here = pos(me(c));
    match flag_px(c) {
        Some(f) => ok(dist2(here, f) <= tiles(NEAR_FLAG_ROOM_TILES)),
        None => Failure,
    }
}

/// zero `FindBaseEnemyNode`, near enough: the target is within 50 tiles
/// of the flags (in the base, not out in the open).
pub fn target_in_base(c: &mut Ctx) -> Status {
    let Some(t) = target(c).map(pos) else {
        return Failure;
    };
    match flag_px(c) {
        Some(f) => ok(dist2(t, f) <= tiles(NEAR_FLAG_ROOM_TILES)),
        None => Failure,
    }
}

/// Afterburner on the way while we have more than half our energy (zero
/// `AfterburnerThresholdNode`).
pub fn afterburner_threshold(c: &mut Ctx) -> Status {
    let s = &me(c).ship;
    if s.energy * 2 < s.max_energy {
        return Failure;
    }
    c.bb.wish.afterburner = true;
    Success
}

/// Back away from a teammate closer than 2 tiles.
pub fn avoid_team(c: &mut Ctx) -> Status {
    let p = me(c);
    let here = pos(p);
    let near = c
        .world
        .players
        .iter()
        .filter(|o| o.id != p.id && o.frequency == p.frequency && o.in_game && !o.left)
        .filter(|o| !o.is_dead() && o.attached_to.is_none() && p.attached_to.is_none())
        .map(pos)
        .filter(|&o| dist2(here, o) < tiles(AVOID_TEAM_TILES))
        .min_by_key(|&o| dist2(here, o));
    let Some(o) = near else { return Failure };
    // Right on top of each other (bots that came in together and did the
    // same since): part by id, the lower one left, the higher right.
    let o = if o == here {
        let lower = c
            .world
            .players
            .iter()
            .any(|q| q.id < p.id && q.frequency == p.frequency && pos(q) == here);
        (
            here.0
                + if lower {
                    -UNITS_PER_TILE
                } else {
                    UNITS_PER_TILE
                },
            here.1,
        )
    } else {
        o
    };
    c.bb.wish.move_to = Some(o);
    c.bb.wish.away = true;
    Success
}

// ---------------------------------------------------------------- attach

/// zero `BestAttachQueryNode`: the teammate with turret room nearest the
/// flags (and, if asked, nearer them than we are).
fn best_attach(c: &mut Ctx, closer_than_self: bool) -> Option<u16> {
    let flag = flag_px(c)?;
    let w = c.world;
    let p = me(c);
    let mine = dist2(pos(p), flag);
    w.players
        .iter()
        .filter(|o| o.id != p.id && o.frequency == p.frequency && o.in_game && !o.left)
        .filter(|o| !o.is_dead() && o.attached_to.is_none())
        .filter(|o| !closer_than_self || dist2(pos(o), flag) <= mine)
        .filter(|o| {
            let limit = w.ships[o.kind.index()].weapons.turret_limit as usize;
            limit > 0 && w.turrets_of(o.id).len() < limit
        })
        .min_by_key(|o| dist2(pos(o), flag))
        .map(|o| o.id)
}

/// zero `CreateBaseAttachTree`: far from the flags, ride a teammate who
/// is nearer them; a second later get off again.
pub fn base_attach(c: &mut Ctx) -> Status {
    let p = me(c);
    if p.attached_to.is_some() {
        return detach_when_ready(c);
    }
    if near_flag_room(c) != Failure || c.bb.timer(Timer::Attach) > 0 {
        return Failure;
    }
    let Some(carrier) = best_attach(c, true) else {
        return Failure;
    };
    let p = me(c);
    let ready =
        p.ship.energy >= p.ship.max_energy && p.ship.bounty >= settings(c, p).weapons.attach_bounty;
    if !ready {
        return Failure;
    }
    c.bb.wish.attach = Some(carrier);
    c.bb.set_timer(Timer::Attach, ATTACH_COOLDOWN);
    Success
}

/// Get off a Terrier once the attach cooldown is over.
pub fn detach_when_ready(c: &mut Ctx) -> Status {
    if me(c).attached_to.is_none() || c.bb.timer(Timer::Attach) > 0 {
        return Failure;
    }
    c.bb.set_timer(Timer::Attach, ATTACH_COOLDOWN);
    detach(c)
}

// ----------------------------------------------------------------- flags

/// zero `BestFlagClaimerNode`: are we the teammate nearest the flags?
fn best_claimer(c: &mut Ctx) -> bool {
    let Some(flag) = flag_px(c) else { return false };
    let p = me(c);
    let best = c
        .world
        .players
        .iter()
        .filter(|o| o.frequency == p.frequency && o.in_game && !o.left && !o.is_dead())
        // zero's Sharks and Terriers never go for the flags themselves, so
        // they can't be the one nearest (else nobody would claim).
        .filter(|o| !matches!(o.kind, ShipKind::Shark | ShipKind::Terrier))
        .min_by_key(|o| (dist2(pos(o), flag), o.id));
    best.is_some_and(|b| b.id == p.id)
}

/// The nearest flag on the map not already ours, in position units.
fn nearest_unclaimed_flag(c: &mut Ctx) -> Option<(i64, i64)> {
    let p = me(c);
    let here = pos(p);
    c.world
        .flag_game
        .flags
        .iter()
        .filter_map(|f| match *f {
            FlagState::OnMap { x, y, owner } if owner != Some(p.frequency) => Some((
                x * UNITS_PER_TILE + UNITS_PER_TILE / 2,
                y * UNITS_PER_TILE + UNITS_PER_TILE / 2,
            )),
            _ => None,
        })
        .min_by_key(|&f| dist2(here, f))
}

/// In the flag room and nearest of our team: go and touch a flag that
/// isn't ours, shooting the nearest enemy on the way.
pub fn claim_flag(c: &mut Ctx) -> Status {
    if in_flag_room(c) != Success || !best_claimer(c) {
        return Failure;
    }
    let Some(f) = nearest_unclaimed_flag(c) else {
        return Failure;
    };
    if pick_nearest_enemy(c) == Success && compute_aim(c) == Success {
        let _ = fire_bullet_if_hits(c);
    }
    c.bb.goal = Some(f);
    match path_to_goal(c) {
        Failure => {
            c.bb.wish.move_to = Some(f);
            Success
        }
        s => s,
    }
}

/// The Javelin's claim: only flags within 12 tiles.
pub fn claim_near_flag(c: &mut Ctx) -> Status {
    let here = pos(me(c));
    match nearest_unclaimed_flag(c) {
        Some(f) if dist2(here, f) <= tiles(12) => claim_flag(c),
        _ => Failure,
    }
}

// --------------------------------------------------------------- danger

/// Enemy weapons now within `search_tiles` that will pass within 4 tiles
/// of us: total damage and the one that comes closest (position, velocity).
fn incoming(c: &Ctx, search_tiles: i64) -> (u32, Option<(i64, i64, i64, i64)>) {
    let p = me(c);
    let (mx, my, mvx, mvy) = (p.ship.x, p.ship.y, p.ship.vx, p.ship.vy);
    let mut total: u32 = 0;
    let mut worst: Option<(i128, (i64, i64, i64, i64))> = None;
    for w in &c.world.weapons.list {
        if w.frequency == p.frequency || dist2((w.x, w.y), (mx, my)) > tiles(search_tiles) {
            continue;
        }
        let dmg = weapon_damage(c, &w.kind);
        if dmg == 0 {
            continue;
        }
        let horizon = w.remaining_ticks.min(200) as i128;
        let (rx, ry) = ((w.x - mx) as i128, (w.y - my) as i128);
        let (vx, vy) = ((w.vx - mvx) as i128, (w.vy - mvy) as i128);
        let vv = vx * vx + vy * vy;
        let t = if vv == 0 {
            0
        } else {
            (-(rx * vx + ry * vy)).clamp(0, horizon * vv) / vv
        };
        let (cx, cy) = (rx + vx * t, ry + vy * t);
        let d = cx * cx + cy * cy;
        if d <= tiles(4) {
            total = total.saturating_add(dmg);
            if worst.is_none_or(|b| d < b.0) {
                worst = Some((d, (w.x, w.y, w.vx - mvx, w.vy - mvy)));
            }
        }
    }
    (total, worst.map(|w| w.1))
}

/// zero `DodgeIncomingDamage`: when incoming damage is at least
/// `percent` of our energy, slide sideways off the worst weapon's line.
fn dodge(c: &mut Ctx, search_tiles: i64, percent: u64) -> Status {
    let (total, worst) = incoming(c, search_tiles);
    c.bb.incoming = total;
    let p = me(c);
    if (total as u64) * 100 < p.ship.energy as u64 * percent || total == 0 {
        return Failure;
    }
    let Some((wx, wy, vx, vy)) = worst else {
        return Failure;
    };
    // The side of the weapon's line we are on; move further that way.
    let (rx, ry) = ((p.ship.x - wx) as i128, (p.ship.y - wy) as i128);
    let side = rx * vy as i128 - ry * vx as i128;
    let s: i64 = if side >= 0 { 1 } else { -1 };
    // Four tiles sideways (scaled by the larger component: no floats).
    let big = vx.abs().max(vy.abs()).max(1);
    let (px, py) = (
        vy * s * UNITS_PER_TILE * 4 / big,
        -vx * s * UNITS_PER_TILE * 4 / big,
    );
    c.bb.wish.move_to = Some((p.ship.x + px, p.ship.y + py));
    c.bb.wish.away = false;
    Success
}

/// zero Spider defence: dodge 40% of our energy coming in, unless the
/// target is a low-energy enemy rushing us (then we finish it instead).
pub fn spider_defence(c: &mut Ctx) -> Status {
    if rushing_low_enemy(c) {
        return Failure;
    }
    dodge(c, 16, 40)
}

fn rushing_low_enemy(c: &Ctx) -> bool {
    let p = me(c);
    target(c).is_some_and(|t| {
        (t.ship.energy as u64) < LOW_ENERGY_POINTS * 1000
            && dist2(pos(t), pos(p)) <= tiles(RUSH_NEAR_TILES)
    })
}

/// zero Shark defence: repel anything coming within the repel distance
/// (once a second), and dodge 10% of our energy coming in.
pub fn shark_defence(c: &mut Ctx) -> Status {
    let repel_tiles = (c.world.arena.weapons.repel_distance as i64 / 16).max(1);
    let (total, _) = incoming(c, repel_tiles);
    let s = &me(c).ship;
    let mut used = false;
    if total >= 1
        && s.repels > 0
        && s.repel_cooldown == 0
        && c.bb.timer(Timer::Repel) == 0
        && c.skill.uses_items()
    {
        c.bb.wish.press.repel = true;
        c.bb.set_timer(Timer::Repel, 100);
        used = true;
    }
    match dodge(c, 16, 10) {
        Failure if used => Success,
        s => s,
    }
}

/// zero Terrier defence: with danger within 6 tiles, warp to our portal;
/// dodge 10% of our energy coming in.
pub fn terrier_defence(c: &mut Ctx) -> Status {
    let (total, _) = incoming(c, 6);
    if total > 0 && total >= me(c).ship.energy && portal_laid(c) == Success {
        return warp_out(c);
    }
    dodge(c, 6, 10)
}

// --------------------------------------------------------------- attack

/// zero Spider offence: face the aim; rush a low-energy enemy, back off
/// to 30 tiles when we are low, else close in; shoot when the shot hits.
pub fn spider_offensive(c: &mut Ctx) -> Status {
    if compute_aim(c) == Failure {
        return Failure;
    }
    let _ = face_aim(c);
    let p = me(c);
    let low = p.ship.energy * 10 < p.ship.max_energy * 3;
    c.bb.rushing = target(c).is_some_and(|t| (t.ship.energy as u64) < LOW_ENERGY_POINTS * 1000);
    if c.bb.rushing || !low {
        let _ = seek_aim(c);
    } else {
        leash(c, SPIDER_LEASH_TILES);
    }
    let _ = avoid_team(c);
    let p = me(c);
    let low = p.ship.energy * 10 < p.ship.max_energy * 3;
    if c.bb.rushing || !low {
        let _ = fire_bullet_if_hits(c);
    }
    Success
}

/// Keep `n` tiles from the target, facing it (back away when closer).
fn leash(c: &mut Ctx, n: i64) {
    let Some(t) = target(c).map(pos) else { return };
    let here = pos(me(c));
    c.bb.wish.move_to = Some(t);
    c.bb.wish.away = dist2(here, t) < tiles(n);
    let _ = face_aim(c);
}

/// zero Shark offence: rush the target; within 8 tiles, mine (or bomb)
/// unless our Terrier is within 16 tiles.
pub fn shark_offensive(c: &mut Ctx) -> Status {
    let Some(t) = target(c).map(pos) else {
        return Failure;
    };
    c.bb.wish.move_to = Some(t);
    let here = pos(me(c));
    if dist2(here, t) > tiles(8) || bomb_ready(c) == Failure || in_safe(c) == Success {
        return Success;
    }
    let terrier_near = best_attach(c, false)
        .map(|id| pos(&c.world.players[id as usize]))
        .is_some_and(|tp| dist2(here, tp) <= tiles(16));
    if terrier_near {
        return Success;
    }
    if can_mine_here(c) {
        c.bb.wish.lay_mine = true;
    } else {
        c.bb.wish.fire_bomb = true;
    }
    Success
}

/// zero Javelin offence: bullets when within 6 tiles; a bomb when its
/// flight (bounces and all) ends close enough to hurt the target; else
/// keep 35 tiles off, facing the aim.
pub fn jav_offensive(c: &mut Ctx) -> Status {
    if compute_aim(c) == Failure {
        return Failure;
    }
    let _ = face_aim(c);
    let here = pos(me(c));
    let near = target(c).is_some_and(|t| dist2(pos(t), here) <= tiles(6));
    if near {
        let _ = fire_bullet_if_hits(c);
    } else if bomb_hits_target(c) == Success {
        c.bb.wish.fire_bomb = true;
    }
    leash(c, JAV_LEASH_TILES);
    Success
}

/// zero `BombRectCollideQuery`: fly a bomb fired now through the map
/// (`sim::weapon::project_bomb`, the same flight as the game's); Success
/// if where it goes off would do the target 1000 energy or more.
pub fn bomb_hits_target(c: &mut Ctx) -> Status {
    if bomb_ready(c) == Failure || in_safe(c) == Success {
        return Failure;
    }
    let Some(t) = target(c) else { return Failure };
    let p = me(c);
    let w = c.world;
    let s = settings(c, p);
    let enemies: Vec<(i64, i64, i64)> = w
        .players
        .iter()
        .filter(|o| o.frequency != p.frequency && o.in_game && !o.left && !o.is_dead())
        .map(|o| {
            let r = w.ships[o.kind.index()].radius_pixels() * UNITS_PER_PIXEL;
            (o.ship.x, o.ship.y, r)
        })
        .collect();
    // zero's bomb box: (18 - 14) / 16 of a tile round the bomb.
    let bomb_r = 4 * UNITS_PER_PIXEL;
    let hit = |x: i64, y: i64| {
        enemies
            .iter()
            .any(|&(ex, ey, r)| (x - ex).abs() <= r + bomb_r && (y - ey).abs() <= r + bomb_r)
    };
    let Some((ex, ey, _)) = project_bomb(
        &w.map,
        s,
        &w.arena,
        p.frequency,
        (p.ship.x, p.ship.y),
        (p.ship.vx, p.ship.vy),
        p.ship.direction(),
        hit,
    ) else {
        return Failure;
    };
    ok(bomb_damage(c, p.ship.bombs, (ex, ey), pos(t)) >= 1_000_000)
}

/// zero `GetBombDamage`: damage (energy units) of a bomb of `level` going
/// off at `at` to a ship at `to`.
pub fn bomb_damage(c: &Ctx, level: u8, at: (i64, i64), to: (i64, i64)) -> i64 {
    let a = &c.world.arena.weapons;
    let d2 = dist2(at, to) / (UNITS_PER_PIXEL as i128 * UNITS_PER_PIXEL as i128);
    let dist = (isqrt(d2) as i64 - 2).max(0);
    let explode = a.bomb_explode_pixels as i64 * level.max(1) as i64;
    if explode <= 0 || dist > explode {
        return 0;
    }
    (explode - dist) * a.bomb_damage_level as i64 / explode
}

fn isqrt(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Stay within 10 tiles of our Terrier (back toward it when further).
pub fn stay_near_terrier(c: &mut Ctx) -> Status {
    let here = pos(me(c));
    let Some(id) = best_attach(c, false) else {
        return Failure;
    };
    let tp = pos(&c.world.players[id as usize]);
    if dist2(here, tp) <= tiles(10) {
        return Failure;
    }
    c.bb.wish.move_to = Some(tp);
    Success
}

// ---------------------------------------------------------------- shark

/// An enemy higher up the map than us (zero `EnemiesAboveNode`).
pub fn enemies_above(c: &mut Ctx) -> Status {
    let p = me(c);
    ok(c.world.players.iter().any(|o| {
        o.frequency != p.frequency && o.in_game && !o.left && !o.is_dead() && o.ship.y < p.ship.y
    }))
}

fn mines<'a>(c: &Ctx<'a>) -> impl Iterator<Item = &'a sim::weapon::Weapon> {
    c.world
        .weapons
        .list
        .iter()
        .filter(|w| w.kind.bomb().is_some_and(|b| b.mine) && !matches!(w.kind, WeaponKind::Thor(_)))
}

fn can_mine_here(c: &Ctx) -> bool {
    let p = me(c);
    let s = settings(c, p);
    p.ship.bombs > 0
        && s.weapons.max_mines > 0
        && c.world
            .weapons
            .mine_check(
                p.id,
                p.frequency,
                p.ship.x / UNITS_PER_PIXEL,
                p.ship.y / UNITS_PER_PIXEL,
                s.weapons.max_mines as usize,
                c.world.arena.weapons.team_max_mines as usize,
            )
            .is_ok()
}

/// zero `FindBestMinePositionNode`: left, middle, then right of a spot
/// `dy` pixels below the flags, the first with no mine on it.
fn mine_spot(c: &Ctx, flag: (i64, i64), dy_px: i64) -> Option<(i64, i64)> {
    let centre = (flag.0, flag.1 + dy_px * UNITS_PER_PIXEL);
    [-32, 0, 32]
        .into_iter()
        .map(|dx| (centre.0 + dx * UNITS_PER_PIXEL, centre.1))
        .find(|&at| !mines(c).any(|m| dist2((m.x, m.y), at) <= tiles(1) / 2))
}

/// zero `CreateMineAreaBehavior`: get off any Terrier, then lay mines
/// on top of the flags (until our team has 3 there), in the lower
/// entrance, then the upper one.
pub fn mine_area(c: &mut Ctx) -> Status {
    let p = me(c);
    if p.ship.bombs == 0 || settings(c, p).weapons.max_mines == 0 {
        return Failure;
    }
    let Some(flag) = flag_px(c) else {
        return Failure;
    };
    let _ = detach_when_ready(c);
    let freq = me(c).frequency;
    let on_flags = mines(c)
        .filter(|m| m.frequency == freq && m.y <= flag.1 && dist2((m.x, m.y), flag) <= tiles(4))
        .count();
    let spot = if on_flags < 3 {
        mine_spot(c, flag, -24)
    } else {
        None
    }
    .or_else(|| mine_spot(c, flag, 18 * 16))
    .or_else(|| mine_spot(c, flag, 6 * 16));
    let Some(at) = spot else { return Failure };
    let here = pos(me(c));
    // zero lays within half a tile; our ships can't hold a spot that
    // tightly, so within a tile and a half (2.25 tiles squared).
    if dist2(here, at) <= tiles(9) / 4 {
        if can_mine_here(c) {
            c.bb.wish.lay_mine = true;
        }
        c.bb.wish.move_to = None;
        return Success;
    }
    if target_line_clear(c, at) {
        arrive(c, at);
        return Running;
    }
    c.bb.goal = Some(at);
    match path_to_goal(c) {
        Success => Running,
        s => s,
    }
}

/// Fly to `at` and stop there (zero `ArriveNode`).
fn arrive(c: &mut Ctx, at: (i64, i64)) {
    c.bb.wish.arrive = Some(at);
}

fn target_line_clear(c: &mut Ctx, at: (i64, i64)) -> bool {
    let p = me(c);
    let r = settings(c, p).radius_pixels();
    let to_px = |(x, y): (i64, i64)| (x / UNITS_PER_PIXEL, y / UNITS_PER_PIXEL);
    crate::reach::ship_line_clear(&c.world.map, to_px(pos(p)), to_px(at), r)
}

// -------------------------------------------------------------- terrier

/// zero `GetQuadrantRegion` order: NE, NW, SW, SE.
fn quarter(flag: (i64, i64), at: (i64, i64)) -> usize {
    let (dx, dy) = (at.0 - flag.0, at.1 - flag.1);
    match (dx >= 0, dy <= 0) {
        (true, true) => 0,
        (false, true) => 1,
        (false, false) => 2,
        (true, false) => 3,
    }
}

/// zero `FindNewSafePositionNode`: count players in each quarter of the
/// flag room; when ours has enemies and a neighbouring quarter is safer,
/// fly to that quarter's spot (15 tiles across, 5 up or down).
pub fn move_to_safe_quarter(c: &mut Ctx) -> Status {
    let Some(flag) = flag_px(c) else {
        return Failure;
    };
    let p = me(c);
    let mine = quarter(flag, pos(p));
    let mut enemies = [0i32; 4];
    let mut team = [0i32; 4];
    let in_room: Vec<(u16, (i64, i64))> = c
        .world
        .players
        .iter()
        .filter(|o| o.id != p.id && o.in_game && !o.left && !o.is_dead())
        .map(|o| (o.frequency, pos(o)))
        .collect();
    for (freq, at) in in_room {
        if !room_contains(c, at) {
            continue;
        }
        let q = quarter(flag, at);
        if freq == p.frequency {
            team[q] += 1;
        } else {
            enemies[q] += 1;
        }
    }
    let danger = |q: usize| enemies[q] - team[q];
    let (q1, q2) = ((mine + 1) % 4, (mine + 3) % 4);
    if enemies[mine] == 0 || (danger(mine) < danger(q1) && danger(mine) < danger(q2)) {
        return Failure;
    }
    let to = if danger(q1) < danger(q2) { q1 } else { q2 };
    let (dx, dy) = [(15, -5), (-15, -5), (-15, 5), (15, 5)][to];
    let at = (flag.0 + dx * UNITS_PER_TILE, flag.1 + dy * UNITS_PER_TILE);
    c.bb.goal = Some(at);
    match path_to_goal(c) {
        Failure => {
            c.bb.wish.move_to = Some(at);
            Success
        }
        s => s,
    }
}

/// Stay put in the room, a little below the flags.
pub fn hold_in_room(c: &mut Ctx) -> Status {
    let Some(flag) = flag_px(c) else {
        return Failure;
    };
    let at = (flag.0, flag.1 + 6 * UNITS_PER_TILE);
    if dist2(pos(me(c)), at) > tiles(3) {
        c.bb.goal = Some(at);
        if path_to_goal(c) == Failure {
            c.bb.wish.move_to = Some(at);
        }
    }
    Success
}

/// zero `CreateBelowEntranceBehavior`: near and below the entrance, with
/// fewer than 2 of our team in the flag room and enemies there, wait (and
/// dodge) below it; Failure when it's clear to go up.
pub fn wait_below_entrance(c: &mut Ctx) -> Status {
    let Some(room) = c.cache.flag_room(&c.world.map) else {
        return Failure;
    };
    let entrance = (
        room.entrance.0 * UNITS_PER_TILE,
        room.entrance.1 * UNITS_PER_TILE,
    );
    let p = me(c);
    let here = pos(p);
    if dist2(here, entrance) > tiles(24) || here.1 <= entrance.1 {
        return Failure;
    }
    let others: Vec<(bool, (i64, i64))> = c
        .world
        .players
        .iter()
        .filter(|o| o.id != p.id && o.in_game && !o.left && !o.is_dead())
        .map(|o| (o.frequency == p.frequency, pos(o)))
        .collect();
    let alone = !others.iter().any(|o| o.0);
    let (mut team_in, mut enemy_in) = (1, 0); // we count ourselves (zero)
    for (ours, at) in others {
        if room_contains(c, at) {
            if ours {
                team_in += 1;
            } else {
                enemy_in += 1;
            }
        }
    }
    if alone || team_in >= 2 || enemy_in == 0 {
        return Failure;
    }
    // Wait 8 tiles below the entrance.
    let at = (entrance.0, entrance.1 + 8 * UNITS_PER_TILE);
    c.bb.goal = Some(at);
    if path_to_goal(c) == Failure {
        c.bb.wish.move_to = Some(at);
    }
    Running
}

/// The behaviour for a ship kind in a base (zero `BasingBehavior`).
pub fn for_ship(kind: ShipKind) -> Node {
    match kind {
        ShipKind::Javelin | ShipKind::Leviathan => javelin(),
        ShipKind::Terrier => terrier(),
        ShipKind::Shark => shark(),
        _ => spider(),
    }
}
