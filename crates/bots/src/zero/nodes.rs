//! Translated from zero's generic behaviour nodes (plushmonkey, MIT
//! licence; see THIRD_PARTY_NOTICES.md): `zero/behavior/nodes/`
//! `AimNode.h`, `AttachNode.h`, `BlackboardNode.h`, `FlagNode.h`,
//! `InputActionNode.h`, `MapNode.h`, `MathNode.h`, `MoveNode.h`,
//! `PlayerNode.h`, `RenderNode.h`, `ShipNode.h`, `TargetNode.h`,
//! `ThreatNode.h`, `TimerNode.h`, `WaypointNode.h`, the SVS nodes the
//! Trench Wars trees borrow (`zones/svs/nodes/BurstAreaQueryNode.h`,
//! `DynamicPlayerBoundingBoxQueryNode.h`, `IncomingDamageQueryNode.h`) and
//! `GetEstimatedWeaponDamage` (`game/WeaponManager.cpp`). Only the nodes
//! and constructors the Trench Wars basing trees use.
//!
//! Render nodes draw zero's debug lines; nothing is drawn here, but they
//! return what zero's return (a render node can fail a sequence).

use super::behavior::ExecuteResult::*;
use super::behavior::*;
use super::map::{fu16, SAFE};
use super::math::*;
use super::steering::{to_tiles, to_tiles_per_second};
use sim::ship::flags;
use sim::weapon::WeaponKind;

pub type R = ExecuteResult;

fn ok(b: bool) -> R {
    if b {
        Success
    } else {
        Failure
    }
}

// ------------------------------------------------------------- weapons

/// `WeaponType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponType {
    Bullet,
    BouncingBullet,
    Bomb,
    ProximityBomb,
    Repel,
    Decoy,
    Burst,
    Thor,
}

/// A weapon as zero's weapon manager knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZWeapon {
    pub kind: WeaponType,
    /// `data.alternate`: a mine (bombs) or multifire (bullets).
    pub alternate: bool,
    pub level: u8,
    /// `data.shrap`: shrapnel (a bullet thrown by a bomb).
    pub shrap: bool,
    pub emp: bool,
    pub burst_active: bool,
    pub position: Vector2f,
    pub velocity: Vector2f,
    pub frequency: u16,
    pub player_id: u16,
    pub end_tick: u32,
    pub link_id: Option<u32>,
    pub bounces_remaining: u32,
}

/// Every weapon in the arena.
pub fn weapons(ctx: &ExecuteContext) -> Vec<ZWeapon> {
    let tick = ctx.tick();
    ctx.world
        .weapons
        .list
        .iter()
        .map(|w| {
            let mut z = ZWeapon {
                kind: WeaponType::Bullet,
                alternate: false,
                level: 0,
                shrap: false,
                emp: false,
                burst_active: false,
                position: to_tiles(w.x, w.y),
                velocity: to_tiles_per_second(w.vx, w.vy),
                frequency: w.frequency,
                player_id: w.owner,
                end_tick: tick.wrapping_add(w.remaining_ticks),
                link_id: None,
                bounces_remaining: 0,
            };
            match &w.kind {
                WeaponKind::Bullet(b) | WeaponKind::BouncingBullet(b) => {
                    z.kind = if matches!(w.kind, WeaponKind::Bullet(_)) {
                        WeaponType::Bullet
                    } else {
                        WeaponType::BouncingBullet
                    };
                    z.alternate = b.multi;
                    z.level = b.level;
                    z.link_id = b.link;
                }
                WeaponKind::Shrapnel { level, bouncing } => {
                    z.kind = if *bouncing {
                        WeaponType::BouncingBullet
                    } else {
                        WeaponType::Bullet
                    };
                    z.level = *level;
                    z.shrap = true;
                }
                WeaponKind::Bomb(b) | WeaponKind::ProximityBomb(b) | WeaponKind::Thor(b) => {
                    z.kind = match w.kind {
                        WeaponKind::Bomb(_) => WeaponType::Bomb,
                        WeaponKind::ProximityBomb(_) => WeaponType::ProximityBomb,
                        _ => WeaponType::Thor,
                    };
                    z.alternate = b.mine;
                    z.level = b.level;
                    z.emp = b.emp;
                    z.bounces_remaining = b.remaining_bounces;
                }
                WeaponKind::Repel => z.kind = WeaponType::Repel,
                WeaponKind::Decoy { .. } => z.kind = WeaponType::Decoy,
                WeaponKind::Burst { active } => {
                    z.kind = WeaponType::Burst;
                    z.burst_active = *active;
                }
            }
            z
        })
        .collect()
}

/// `GetEstimatedWeaponDamage`.
pub fn estimated_weapon_damage(ctx: &ExecuteContext, w: &ZWeapon) -> i32 {
    let a = &ctx.world.arena.weapons;
    match w.kind {
        WeaponType::Bullet | WeaponType::BouncingBullet => {
            if w.shrap {
                let remaining = w.end_tick.wrapping_sub(ctx.tick()) as i32;
                let duration = a.bullet_alive_time - remaining;
                if duration <= 25 {
                    (a.inactive_shrap_damage / 1000) * w.level as i32
                } else {
                    let m = a.shrapnel_damage_percent as f32 / 1000.0;
                    let d = a.bullet_damage_level / 1000
                        + (a.bullet_damage_upgrade / 1000) * w.level as i32;
                    (d as f32 * m) as i32
                }
            } else {
                a.bullet_damage_level / 1000 + (a.bullet_damage_upgrade / 1000) * w.level as i32
            }
        }
        WeaponType::Thor | WeaponType::Bomb | WeaponType::ProximityBomb => {
            let mut bomb_dmg = a.bomb_damage_level;
            if w.kind == WeaponType::Thor {
                bomb_dmg = bomb_dmg + bomb_dmg * w.level as i32 * w.level as i32;
            }
            bomb_dmg /= 1000;
            if w.emp {
                bomb_dmg = (bomb_dmg as f32 * (a.ebomb_damage_percent as f32 / 1000.0)) as i32;
            }
            bomb_dmg
        }
        WeaponType::Burst => a.burst_damage_level,
        _ => 0,
    }
}

