//! Translated from zero's `zero/HeuristicEnergyTracker.cpp/.h`
//! (plushmonkey, MIT licence; see THIRD_PARTY_NOTICES.md): guessing other
//! players' energy, since the server never tells a bot. Recharge each tick,
//! minus what they spend firing and what hits them; reset to full on
//! entering, changing ship or dying. Trench Wars uses the "Maximum"
//! estimate (`TwController::CreateBehaviors`).
//!
//! zero hears game events; here they come from `World::events`, read once
//! per tick after the world stepped.

use super::math::*;
use super::steering::to_tiles;
use sim::rng::VieRng;
use sim::weapon::WeaponKind;
use sim::world::{Event, World};
use std::collections::HashMap;

/// `EnergyHeuristicType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnergyHeuristicType {
    None,
    Initial,
    #[default]
    Maximum,
    Average,
}

#[derive(Clone, Copy, Debug, Default)]
struct Data {
    energy: f32,
    emp_ticks: u32,
}

/// `HeuristicEnergyTracker`.
#[derive(Clone, Debug, Default)]
pub struct EnergyTracker {
    pub estimate_type: EnergyHeuristicType,
    last_tick_time: u32,
    data: HashMap<u16, Data>,
    /// Each player's ship as last seen (None: not in a ship), to notice
    /// zero's enter and ship-change events.
    seen: HashMap<u16, Option<usize>>,
}

fn ship_of(world: &World, id: u16) -> Option<usize> {
    let p = world.players.get(id as usize)?;
    (!p.left && p.in_game && !p.spectating).then(|| p.kind.index())
}

impl EnergyTracker {
    fn estimated_energy(&self, world: &World, ship: usize) -> f32 {
        let s = &world.ships[ship];
        match self.estimate_type {
            EnergyHeuristicType::Initial => s.initial_energy as f32,
            EnergyHeuristicType::Maximum => s.maximum_energy as f32,
            _ => (s.initial_energy as f32 + s.maximum_energy as f32) / 2.0,
        }
    }

    fn estimated_recharge(&self, world: &World, ship: usize) -> f32 {
        let s = &world.ships[ship];
        match self.estimate_type {
            EnergyHeuristicType::Initial => s.initial_recharge as f32,
            EnergyHeuristicType::Maximum => s.maximum_recharge as f32,
            _ => (s.initial_recharge as f32 + s.maximum_recharge as f32) / 2.0,
        }
    }

    fn reset(&mut self, world: &World, id: u16, ship: usize) {
        let e = self.estimated_energy(world, ship);
        let d = self.data.entry(id).or_default();
        d.energy = e;
        d.emp_ticks = 0;
    }

    /// The world's events since last tick, then `Update` (recharge).
    pub fn update(&mut self, world: &World, rng: &mut VieRng) {
        if self.estimate_type == EnergyHeuristicType::None {
            self.last_tick_time = world.tick;
            return;
        }
        // `PlayerEnterEvent` / `PlayerFreqAndShipChangeEvent`.
        for p in &world.players {
            let now = ship_of(world, p.id);
            let before = self.seen.insert(p.id, now).flatten();
            if let Some(ship) = now {
                if before != Some(ship) {
                    self.reset(world, p.id, ship);
                }
            }
        }
        for e in &world.events {
            match e {
                Event::Fired { player, kind } => self.on_fire(world, *player, kind),
                Event::Explosion(x) => self.on_hit(
                    world,
                    &x.kind,
                    x.x,
                    x.y,
                    x.owner,
                    x.hit_player,
                    x.remaining_ticks,
                    rng,
                ),
                // `PlayerDeathEvent`.
                Event::Killed { player, .. } => {
                    if let Some(ship) = world.players.get(*player as usize).map(|p| p.kind.index())
                    {
                        self.reset(world, *player, ship);
                    }
                }
                _ => {}
            }
        }
        // `Update`.
        let current = world.tick;
        let mut ticks = current.wrapping_sub(self.last_tick_time) as i32;
        if ticks > 1000 {
            ticks = 1000;
        }
        while ticks > 0 {
            for p in &world.players {
                let Some(ship) = ship_of(world, p.id) else {
                    continue;
                };
                let recharge = self.estimated_recharge(world, ship) / 1000.0;
                let max = self.estimated_energy(world, ship);
                let d = self.data.entry(p.id).or_default();
                if d.emp_ticks > 0 {
                    d.emp_ticks -= 1;
                    if d.emp_ticks > 0 {
                        continue;
                    }
                }
                if d.energy < 0.0 {
                    d.energy = 0.0;
                }
                d.energy += recharge;
                if d.energy > max {
                    d.energy = max;
                }
            }
            ticks -= 1;
            self.last_tick_time = current;
        }
    }

