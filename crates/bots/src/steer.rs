//! Turning a bot's wishes ("face there", "go there", "fire") into the
//! keys a player would press.

use crate::maths::{direction_to, turn_steps};
use sim::settings::ShipSettings;
use sim::ship::{Input, Ship};

/// One-shot keys and toggles a bot wants pressed this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    pub repel: bool,
    pub burst: bool,
    pub warp: bool,
    pub portal: bool,
    pub multifire: bool,
    pub antiwarp: bool,
}

/// What a bot's tree wants this tick. The default does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    /// Facing to turn to (rotation units).
    pub face: Option<i64>,
    /// Point to fly toward (position units).
    pub move_to: Option<(i64, i64)>,
    /// Fly away from `move_to` instead (backward thrust).
    pub away: bool,
    pub afterburner: bool,
    pub fire_bullet: bool,
    pub fire_bomb: bool,
    pub press: Press,
    /// Press F7 with this player selected (attach; while attached it
    /// detaches instead).
    pub attach: Option<u16>,
    /// Lay a mine (the mine key).
    pub lay_mine: bool,
    /// Come to rest on this point (position units): steer by the
    /// difference between the velocity we want and the one we have, so the
    /// ship can line up in a gap barely wider than itself. Overrides
    /// `move_to` and `face`.
    pub arrive: Option<(i64, i64)>,
}

/// Ticks `arrive` takes to close the distance (the wanted speed is the
/// distance over this), and the fastest it wants to go (units per tick).
const ARRIVE_TICKS: i64 = 40;
const ARRIVE_TOP_SPEED: i64 = 1_200;
/// Velocity differences below this (units per tick) need no thrust.
const ARRIVE_SLACK: i64 = 40;

/// Turn and thrust to bring our velocity to the one that takes us to rest
/// on `p`: face the difference (or its opposite, whichever is nearer, and
/// thrust backward then), thrusting only when lined up within 36 degrees.
fn arrive(ship: &Ship, p: (i64, i64), input: &mut Input) {
    let (ex, ey) = (p.0 - ship.x, p.1 - ship.y);
    let clamp = |v: i64| v.clamp(-ARRIVE_TOP_SPEED, ARRIVE_TOP_SPEED);
    let (wx, wy) = (clamp(ex / ARRIVE_TICKS), clamp(ey / ARRIVE_TICKS));
    let (dx, dy) = (wx - ship.vx, wy - ship.vy);
    if dx.abs().max(dy.abs()) < ARRIVE_SLACK {
        return;
    }
    let ahead = direction_to(dx, dy);
    let behind = (ahead + 20_000).rem_euclid(40_000);
    let (face, backward) = if turn_steps(ship.rotation, ahead).abs() <= 10_000 {
        (ahead, false)
    } else {
        (behind, true)
    };
    let d = turn_steps(ship.rotation, face);
    let half = (ship.rotation_rate as i64 / 2).max(1);
    input.right = d > half;
    input.left = d < -half;
    if d.abs() <= 4_000 {
        input.forward = !backward;
        input.backward = backward;
    }
}