// -------------------------------------------------------------- player

/// `PlayerSelfNode`.
pub struct PlayerSelfNode(pub &'static str);
impl BehaviorNode for PlayerSelfNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        ctx.bb.set(self.0, PlayerRef(s.id));
        Success
    }
}

/// `PlayerPositionQueryNode(position_key)` / `(player_key, position_key)`.
pub struct PlayerPositionQueryNode {
    pub player_key: Option<&'static str>,
    pub position_key: &'static str,
}
pub fn position_query(position_key: &'static str) -> Node {
    n(PlayerPositionQueryNode {
        player_key: None,
        position_key,
    })
}
pub fn player_position_query(player_key: &'static str, position_key: &'static str) -> Node {
    n(PlayerPositionQueryNode {
        player_key: Some(player_key),
        position_key,
    })
}
impl BehaviorNode for PlayerPositionQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let player = match self.player_key {
            Some(k) => match ctx.bb_player(k) {
                Some(p) => p,
                None => return Failure,
            },
            None => ctx.self_player(),
        };
        let Some(p) = player else { return Failure };
        ctx.bb.set(self.position_key, p.position);
        Success
    }
}

/// `PlayerEnergyQueryNode(player_key, output_key)`.
pub struct PlayerEnergyQueryNode(pub &'static str, pub &'static str);
impl BehaviorNode for PlayerEnergyQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(Some(p)) = ctx.bb_player(self.0) else {
            return Failure;
        };
        let energy = ctx.bot.energy.energy(p.id, p.energy);
        ctx.bb.set(self.1, energy);
        Success
    }
}

/// `PlayerEnergyQueryNode(output_key)` (ourselves).
pub struct SelfEnergyQueryNode(pub &'static str);
impl BehaviorNode for SelfEnergyQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let energy = ctx.bot.energy.energy(s.id, s.energy);
        ctx.bb.set(self.0, energy);
        Success
    }
}

/// `PlayerBoundingBoxQueryNode(player_key, output_key, radius_multiplier)`.
pub struct PlayerBoundingBoxQueryNode(pub &'static str, pub &'static str, pub f32);
impl BehaviorNode for PlayerBoundingBoxQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(Some(p)) = ctx.bb_player(self.0) else {
            return Failure;
        };
        if p.ship >= SPECTATOR {
            return Failure;
        }
        let r = ctx.ship_settings(p.ship).radius_pixels() as f32 / 16.0 * self.2;
        ctx.bb.set(
            self.1,
            Rectangle::new(p.position - v2(r, r), p.position + v2(r, r)),
        );
        Success
    }
}

/// `PlayerCurrentEnergyQueryNode`.
pub struct PlayerCurrentEnergyQueryNode(pub &'static str);
impl BehaviorNode for PlayerCurrentEnergyQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        ctx.bb.set(self.0, s.energy);
        Success
    }
}

/// `PlayerEnergyPercentThresholdNode(threshold)` (ourselves).
pub struct PlayerEnergyPercentThresholdNode(pub f32);
impl BehaviorNode for PlayerEnergyPercentThresholdNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let percent = s.energy / ctx.max_energy();
        ok(percent >= self.0)
    }
}

/// `PlayerStatusQueryNode(status)` (ourselves).
pub struct PlayerStatusQueryNode(pub u8);
impl BehaviorNode for PlayerStatusQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        ok(s.togglables & self.0 != 0)
    }
}

/// `PlayerFrequencyCountQueryNode(output_key)`: players on our frequency,
/// counting spectators on it (zero counts every listed player).
pub struct PlayerFrequencyCountQueryNode(pub &'static str);
impl BehaviorNode for PlayerFrequencyCountQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let count = ctx.players().filter(|p| p.frequency == s.frequency).count();
        ctx.bb.set(self.0, count);
        Success
    }
}

// ------------------------------------------------------------- input

/// `InputActionNode`.
pub struct InputActionNode(pub InputAction);
impl BehaviorNode for InputActionNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        if ctx.self_player().is_none() {
            return Failure;
        }
        set_action(&mut ctx.bot.input, self.0, true);
        Success
    }
}

/// `InputQueryNode`.
pub struct InputQueryNode(pub InputAction);
impl BehaviorNode for InputQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        if ctx.self_player().is_none() {
            return Failure;
        }
        ok(is_down(&ctx.bot.input, self.0))
    }
}

/// `WarpNode`: press warp every other tick (it acts on the press).
pub struct WarpNode;
impl BehaviorNode for WarpNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        if ctx.self_player().is_none() {
            return Failure;
        }
        let mut press = true;
        if ctx.bb.value_or("was_warping", false) {
            press = false;
        }
        ctx.bb.set("was_warping", press);
        set_action(&mut ctx.bot.input, InputAction::Warp, press);
        Success
    }
}

// -------------------------------------------------------------- timers

/// `TimerExpiredNode`.
pub struct TimerExpiredNode(pub &'static str);
impl BehaviorNode for TimerExpiredNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        if !ctx.bb.has(self.0) {
            return Success;
        }
        let timeout: u32 = ctx.bb.value_or(self.0, 0);
        ok(ctx.tick().wrapping_sub(timeout) as i32 >= 0)
    }
}

/// `TimerSetNode(timer_key, ticks)`.
pub struct TimerSetNode(pub &'static str, pub u32);
impl BehaviorNode for TimerSetNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let t = ctx.tick().wrapping_add(self.1);
        ctx.bb.set(self.0, t);
        Success
    }
}

// ---------------------------------------------------------- blackboard

/// `BlackboardSetQueryNode`.
pub struct BlackboardSetQueryNode(pub &'static str);
impl BehaviorNode for BlackboardSetQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ok(ctx.bb.has(self.0))
    }
}