    /// `GetEnergy`: `known` is the energy the game told us (0 = unknown).
    pub fn energy(&self, id: u16, known: f32) -> f32 {
        if known > 0.0 {
            return known;
        }
        if self.estimate_type == EnergyHeuristicType::None {
            return 0.0;
        }
        self.data.get(&id).map_or(0.0, |d| d.energy)
    }

    /// `HandleEvent(WeaponFireEvent)`.
    fn on_fire(&mut self, world: &World, player: u16, kind: &WeaponKind) {
        let Some(ship) = ship_of(world, player) else {
            return;
        };
        let s = &world.ships[ship].weapons;
        let cost: u32 = match kind {
            WeaponKind::Bullet(b) | WeaponKind::BouncingBullet(b) => {
                if b.multi {
                    s.multi_fire_energy as u32 * (b.level as u32 + 1)
                } else {
                    s.bullet_fire_energy as u32 * (b.level as u32 + 1)
                }
            }
            WeaponKind::Bomb(b) | WeaponKind::ProximityBomb(b) => {
                if b.mine {
                    s.mine_fire_energy as u32 + s.mine_fire_energy_upgrade as u32 * b.level as u32
                } else {
                    s.bomb_fire_energy as u32 + s.bomb_fire_energy_upgrade as u32 * b.level as u32
                }
            }
            _ => 0,
        };
        self.data.entry(player).or_default().energy -= cost as f32;
    }

    /// `HandleEvent(WeaponHitEvent)`.
    #[allow(clippy::too_many_arguments)]
    fn on_hit(
        &mut self,
        world: &World,
        kind: &WeaponKind,
        x: i64,
        y: i64,
        owner: u16,
        target: Option<u16>,
        remaining_ticks: u32,
        rng: &mut VieRng,
    ) {
        let a = &world.arena.weapons;
        let position = to_tiles(x, y);
        let mut damage: i32 = 0;
        let bullet = |level: u8, shrap: bool| -> i32 {
            if shrap {
                let duration = a.bullet_alive_time - remaining_ticks as i32;
                if duration <= 25 {
                    (a.inactive_shrap_damage / 1000) * level as i32
                } else {
                    let m = a.shrapnel_damage_percent as f32 / 1000.0;
                    let d = a.bullet_damage_level / 1000
                        + (a.bullet_damage_upgrade / 1000) * level as i32;
                    (d as f32 * m) as i32
                }
            } else {
                a.bullet_damage_level / 1000 + (a.bullet_damage_upgrade / 1000) * level as i32
            }
        };
        match kind {
            WeaponKind::Bomb(b) | WeaponKind::ProximityBomb(b) | WeaponKind::Thor(b) => {
                let thor = matches!(kind, WeaponKind::Thor(_));
                for p in &world.players {
                    let report = bomb_damage(world, b.level, b.emp, thor, position, owner, p.id);
                    if report.0 > 0 {
                        let d = self.data.entry(p.id).or_default();
                        d.energy -= report.0 as f32;
                        if report.1 > d.emp_ticks {
                            d.emp_ticks = report.1;
                        }
                    }
                }
            }
            WeaponKind::Bullet(b) | WeaponKind::BouncingBullet(b) => {
                damage = bullet(b.level, false)
            }
            WeaponKind::Shrapnel { level, .. } => damage = bullet(*level, true),
            WeaponKind::Burst { .. } => damage = a.burst_damage_level / 1000,
            _ => {}
        }
        let rand_kind = matches!(
            kind,
            WeaponKind::Bullet(_)
                | WeaponKind::BouncingBullet(_)
                | WeaponKind::Shrapnel { .. }
                | WeaponKind::Burst { .. }
        );
        if !a.exact_damage && rand_kind {
            let r = (rng.next().wrapping_mul(1000)) % ((damage * damage + 1).max(1) as u32);
            damage = (r as f32).sqrt() as i32;
        }
        if let Some(t) = target {
            if damage > 0 {
                self.data.entry(t).or_default().energy -= damage as f32;
            }
        }
    }
}