/// The keys that carry out `wish` for this ship this tick.
pub fn steer(ship: &Ship, settings: &ShipSettings, wish: &Wish) -> Input {
    let mut input = Input::NONE;
    if let Some(p) = wish.arrive {
        arrive(ship, p, &mut input);
    }
    let toward = wish
        .move_to
        .filter(|_| wish.arrive.is_none())
        .map(|(x, y)| (x - ship.x, y - ship.y));
    let face = wish
        .face
        .filter(|_| wish.arrive.is_none())
        .or_else(|| toward.map(|(dx, dy)| direction_to(dx, dy)));
    if let Some(face) = face {
        // Turn unless within half a tick's turn (stops shaking back and forth).
        let half = (ship.rotation_rate as i64 / 2).max(1);
        let d = turn_steps(ship.rotation, face);
        input.right = d > half;
        input.left = d < -half;
    }
    if let Some((dx, dy)) = toward {
        let radius = settings.radius_pixels().max(1) * sim::UNITS_PER_PIXEL;
        let far =
            (dx as i128 * dx as i128 + dy as i128 * dy as i128) > (radius as i128 * radius as i128);
        if wish.away {
            input.backward = true;
        } else if far {
            let off = turn_steps(ship.rotation, direction_to(dx, dy)).abs();
            if off <= 10_000 {
                input.forward = true;
            } else {
                input.backward = true;
            }
        }
    }
    // Afterburner only with energy to spare (a quarter or more), so a bot
    // never drains itself to nothing by burning.
    input.afterburner =
        wish.afterburner && (input.forward || input.backward) && ship.energy > ship.max_energy / 4;
    input.bullet = wish.fire_bullet;
    input.bomb = wish.fire_bomb;
    let p = wish.press;
    input.repel = p.repel;
    input.burst = p.burst;
    input.warp = p.warp;
    input.portal = p.portal;
    input.multifire = p.multifire;
    input.antiwarp = p.antiwarp;
    input.attach = wish.attach;
    input.mine = wish.lay_mine;
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::settings::{ShipKind, ShipSettings};
    use sim::ship::Ship;
    use sim::UNITS_PER_PIXEL;

    fn ship(rotation: i64) -> (Ship, ShipSettings) {
        let s = ShipSettings::svs(ShipKind::Warbird);
        let mut sh = Ship::spawn(&s, 8000, 8000);
        sh.rotation = rotation;
        (sh, s)
    }

    #[test]
    fn steer_turns_shortest_way() {
        let (sh, s) = ship(39_000);
        let i = steer(
            &sh,
            &s,
            &Wish {
                face: Some(1_000),
                ..Default::default()
            },
        );
        assert!(i.right && !i.left);
        let (sh, s) = ship(1_000);
        let i = steer(
            &sh,
            &s,
            &Wish {
                face: Some(39_000),
                ..Default::default()
            },
        );
        assert!(i.left && !i.right);
        // Already facing it: no turn.
        let (sh, s) = ship(10_000);
        let i = steer(
            &sh,
            &s,
            &Wish {
                face: Some(10_050),
                ..Default::default()
            },
        );
        assert!(!i.left && !i.right);
    }

    #[test]
    fn steer_thrusts_toward_point_ahead() {
        let (sh, s) = ship(10_000); // facing right
        let ahead = (sh.x + 300 * UNITS_PER_PIXEL, sh.y);
        let i = steer(
            &sh,
            &s,
            &Wish {
                move_to: Some(ahead),
                face: Some(10_000),
                ..Default::default()
            },
        );
        assert!(i.forward && !i.backward);
        let behind = (sh.x - 300 * UNITS_PER_PIXEL, sh.y);
        let i = steer(
            &sh,
            &s,
            &Wish {
                move_to: Some(behind),
                face: Some(10_000),
                ..Default::default()
            },
        );
        assert!(i.backward && !i.forward);
    }

    #[test]
    fn backs_off_when_away() {
        let (sh, s) = ship(10_000);
        let ahead = (sh.x + 300 * UNITS_PER_PIXEL, sh.y);
        let i = steer(
            &sh,
            &s,
            &Wish {
                move_to: Some(ahead),
                away: true,
                face: Some(10_000),
                ..Default::default()
            },
        );
        assert!(i.backward && !i.forward);
    }

    #[test]
    fn steer_no_afterburner_when_low_energy() {
        let (mut sh, s) = ship(10_000);
        let ahead = (sh.x + 300 * UNITS_PER_PIXEL, sh.y);
        let w = Wish {
            move_to: Some(ahead),
            afterburner: true,
            ..Default::default()
        };
        assert!(steer(&sh, &s, &w).afterburner);
        sh.energy = sh.max_energy / 5;
        assert!(!steer(&sh, &s, &w).afterburner);
    }

    #[test]
    fn copies_fire_and_press() {
        let (sh, s) = ship(0);
        let w = Wish {
            fire_bullet: true,
            fire_bomb: true,
            press: Press {
                repel: true,
                warp: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let i = steer(&sh, &s, &w);
        assert!(i.bullet && i.bomb && i.repel && i.warp && !i.burst);
    }
}