/// `BlackboardEraseNode`.
pub struct BlackboardEraseNode(pub &'static str);
impl BehaviorNode for BlackboardEraseNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ctx.bb.erase(self.0);
        Success
    }
}

// ---------------------------------------------------------------- maths

/// `ScalarThresholdNode<float>` with a fixed or blackboard threshold:
/// Success when the value is at least the threshold.
pub struct ScalarThresholdF32 {
    pub key: &'static str,
    pub threshold: f32,
    pub threshold_key: Option<&'static str>,
}
pub fn scalar_threshold(key: &'static str, threshold: f32) -> Node {
    n(ScalarThresholdF32 {
        key,
        threshold,
        threshold_key: None,
    })
}
pub fn scalar_threshold_key(key: &'static str, threshold_key: &'static str) -> Node {
    n(ScalarThresholdF32 {
        key,
        threshold: 0.0,
        threshold_key: Some(threshold_key),
    })
}
impl BehaviorNode for ScalarThresholdF32 {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(v) = ctx.bb.value::<f32>(self.key) else {
            return Failure;
        };
        let mut t = self.threshold;
        if let Some(k) = self.threshold_key {
            let Some(x) = ctx.bb.value::<f32>(k) else {
                return Failure;
            };
            t = x;
        }
        ok(v >= t)
    }
}

/// `ScalarThresholdNode<size_t>`.
pub struct ScalarThresholdUsize(pub &'static str, pub usize);
impl BehaviorNode for ScalarThresholdUsize {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(v) = ctx.bb.value::<usize>(self.0) else {
            return Failure;
        };
        ok(v >= self.1)
    }
}

/// `PerpendicularNode(position_key1, position_key2, output_key, normalize)`.
pub struct PerpendicularNode(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub bool,
);
impl BehaviorNode for PerpendicularNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(a) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(b) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        let mut r = perpendicular(a - b);
        if self.3 {
            r = normalize(r);
        }
        ctx.bb.set(self.2, r);
        Success
    }
}

/// `VectorAddNode(a_key, b_key, output_key, normalize)`.
pub struct VectorAddNode(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub bool,
);
impl BehaviorNode for VectorAddNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(a) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(b) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        let mut r = a + b;
        if self.3 {
            r = normalize(r);
        }
        ctx.bb.set(self.2, r);
        Success
    }
}

/// `VectorSubtractNode(a_key, b_key, output_key, normalize)`: a - b.
pub struct VectorSubtractNode(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub bool,
);
impl BehaviorNode for VectorSubtractNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(a) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(b) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        let mut r = a - b;
        if self.3 {
            r = normalize(r);
        }
        ctx.bb.set(self.2, r);
        Success
    }
}

/// `ScalarNode(value, output_key)`.
pub struct ScalarNode(pub f32, pub &'static str);
impl BehaviorNode for ScalarNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ctx.bb.set(self.1, self.0);
        Success
    }
}

/// `VectorNode(existing_vector_key, output_key)`.
pub struct VectorNode(pub &'static str, pub &'static str);
impl BehaviorNode for VectorNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(v) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        ctx.bb.set(self.1, v);
        Success
    }
}

/// `MoveRectangleNode(rectangle_key, position_key, output_key)`.
pub struct MoveRectangleNode(pub &'static str, pub &'static str, pub &'static str);
impl BehaviorNode for MoveRectangleNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(p) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        let Some(mut r) = ctx.bb.value::<Rectangle>(self.0) else {
            return Failure;
        };
        let half = (r.max - r.min) * 0.5;
        r.min = p - half;
        r.max = p + half;
        ctx.bb.set(self.2, r);
        Success
    }
}

/// `RectangleContainsNode(rect_key, position_key)`.
pub struct RectangleContainsNode(pub &'static str, pub &'static str);
impl BehaviorNode for RectangleContainsNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(p) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        let Some(r) = ctx.bb.value::<Rectangle>(self.0) else {
            return Failure;
        };
        ok(r.contains(p))
    }
}

/// `RayNode(origin_key, direction_key, output_key)`.
pub struct RayNode(pub &'static str, pub &'static str, pub &'static str);
impl BehaviorNode for RayNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(o) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(d) = ctx.bb.value::<Vector2f>(self.1) else {
            return Failure;
        };
        ctx.bb.set(self.2, Ray::new(o, normalize(d)));
        Success
    }
}

/// `RayRectangleInterceptNode(ray_key, rect_key)`.
pub struct RayRectangleInterceptNode(pub &'static str, pub &'static str);
impl BehaviorNode for RayRectangleInterceptNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(ray) = ctx.bb.value::<Ray>(self.0) else {
            return Failure;
        };
        let Some(rect) = ctx.bb.value::<Rectangle>(self.1) else {
            return Failure;
        };
        ok(ray_rect_intersect(ray.origin, ray.direction, rect).0)
    }
}

// ----------------------------------------------------------------- map

/// `ShipTraverseQueryNode(position_key)`: can we fly straight there?
pub struct ShipTraverseQueryNode(pub &'static str);
impl BehaviorNode for ShipTraverseQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let Some(p) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let radius = ctx.ship_settings(s.ship).radius_pixels() as f32 / 16.0;
        let hit = ctx
            .zmap()
            .cast_ship(s.position, s.frequency as u32, radius, p)
            .hit;
        ok(!hit)
    }
}

/// `TileQueryNode(id)`: are we on a tile of this id?
pub struct TileQueryNode(pub u8);
impl BehaviorNode for TileQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let id = ctx.zmap().tile_id(fu16(s.position.x), fu16(s.position.y));
        ok(id == self.0)
    }
}
pub fn on_safe_tile() -> Node {
    n(TileQueryNode(SAFE))
}

