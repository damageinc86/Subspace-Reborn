//! What a bot can see: only what a player in its ship could see.

use sim::ship::flags;
use sim::world::World;
use sim::UNITS_PER_PIXEL;

/// Half the screen, in pixels: Continuum's 1024 x 768 view.
pub const VIEW_HALF_PX: (i64, i64) = (512, 384);
/// How far the small radar shows ships, in pixels (an approximation of its
/// window at 1024 pixels wide; zone settings will refine it).
pub const RADAR_HALF_PX: i64 = 1_600;

/// Whether `other` is someone `me` should fight: on another frequency, in
/// the game, alive, and not gone.
pub fn is_enemy(world: &World, me: u16, other: u16) -> bool {
    if me == other {
        return false;
    }
    let (Some(a), Some(b)) = (
        world.players.get(me as usize),
        world.players.get(other as usize),
    ) else {
        return false;
    };
    a.frequency != b.frequency && b.in_game && !b.is_dead() && !b.left
}

/// Whether `me` can see `other` right now, as a player would: on screen
/// unless cloaked; on radar unless cloaked or stealthed (X-radar shows
/// stealthed ships, never cloaked ones).
pub fn can_see(world: &World, me: u16, other: u16) -> bool {
    let (Some(a), Some(b)) = (
        world.players.get(me as usize),
        world.players.get(other as usize),
    ) else {
        return false;
    };
    if !b.in_game || b.left {
        return false;
    }
    let status = b.ship.status;
    if status & flags::CLOAK != 0 {
        return false;
    }
    let dx = (b.ship.x - a.ship.x).abs() / UNITS_PER_PIXEL;
    let dy = (b.ship.y - a.ship.y).abs() / UNITS_PER_PIXEL;
    if dx <= VIEW_HALF_PX.0 && dy <= VIEW_HALF_PX.1 {
        return true;
    }
    if dx > RADAR_HALF_PX || dy > RADAR_HALF_PX {
        return false;
    }
    status & flags::STEALTH == 0 || a.ship.status & flags::XRADAR != 0
}

/// Enemies `me` can see, nearest first (ties: lower id first).
pub fn visible_enemies(world: &World, me: u16) -> Vec<u16> {
    let Some(a) = world.players.get(me as usize) else {
        return Vec::new();
    };
    let mut v: Vec<(i128, u16)> = world
        .players
        .iter()
        .filter(|p| is_enemy(world, me, p.id) && can_see(world, me, p.id))
        .map(|p| {
            let (dx, dy) = ((p.ship.x - a.ship.x) as i128, (p.ship.y - a.ship.y) as i128);
            (dx * dx + dy * dy, p.id)
        })
        .collect();
    v.sort();
    v.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use sim::map::TileMap;
    use sim::settings::ShipKind;
    use sim::ship::{flags, Input};
    use sim::world::World;
    use sim::UNITS_PER_PIXEL;

    /// An empty map with players on the given frequencies, all in game,
    /// then moved to the given pixel positions.
    pub(crate) fn world_with(players: &[(u16, (i64, i64))]) -> World {
        let mut w = World::new(TileMap::empty());
        for &(f, _) in players {
            w.add_player(ShipKind::Warbird, f);
        }
        w.step(&vec![Input::NONE; players.len()]);
        for (i, &(_, (x, y))) in players.iter().enumerate() {
            let s = &mut w.players[i].ship;
            s.x = x * UNITS_PER_PIXEL;
            s.y = y * UNITS_PER_PIXEL;
            s.vx = 0;
            s.vy = 0;
        }
        w
    }

    #[test]
    fn same_frequency_is_never_an_enemy() {
        let w = world_with(&[(0, (8000, 8000)), (0, (8100, 8000)), (1, (8200, 8000))]);
        assert!(!is_enemy(&w, 0, 1));
        assert!(!is_enemy(&w, 1, 0));
        assert!(is_enemy(&w, 1, 2));
        assert!(!is_enemy(&w, 1, 1));
        assert_eq!(visible_enemies(&w, 0), vec![2]);
    }

    #[test]
    fn cloaked_enemy_on_screen_is_hidden() {
        let mut w = world_with(&[(0, (8000, 8000)), (1, (8100, 8000))]);
        assert!(can_see(&w, 0, 1));
        w.players[1].ship.status |= flags::CLOAK;
        assert!(!can_see(&w, 0, 1));
        // X-radar does not reveal cloak.
        w.players[0].ship.status |= flags::XRADAR;
        assert!(!can_see(&w, 0, 1));
    }

    #[test]
    fn stealthed_enemy_off_screen_is_hidden_unless_xradar() {
        // 800 px away: off screen (512 wide half), inside radar range.
        let mut w = world_with(&[(0, (8000, 8000)), (1, (8800, 8000))]);
        assert!(can_see(&w, 0, 1));
        w.players[1].ship.status |= flags::STEALTH;
        assert!(!can_see(&w, 0, 1));
        w.players[0].ship.status |= flags::XRADAR;
        assert!(can_see(&w, 0, 1));
        // On screen, stealth alone does not hide a ship.
        let mut w = world_with(&[(0, (8000, 8000)), (1, (8100, 8000))]);
        w.players[1].ship.status |= flags::STEALTH;
        assert!(can_see(&w, 0, 1));
    }

    #[test]
    fn far_enemy_beyond_radar_is_hidden() {
        let w = world_with(&[(0, (2000, 2000)), (1, (2000 + RADAR_HALF_PX + 50, 2000))]);
        assert!(!can_see(&w, 0, 1));
    }

    #[test]
    fn dead_or_left_players_are_not_enemies() {
        let mut w = world_with(&[(0, (8000, 8000)), (1, (8100, 8000)), (1, (8200, 8000))]);
        w.players[1].enter_delay = 100; // dead
        w.remove_player(2);
        assert!(!is_enemy(&w, 0, 1));
        assert!(!is_enemy(&w, 0, 2));
        assert!(visible_enemies(&w, 0).is_empty());
    }

    #[test]
    fn sorted_by_distance() {
        let w = world_with(&[
            (0, (8000, 8000)),
            (1, (8300, 8000)),
            (1, (8100, 8000)),
            (2, (8000, 8200)),
        ]);
        assert_eq!(visible_enemies(&w, 0), vec![2, 3, 1]);
    }
}