/// `GetBombDamage` (zero's heuristic): damage and EMP ticks a bomb
/// exploding at `position` does to player `id`.
fn bomb_damage(
    world: &World,
    level: u8,
    emp: bool,
    thor: bool,
    position: Vector2f,
    owner: u16,
    id: u16,
) -> (i32, u32) {
    let a = &world.arena.weapons;
    let (Some(player), Some(shooter)) = (
        world.players.get(id as usize),
        world.players.get(owner as usize),
    ) else {
        return (0, 0);
    };
    if ship_of(world, id).is_none() || ship_of(world, owner).is_none() {
        return (0, 0);
    }
    let mut bomb_dmg = a.bomb_damage_level;
    let mut lvl = level as i32;
    if thor {
        bomb_dmg = bomb_dmg + bomb_dmg * level as i32 * level as i32;
        lvl = 3 + level as i32;
    }
    bomb_dmg /= 1000;
    if emp {
        bomb_dmg = (bomb_dmg as f32 * (a.ebomb_damage_percent as f32 / 1000.0)) as i32;
    }
    if world.ships[shooter.kind.index()].weapons.bomb_bounce_count > 0 {
        bomb_dmg = (bomb_dmg as f32 * (a.bouncing_bomb_damage_percent as f32 / 1000.0)) as i32;
    }
    let pp = to_tiles(player.ship.x, player.ship.y);
    let delta = v2((position.x - pp.x).abs(), (position.y - pp.y).abs()) * 16.0;
    let explode_pixels = (a.bomb_explode_pixels as i32 + a.bomb_explode_pixels as i32 * lvl) as f32;
    let mut damage = 0i32;
    let mut emp_ticks = 0u32;
    if delta.length_sq() < explode_pixels * explode_pixels {
        let mut distance = delta.length() - 2.0;
        if distance < 0.0 {
            distance = 0.0;
        }
        damage = ((explode_pixels - distance) * (bomb_dmg as f32 / explode_pixels)) as i32;
        if id != owner {
            let sp = to_tiles(shooter.ship.x, shooter.ship.y);
            let sd = v2((position.x - sp.x).abs(), (position.y - sp.y).abs()) * 16.0;
            let shooter_distance = sd.length();
            if shooter_distance < explode_pixels {
                damage -= (((bomb_dmg as f32 / explode_pixels)
                    * (explode_pixels - shooter_distance))
                    / 2.0) as i32;
                if damage < 0 {
                    damage = 0;
                }
            }
        }
        if emp && damage > 0 && id != owner {
            let tile = world.map.get(pp.x as i64, pp.y as i64);
            if tile != sim::map::TILE_SAFE && bomb_dmg != 0 {
                emp_ticks = ((a.ebomb_shutdown_time as i32 * damage) / bomb_dmg) as u32;
            }
        }
    }
    (damage, emp_ticks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::settings::ShipKind;
    use sim::ship::Input;

    #[test]
    fn starts_full_recharges_and_drops_on_fire() {
        let mut w = World::new(sim::map::TileMap::empty());
        w.add_player(ShipKind::Warbird, 0);
        w.add_player(ShipKind::Warbird, 1);
        w.step(&[Input::NONE, Input::NONE]);
        let mut t = EnergyTracker::default();
        let mut rng = VieRng::new(1);
        t.update(&w, &mut rng);
        let max = w.ships[0].maximum_energy as f32;
        assert_eq!(t.energy(1, 0.0), max);
        // Known energy wins.
        assert_eq!(t.energy(1, 12.0), 12.0);
        // Player 1 fires: the estimate drops by the bullet cost.
        let fire = Input {
            bullet: true,
            ..Input::NONE
        };
        w.step(&[Input::NONE, fire]);
        t.update(&w, &mut rng);
        let cost = w.ships[0].weapons.bullet_fire_energy as f32;
        if w.events
            .iter()
            .any(|e| matches!(e, Event::Fired { player: 1, .. }))
        {
            let recharge = w.ships[0].maximum_recharge as f32 / 1000.0;
            assert!((t.energy(1, 0.0) - (max - cost + recharge).min(max)).abs() < 1e-3);
        }
    }
}