/// `DistanceThresholdNode`: Success when the distance between the two
/// positions (or one and us) is at least the threshold.
pub struct DistanceThresholdNode {
    pub a: &'static str,
    pub b: Option<&'static str>,
    pub threshold_sq: f32,
}
pub fn distance_threshold(a: &'static str, threshold: f32) -> Node {
    n(DistanceThresholdNode {
        a,
        b: None,
        threshold_sq: threshold * threshold,
    })
}
pub fn distance_threshold2(a: &'static str, b: &'static str, threshold: f32) -> Node {
    n(DistanceThresholdNode {
        a,
        b: Some(b),
        threshold_sq: threshold * threshold,
    })
}
impl BehaviorNode for DistanceThresholdNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(a) = ctx.bb.value::<Vector2f>(self.a) else {
            return Failure;
        };
        let b = match self.b {
            Some(k) => match ctx.bb.value::<Vector2f>(k) {
                Some(v) => v,
                None => return Failure,
            },
            None => match ctx.self_player() {
                Some(s) => s.position,
                None => return Failure,
            },
        };
        ok(a.distance_sq(b) >= self.threshold_sq)
    }
}

// ---------------------------------------------------------------- ship

/// `ShipWeaponCooldownQueryNode`: Success while the weapon can't fire yet.
pub struct ShipWeaponCooldownQueryNode(pub WeaponType);
impl BehaviorNode for ShipWeaponCooldownQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ok(weapon_on_cooldown(ctx, self.0))
    }
}

pub fn weapon_on_cooldown(ctx: &ExecuteContext, t: WeaponType) -> bool {
    let Some(p) = ctx.world.players.get(ctx.me as usize) else {
        return false;
    };
    let sh = &p.ship;
    match t {
        WeaponType::Bullet | WeaponType::BouncingBullet => sh.bullet_cooldown > 0,
        WeaponType::Bomb
        | WeaponType::ProximityBomb
        | WeaponType::Thor
        | WeaponType::Burst
        | WeaponType::Decoy => sh.bomb_cooldown > 0,
        WeaponType::Repel => sh.repel_cooldown > 0,
    }
}

/// `ShipQueryNode(ship_key)`: are we in the ship stored under the key?
pub struct ShipQueryKey(pub &'static str);
impl BehaviorNode for ShipQueryKey {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(ship) = ctx.bb.value::<i32>(self.0) else {
            return Failure;
        };
        if !(0..=SPECTATOR as i32).contains(&ship) {
            return Failure;
        }
        ok(s.ship as i32 == ship)
    }
}

/// `ShipQueryNode(ship)`.
pub struct ShipQueryNode(pub u8);
impl BehaviorNode for ShipQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        ok(s.ship == self.0)
    }
}

/// `ShipRequestNode(ship_key)`: ask for the ship (at most every 3 s) and
/// wait in the meantime.
pub struct ShipRequestKey(pub &'static str);
impl BehaviorNode for ShipRequestKey {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        const REQUEST_INTERVAL: i32 = 300;
        const LAST_REQUEST_KEY: &str = "last_ship_request_tick";
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(ship) = ctx.bb.value::<i32>(self.0) else {
            return Failure;
        };
        if s.ship as i32 == ship {
            return Success;
        }
        let last: i32 = ctx.bb.value_or(LAST_REQUEST_KEY, 0i32);
        let current = ctx.tick() as i32;
        let next = last.wrapping_add(REQUEST_INTERVAL);
        let allowed = current.wrapping_sub(next) >= 0 || !ctx.bb.has(LAST_REQUEST_KEY);
        // 0-8 a ship (8 the Nightwasp), 9 spectating.
        if allowed && (0..=SPECTATOR as i32).contains(&ship) {
            ctx.bot.requested_ship = Some(ship as u8);
            ctx.bb.set(LAST_REQUEST_KEY, current);
        }
        Running
    }
}

/// `PlayerFrequencyQueryNode(output_key)` (ourselves).
pub struct PlayerFrequencyQueryNode(pub &'static str);
impl BehaviorNode for PlayerFrequencyQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        ctx.bb.set(self.0, s.frequency);
        Success
    }
}

/// `PlayerChangeFrequencyNode(frequency_key)`.
pub struct PlayerChangeFrequencyNode(pub &'static str);
impl BehaviorNode for PlayerChangeFrequencyNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(f) = ctx.bb.value::<u16>(self.0) else {
            return Failure;
        };
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.frequency == f {
            return Success;
        }
        ctx.bot.requested_freq = Some(f);
        Success
    }
}

/// `EqualityNode<u16>(a_key, b_key)`.
pub struct EqualityU16(pub &'static str, pub &'static str);
impl BehaviorNode for EqualityU16 {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(b) = ctx.bb.value::<u16>(self.1) else {
            return Failure;
        };
        let Some(a) = ctx.bb.value::<u16>(self.0) else {
            return Failure;
        };
        ok(a == b)
    }
}

/// `RandomIntNode<u16>(min, max, output_key)` (uniform, both ends in).
pub struct RandomU16(pub u16, pub u16, pub &'static str);
impl BehaviorNode for RandomU16 {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let span = (self.1 as u32 - self.0 as u32) + 1;
        let v = self.0 + (ctx.rng.next() % span) as u16;
        ctx.bb.set(self.2, v);
        Success
    }
}

/// `ShipPortalPositionQueryNode`: Success while we have a portal down.
pub struct ShipPortalPositionQueryNode;
impl BehaviorNode for ShipPortalPositionQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(p) = ctx.world.players.get(ctx.me as usize) else {
            return Failure;
        };
        ok(p.ship.portal.is_some())
    }
}

/// `ShipCapabilityQueryNode(cap)` (`sim::ship::flags`).
pub struct ShipCapabilityQueryNode(pub u8);
impl BehaviorNode for ShipCapabilityQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        ok(ctx.world.players[ctx.me as usize].ship.capability & self.0 != 0)
    }
}

/// `ShipItemCountThresholdNode(ShipItemType::Portal, count)`.
pub struct PortalCountThresholdNode(pub u32);
impl BehaviorNode for PortalCountThresholdNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(p) = ctx.world.players.get(ctx.me as usize) else {
            return Failure;
        };
        ok(p.ship.portals as u32 >= self.0)
    }
}

/// `ShipWeaponCapabilityQueryNode(type)` (level 1).
pub struct ShipWeaponCapabilityQueryNode(pub WeaponType);
impl BehaviorNode for ShipWeaponCapabilityQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let sh = &ctx.world.players[ctx.me as usize].ship;
        ok(match self.0 {
            WeaponType::Bullet => sh.guns >= 1,
            WeaponType::BouncingBullet => {
                sh.capability & flags::BOUNCING_BULLETS != 0 && sh.guns >= 1
            }
            WeaponType::Bomb => sh.bombs >= 1,
            WeaponType::ProximityBomb => sh.capability & flags::PROXIMITY != 0 && sh.bombs >= 1,
            WeaponType::Repel => sh.repels >= 1,
            WeaponType::Decoy => sh.decoys >= 1,
            WeaponType::Burst => sh.bursts >= 1,
            WeaponType::Thor => sh.thors >= 1,
        })
    }
}

/// `ShipMineCapableQueryNode`: bomb ready, under our and the team's mine
/// limits, no mine right here.
pub struct ShipMineCapableQueryNode;
impl BehaviorNode for ShipMineCapableQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        if weapon_on_cooldown(ctx, WeaponType::Bomb) {
            return Failure;
        }
        let p = &ctx.world.players[ctx.me as usize];
        let check = ctx.world.weapons.mine_check(
            p.id,
            p.frequency,
            p.ship.x / sim::UNITS_PER_PIXEL,
            p.ship.y / sim::UNITS_PER_PIXEL,
            ctx.world.ships[p.kind.index()].weapons.max_mines as usize,
            ctx.world.arena.weapons.team_max_mines as usize,
        );
        ok(check.is_ok())
    }
}

/// `RepelDistanceQueryNode`.
pub struct RepelDistanceQueryNode(pub &'static str);
impl BehaviorNode for RepelDistanceQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let d = ctx.world.arena.weapons.repel_distance as f32 / 16.0;
        ctx.bb.set(self.0, d);
        Success
    }
}

// -------------------------------------------------------------- target

/// `NearestTargetNode::IsVisible`.
pub fn is_visible(ctx: &ExecuteContext, s: &ZPlayer, t: &ZPlayer) -> bool {
    const VIEW: Vector2f = v2(1920.0, 1080.0);
    if s.togglables & flags::XRADAR != 0 {
        return true;
    }
    if t.togglables & flags::STEALTH == 0 {
        return true;
    }
    let half = VIEW * 0.5;
    let view = Rectangle::new(s.position - half, s.position + half);
    let r = ctx.ship_settings(t.ship).radius_pixels() as f32 / 16.0;
    let tr = Rectangle::from_position_radius(t.position, r);
    if !box_box_overlap(view.min, view.max, tr.min, tr.max) {
        return false;
    }
    t.togglables & flags::CLOAK == 0
}

/// `NearestTargetNode(player_key, obey_stealth)`.
pub struct NearestTargetNode(pub &'static str, pub bool);
impl BehaviorNode for NearestTargetNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let mut best: Option<u16> = None;
        let mut closest = f32::MAX;
        let players: Vec<ZPlayer> = ctx.players().collect();
        for p in players {
            if p.ship >= SPECTATOR || p.frequency == s.frequency || p.is_respawning() {
                continue;
            }
            if p.position == Vector2f::default() || !p.synchronized {
                continue;
            }
            if !ctx.regions_connected(s.position, p.position) {
                continue;
            }
            if ctx.zmap().tile_id(fu16(p.position.x), fu16(p.position.y)) == SAFE {
                continue;
            }
            if self.1 && !is_visible(ctx, &s, &p) {
                continue;
            }
            let d = p.position.distance_sq(s.position);
            if d < closest {
                closest = d;
                best = Some(p.id);
            }
        }
        match best {
            Some(id) => {
                ctx.bb.set(self.0, PlayerRef(id));
                Success
            }
            None => {
                ctx.bb.erase(self.0);
                Failure
            }
        }
    }
}

// ----------------------------------------------------------------- aim

/// `CalculateShot`.
pub fn calculate_shot(
    p_shooter: Vector2f,
    p_target: Vector2f,
    v_shooter: Vector2f,
    v_target: Vector2f,
    s: f32,
) -> Option<Vector2f> {
    let to_target = p_target - p_shooter;
    let v = v_target - v_shooter;
    let a = v.dot(v) - s * s;
    let b = 2.0 * v.dot(to_target);
    let c = to_target.dot(to_target);
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let t1 = (-b + disc.sqrt()) / (2.0 * a);
    let t2 = (-b - disc.sqrt()) / (2.0 * a);
    let t = if t1 < t2 && t1 >= 0.0 { t1 } else { t2 };
    Some(p_target + v * t)
}

/// `GetWeaponSpeed` (tiles per second).
pub fn weapon_speed(ctx: &ExecuteContext, ship: u8, t: WeaponType) -> f32 {
    let w = &ctx.ship_settings(ship).weapons;
    match t {
        WeaponType::Bomb | WeaponType::ProximityBomb | WeaponType::Thor => {
            w.bomb_speed as f32 / 16.0 / 10.0
        }
        WeaponType::Bullet | WeaponType::BouncingBullet => w.bullet_speed as f32 / 16.0 / 10.0,
        _ => 0.0,
    }
}

/// `ShotVelocityQueryNode(weapon, velocity_key)` (ourselves).
pub struct ShotVelocityQueryNode(pub WeaponType, pub &'static str);
impl BehaviorNode for ShotVelocityQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let speed = weapon_speed(ctx, s.ship, self.0);
        ctx.bb.set(self.1, s.velocity + s.heading() * speed);
        Success
    }
}

/// `AimNode(weapon_type, target_player_key, position_key)`.
pub struct AimNode(pub WeaponType, pub &'static str, pub &'static str);
impl BehaviorNode for AimNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(Some(t)) = ctx.bb_player(self.1) else {
            return Failure;
        };
        let speed = weapon_speed(ctx, s.ship, self.0);
        let weapon_velocity = s.velocity + s.heading() * speed;
        let direction = normalize(t.position - s.position);
        let away = t.velocity.dot(direction);
        let mut tv = t.velocity;
        if away > speed {
            tv = t.velocity - direction * away;
        }
        let shot = calculate_shot(
            s.position,
            t.position,
            s.velocity,
            tv,
            weapon_velocity.length(),
        );
        let mut aimshot = t.position;
        if let Some(a) = shot {
            aimshot = a;
            const FAR: f32 = 50.0;
            if aimshot.distance_sq(t.position) > FAR * FAR {
                aimshot = t.position;
            }
            if (aimshot - s.position).dot(t.position - s.position) < 0.0 {
                aimshot = t.position;
            }
        }
        ctx.bb.set(self.2, aimshot);
        Success
    }
}

// -------------------------------------------------------------- attach

/// `AttachedQueryNode` (ourselves or `player_key`).
pub struct AttachedQueryNode(pub Option<&'static str>);
impl BehaviorNode for AttachedQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let target = match self.0 {
            Some(k) => match ctx.bb_player(k) {
                Some(p) => p,
                None => return Failure,
            },
            None => ctx.self_player(),
        };
        let Some(t) = target else { return Failure };
        ok(t.attach_parent.is_some())
    }
}

/// `AttachNode(target_player_key)`: ask to attach (zero's
/// `PlayerManager::AttachSelf` checks first; Success when asked).
pub struct AttachNode(pub &'static str);
impl BehaviorNode for AttachNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(Some(d)) = ctx.bb_player(self.0) else {
            return Failure;
        };
        if s.attach_parent.is_some() {
            // Detaches instead (zero returns DetatchFromParent).
            ctx.bot.input.attach = s.attach_parent;
            return Failure;
        }
        let w = ctx.world;
        let me = &w.players[s.id as usize];
        if me.ship.carrying_turrets {
            return Failure;
        }
        if s.energy < ctx.max_energy() {
            return Failure;
        }
        if s.ship >= SPECTATOR || s.bounty < w.ships[s.ship as usize].weapons.attach_bounty {
            return Failure;
        }
        if s.id == d.id || s.frequency != d.frequency || d.ship >= SPECTATOR {
            return Failure;
        }
        let limit = w.ships[d.ship as usize].weapons.turret_limit as usize;
        if limit == 0 || w.turrets_of(d.id).len() >= limit {
            return Failure;
        }
        ctx.bot.input.attach = Some(d.id);
        Success
    }
}

/// `DetachNode`.
pub struct DetachNode;
impl BehaviorNode for DetachNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(parent) = s.attach_parent else {
            return Failure;
        };
        // F7 while attached detaches.
        ctx.bot.input.attach = Some(parent);
        Success
    }
}

// ---------------------------------------------------------------- flags

/// `NearestFlagNode::Type`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlagType {
    Claimed,
    Unclaimed,
    Any,
}

/// `NearestFlagNode(type, output_key)`: nearest flag on the map (turf
/// flags and dropped ones).
pub struct NearestFlagNode(pub FlagType, pub &'static str);
impl BehaviorNode for NearestFlagNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let mut best = None;
        let mut closest = f32::MAX;
        for (i, f) in ctx.world.flag_game.flags.iter().enumerate() {
            let sim::flaggame::FlagState::OnMap { x, y, owner } = *f else {
                continue;
            };
            let mine = owner == Some(s.frequency);
            if self.0 == FlagType::Unclaimed && mine {
                continue;
            }
            if self.0 == FlagType::Claimed && !mine {
                continue;
            }
            let pos = v2(x as f32, y as f32);
            let d = pos.distance_sq(s.position);
            if d < closest {
                best = Some(i);
                closest = d;
            }
        }
        let Some(i) = best else { return Failure };
        ctx.bb.set(self.1, FlagRef(i));
        Success
    }
}

/// `FlagPositionQueryNode(flag_key, output_key)`: the flag's tile corner.
pub struct FlagPositionQueryNode(pub &'static str, pub &'static str);
impl BehaviorNode for FlagPositionQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(f) = ctx.bb.value::<FlagRef>(self.0) else {
            return Failure;
        };
        let Some(sim::flaggame::FlagState::OnMap { x, y, .. }) =
            ctx.world.flag_game.flags.get(f.0).copied()
        else {
            return Failure;
        };
        ctx.bb.set(self.1, v2(x as f32, y as f32));
        Success
    }
}

// --------------------------------------------------------------- render

/// `RenderPathNode`: draws nothing here; Success as zero.
pub struct RenderPathNode;
impl BehaviorNode for RenderPathNode {
    fn execute(&mut self, _: &mut ExecuteContext) -> R {
        Success
    }
}

/// `RenderRectNode("world_camera", rect_key, ..)`: fails without the rect
/// (the camera is always there).
pub struct RenderRectNode(pub &'static str);
impl BehaviorNode for RenderRectNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ok(ctx.bb.value::<Rectangle>(self.0).is_some())
    }
}

// ---------------------------------------------------------------- move

/// `SeekNode::DistanceResolveType`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DistanceResolve {
    Static,
    Zero,
    Dynamic,
}

/// `SeekNode(position_key, target_distance, type)`.
pub struct SeekNode(pub &'static str, pub f32, pub DistanceResolve);
impl BehaviorNode for SeekNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(position) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        let st = &mut ctx.bot.steering;
        let target_distance = self.1;
        if target_distance > 0.0 {
            let to_target = position - me.position;
            if to_target.length_sq() <= target_distance * target_distance {
                match self.2 {
                    DistanceResolve::Zero => st.seek_zero(&me),
                    DistanceResolve::Dynamic => st.seek_distance(&me, position, target_distance),
                    DistanceResolve::Static => {}
                }
            } else {
                st.seek_distance(&me, position, target_distance);
            }
        } else {
            st.seek(&me, position);
        }
        Success
    }
}

/// `SeekNode(position_key, target_distance_key, type)`.
pub struct SeekKeyNode(pub &'static str, pub &'static str, pub DistanceResolve);
impl BehaviorNode for SeekKeyNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(d) = ctx.bb.value::<f32>(self.1) else {
            return Failure;
        };
        SeekNode(self.0, d, self.2).execute(ctx)
    }
}

/// `RotationThresholdSetNode(threshold)`.
pub struct RotationThresholdSetNode(pub f32);
impl BehaviorNode for RotationThresholdSetNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        ctx.bot.steering.set_rotation_threshold(self.0);
        Success
    }
}

/// `SeekZeroNode`.
pub struct SeekZeroNode;
impl BehaviorNode for SeekZeroNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        ctx.bot.steering.seek_zero(&me);
        Success
    }
}

/// `ArriveNode(position_key, deceleration)`.
pub struct ArriveNode(pub &'static str, pub f32);
impl BehaviorNode for ArriveNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(position) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        ctx.bot.steering.arrive(&me, position, self.1, 0.0);
        Success
    }
}

/// `AvoidTeamNode(dist)`.
pub struct AvoidTeamNode(pub f32);
impl BehaviorNode for AvoidTeamNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(me) = ctx.me_steer() else {
            return Success;
        };
        ctx.bot.steering.avoid_players(&me, ctx.world, self.0, true);
        Success
    }
}

/// `FaceNode(position_key)`.
pub struct FaceNode(pub &'static str);
impl BehaviorNode for FaceNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(position) = ctx.bb.value::<Vector2f>(self.0) else {
            return Failure;
        };
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        ctx.bot.steering.face(&me, position);
        Success
    }
}

/// `FollowPathNode`.
pub struct FollowPathNode;
impl BehaviorNode for FollowPathNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        let map = super::map::ZMap::new(&ctx.world.map);
        let tick = ctx.tick();
        let bot = &mut *ctx.bot;
        match bot.mover.follow(&me, map, tick, &mut bot.steering) {
            Some(()) => Success,
            None => Failure,
        }
    }
}

/// `GoToNode(position_key)` / `GoToNode(position)`.
pub struct GoToNode {
    pub key: Option<&'static str>,
    pub position: Vector2f,
}
pub fn go_to(key: &'static str) -> Node {
    n(GoToNode {
        key: Some(key),
        position: Vector2f::default(),
    })
}
impl GoToNode {
    pub fn run(ctx: &mut ExecuteContext, target: Vector2f) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let Some(me) = ctx.me_steer() else {
            return Failure;
        };
        let p = &ctx.world.players[ctx.me as usize];
        let radius_px = ctx.world.ships[p.kind.index()].radius_pixels();
        let map = super::map::ZMap::new(&ctx.world.map);
        let tick = ctx.tick();
        let (graph, search) = ctx.cache.zero_graph(&ctx.world.map, radius_px);
        let bot = &mut *ctx.bot;
        match bot
            .mover
            .go_to(&me, map, graph, search, target, tick, &mut bot.steering)
        {
            Some(()) => Success,
            None => Failure,
        }
    }
}
impl BehaviorNode for GoToNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let target = match self.key {
            Some(k) => match ctx.bb.value::<Vector2f>(k) {
                Some(v) => v,
                None => return Failure,
            },
            None => self.position,
        };
        GoToNode::run(ctx, target)
    }
}

/// `WaypointNode(waypoints_key, index_key, position_key, nearby_radius)`.
pub struct WaypointNode(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub f32,
);
impl BehaviorNode for WaypointNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let Some(waypoints) = ctx.bb.value::<Vec<Vector2f>>(self.0) else {
            return Failure;
        };
        if waypoints.is_empty() {
            return Failure;
        }
        let mut index: usize = ctx.bb.value_or(self.1, 0usize);
        if index >= waypoints.len() {
            index = 0;
        }
        let mut target = waypoints[index];
        if s.position.distance_sq(target) <= self.3 * self.3 {
            index = (index + 1) % waypoints.len();
            target = waypoints[index];
        }
        ctx.bb.set(self.2, target);
        ctx.bb.set(self.1, index);
        Success
    }
}

// --------------------------------------------------------------- threat

/// `DodgeIncomingDamage(damage_percent_threshold, distance, minimum_force)`:
/// push sideways off the line of incoming fire. Success (taking over the
/// steering) when the damage coming is too much; otherwise a small push
/// and Failure, so the rest of the tree runs.
pub struct DodgeIncomingDamage(pub f32, pub f32, pub f32);
impl BehaviorNode for DodgeIncomingDamage {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let check_distance = self.1;
        let distance_sq = check_distance * check_distance;
        let ship_radius = ctx.ship_settings(s.ship).radius_pixels() as f32 / 16.0;
        let ext = ship_radius * 2.0;
        let self_bounds = Rectangle::new(s.position - v2(ext, ext), s.position + v2(ext, ext));
        let mut average_direction = Vector2f::default();
        let mut average_origin = Vector2f::default();
        let mut average_damage = 0.0f32;
        let mut count = 0usize;
        let tick = ctx.tick();
        for w in weapons(ctx) {
            if w.frequency == s.frequency {
                continue;
            }
            if w.kind == WeaponType::Repel || w.kind == WeaponType::Decoy {
                continue;
            }
            if w.kind == WeaponType::Burst && !w.burst_active {
                continue;
            }
            if w.position.distance_sq(s.position) > distance_sq {
                continue;
            }
            let is_mine =
                matches!(w.kind, WeaponType::Bomb | WeaponType::ProximityBomb) && w.alternate;
            let rel = w.velocity - s.velocity;
            let direction = normalize(rel);
            let mut check = self_bounds;
            if w.kind == WeaponType::Bomb {
                check = check.grow(v2(6.0 / 16.0, 6.0 / 16.0));
            } else if w.kind == WeaponType::ProximityBomb {
                let prox = (ctx.world.arena.weapons.proximity_distance as f32 + w.level as f32)
                    + 2.0 / 16.0;
                check = check.grow(v2(prox, prox));
            }
            const SLOP_TICKS: u32 = 30;
            let remaining = w.velocity.length()
                * (w.end_tick.wrapping_add(SLOP_TICKS).wrapping_sub(tick) as i32 as f32 / 100.0);
            let (hit, dist) = ray_rect_intersect(w.position, direction, check);
            if hit {
                if dist > remaining && !is_mine {
                    continue;
                }
                let threat = ((check_distance - dist) / (check_distance * 0.7)).clamp(0.0, 1.0);
                let damage = estimated_weapon_damage(ctx, &w) as f32 * threat;
                let mut weighted = direction * threat;
                if average_damage > 0.0 {
                    weighted = weighted * (damage / average_damage);
                }
                let c = count as f32;
                average_direction += (weighted + average_direction * c) / (c + 1.0);
                average_origin += (w.position + average_origin * c) / (c + 1.0);
                average_damage += (damage + c * average_damage) / (c + 1.0);
                count += 1;
            }
        }
        let est_damage = count as f32 * average_damage;
        let new_energy = s.energy - est_damage;
        let damage_percent = est_damage / ctx.max_energy();
        let incoming = normalize(average_direction);
        let ray = Ray::new(average_origin, incoming);
        let closest = ray.closest_position(s.position);
        let side = normalize(s.position - closest);
        let mut force = 10000.0;
        let mut result = Success;
        if damage_percent < self.0 && new_energy > 0.0 {
            force = self.2 + damage_percent * 10.0;
            result = Failure;
        }
        ctx.bot.steering.force = side * force;
        result
    }
}

/// `svs::IncomingDamageQueryNode(distance | distance_key, output_key)`:
/// damage of enemy weapons headed our way.
pub struct IncomingDamageQueryNode {
    pub distance: f32,
    pub distance_key: Option<&'static str>,
    pub output_key: &'static str,
}
pub fn incoming_damage(distance: f32, output_key: &'static str) -> Node {
    n(IncomingDamageQueryNode {
        distance,
        distance_key: None,
        output_key,
    })
}
pub fn incoming_damage_key(distance_key: &'static str, output_key: &'static str) -> Node {
    n(IncomingDamageQueryNode {
        distance: 0.0,
        distance_key: Some(distance_key),
        output_key,
    })
}
impl BehaviorNode for IncomingDamageQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let mut check_distance = self.distance;
        if let Some(k) = self.distance_key {
            let Some(d) = ctx.bb.value::<f32>(k) else {
                return Failure;
            };
            check_distance = d;
        }
        let distance_sq = check_distance * check_distance;
        let ship_radius = ctx.ship_settings(s.ship).radius_pixels() as f32 / 16.0;
        let ext = ship_radius * 2.0;
        let self_bounds = Rectangle::new(s.position - v2(ext, ext), s.position + v2(ext, ext));
        let mut total = 0.0f32;
        let mut links: Vec<u32> = Vec::new();
        for w in weapons(ctx) {
            if w.frequency == s.frequency {
                continue;
            }
            if w.kind == WeaponType::Repel || w.kind == WeaponType::Decoy {
                continue;
            }
            if w.kind == WeaponType::Burst && !w.burst_active {
                continue;
            }
            if w.position.distance_sq(s.position) > distance_sq {
                continue;
            }
            if let Some(l) = w.link_id {
                if links.contains(&l) {
                    continue;
                }
            }
            let rel = w.velocity - s.velocity;
            let mut check = self_bounds;
            if matches!(w.kind, WeaponType::Bomb | WeaponType::ProximityBomb)
                && w.velocity.length_sq() <= 0.0
            {
                check = self_bounds.scale(3.0);
            }
            if ray_rect_intersect(w.position, normalize(rel), check).0 {
                total += estimated_weapon_damage(ctx, &w) as f32;
            }
            if let Some(l) = w.link_id {
                links.push(l);
            }
        }
        ctx.bb.set(self.output_key, total);
        Success
    }
}

/// `svs::DynamicPlayerBoundingBoxQueryNode(player_key, output_key, max_radius_multiplier)`:
/// the target's box, bigger the more energy we have.
pub struct DynamicPlayerBoundingBoxQueryNode(pub &'static str, pub &'static str, pub f32);
impl BehaviorNode for DynamicPlayerBoundingBoxQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(Some(p)) = ctx.bb_player(self.0) else {
            return Failure;
        };
        if p.ship >= SPECTATOR {
            return Failure;
        }
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        let scalar = s.energy / ctx.max_energy();
        let mult = 1.0 + (self.2 - 1.0) * scalar;
        let r = ctx.ship_settings(p.ship).radius_pixels() as f32 / 16.0 * mult;
        ctx.bb.set(
            self.1,
            Rectangle::new(p.position - v2(r, r), p.position + v2(r, r)),
        );
        Success
    }
}

/// `svs::BurstAreaQueryNode`: a wall within 8 tiles on any side.
pub struct BurstAreaQueryNode;
impl BehaviorNode for BurstAreaQueryNode {
    fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
        let Some(s) = ctx.self_player() else {
            return Failure;
        };
        if s.ship >= SPECTATOR {
            return Failure;
        }
        let map = ctx.zmap();
        let freq = s.frequency as u32;
        let has_neighbors = |p: Vector2f| {
            let mut count = 0;
            for y in -1..=1 {
                for x in -1..=1 {
                    if map.is_solid_v(p + v2(x as f32, y as f32), freq) {
                        count += 1;
                    }
                }
            }
            count >= 2
        };
        for d in [v2(-1.0, 0.0), v2(1.0, 0.0), v2(0.0, -1.0), v2(0.0, 1.0)] {
            for i in 0..(8.0f32 + 0.5) as i32 {
                let c = s.position + d * i as f32;
                if map.is_solid_v(c, freq) && has_neighbors(c) {
                    return Success;
                }
            }
        }
        Failure
    }
}
