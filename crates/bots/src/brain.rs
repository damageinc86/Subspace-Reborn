//! One bot's brain: its tree, its memory and its dice.

use crate::behaviours::Behaviour;
use crate::path::Pathfinder;
use crate::reach::Reach;
use crate::sector::FlagRoom;
use crate::skill::Skill;
use crate::steer::{steer, Wish};
use crate::tree::{Blackboard, Ctx, Node};
use crate::zero::map::ZMap;
use crate::zero::path::{Graph as ZGraph, Search as ZSearch};
use crate::zero::steering::Me;
use sim::map::TileMap;
use sim::rng::VieRng;
use sim::ship::Input;
use sim::world::World;

/// One bot's brain.
pub struct Brain {
    pub behaviour: Option<Behaviour>,
    pub skill: Skill,
    tree: Node,
    pub bb: Blackboard,
    rng: VieRng,
}

impl Brain {
    /// A brain running a built-in behaviour. `seed` makes its dice repeat.
    pub fn new(behaviour: Behaviour, skill: Skill, seed: i32) -> Self {
        let mut b = Self::with_tree(behaviour.tree(), skill, seed);
        b.behaviour = Some(behaviour);
        b
    }

    /// A brain running any tree (for tests and future custom behaviours).
    pub fn with_tree(tree: Node, skill: Skill, seed: i32) -> Self {
        Self {
            behaviour: None,
            skill,
            tree,
            bb: Blackboard::default(),
            rng: VieRng::new(seed),
        }
    }

    /// Decide this tick's keys for player `me`. Nothing while the ship is
    /// dead, gone or not on the map.
    pub fn think(&mut self, world: &World, me: u16, cache: &mut MapCache) -> Input {
        let Some(p) = world.players.get(me as usize) else {
            return Input::NONE;
        };
        if p.left || !p.in_game || p.is_dead() {
            self.bb.was_alive = false;
            return Input::NONE;
        }
        if !self.bb.was_alive {
            // A new life somewhere else: a turret's post, paths and wanted
            // toggles belong to the old one.
            self.bb.was_alive = true;
            self.bb.goal = None;
            self.bb.path.clear();
            self.bb.path_goal = None;
            self.bb.mover.path.clear();
            self.bb.roam_to = None;
            self.bb.dodge_to = None;
            self.bb.want_multifire = None;
            self.bb.want_antiwarp = None;
        }
        if let Some(m) = Me::read(world, me) {
            self.bb.mover.observe(world, &m);
        }
        for t in self.bb.timers.iter_mut() {
            *t = t.saturating_sub(1);
        }
        self.bb.wish = Wish::default();
        let mut ctx = Ctx {
            world,
            me,
            bb: &mut self.bb,
            rng: &mut self.rng,
            skill: self.skill,
            cache,
        };
        self.tree.run(&mut ctx);
        let me_now = Me::read(world, me);
        steer(&p.ship, me_now.as_ref(), &self.bb.wish)
    }
}

/// Map knowledge shared by every bot in an arena: reach and a path finder
/// per ship radius, built when first needed.
#[derive(Default)]
pub struct MapCache {
    entries: Vec<(i64, Reach, Pathfinder)>,
    /// The flag room, worked out once (`None` inside: the map has none).
    flag_room: Option<Option<FlagRoom>>,
    /// Path searches done this tick (the runner resets it each tick).
    /// zero has no such limit and neither do its paths here; kept for the
    /// counters tests and the runner reset.
    pub searches: u32,
    /// zero's path graphs, one per ship radius (pixels), and the search
    /// scratch they share.
    zero: Vec<(i64, ZGraph)>,
    search: Option<Box<ZSearch>>,
}

impl MapCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// The map's Trench Wars flag room, if it has one.
    pub fn flag_room(&mut self, map: &TileMap) -> Option<&FlagRoom> {
        self.flag_room
            .get_or_insert_with(|| crate::sector::flag_room(map))
            .as_ref()
    }

    /// zero's path graph for ships of `radius_px` pixels (built when first
    /// asked for), with the search scratch, doors brought up to date.
    pub fn zero_graph(&mut self, map: &TileMap, radius_px: i64) -> (&mut ZGraph, &mut ZSearch) {
        let z = ZMap::new(map);
        let i = match self.zero.iter().position(|e| e.0 == radius_px) {
            Some(i) => i,
            None => {
                self.zero
                    .push((radius_px, ZGraph::build(z, radius_px as f32 / 16.0)));
                self.zero.len() - 1
            }
        };
        let graph = &mut self.zero[i].1;
        graph.sync_doors(z);
        let search = self.search.get_or_insert_with(Default::default);
        (graph, search)
    }

    /// Reach and path finder for ships of `radius_px` pixels.
    pub fn for_radius(&mut self, map: &TileMap, radius_px: i64) -> (&Reach, &mut Pathfinder) {
        let i = match self.entries.iter().position(|e| e.0 == radius_px) {
            Some(i) => i,
            None => {
                self.entries.push((
                    radius_px,
                    Reach::build(map, radius_px),
                    Pathfinder::new(radius_px),
                ));
                self.entries.len() - 1
            }
        };
        let e = &mut self.entries[i];
        (&e.1, &mut e.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::Skill;
    use crate::tree::{leaf, Ctx, Status};
    use sim::settings::ShipKind;
    use sim::ship::Input;
    use sim::world::World;

    fn repel_on_tick_5(c: &mut Ctx) -> Status {
        if c.world.tick == 5 {
            c.bb.wish.press.repel = true;
        }
        Status::Success
    }

    fn always_fire(c: &mut Ctx) -> Status {
        c.bb.wish.fire_bullet = true;
        Status::Success
    }

    fn world() -> World {
        let mut w = World::new(TileMap::empty());
        w.add_player(ShipKind::Warbird, 0);
        w.step(&[Input::NONE]);
        w
    }

    #[test]
    fn bots_replan_when_doors_change() {
        // A wall of doors across the map. Reach counts doors as passable
        // (built once); routes follow the doors as they are now.
        let mut map = sim::map::TileMap::empty();
        for y in 0..1024 {
            map.set(520, y, 162);
        }
        let mut cache = MapCache::new();
        let (left, right) = ((500, 500), (540, 500));
        let (reach, finder) = cache.for_radius(&map, 14);
        assert!(reach.connected(left, right));
        assert_eq!(finder.find(&map, reach, left, right), None, "doors shut");
        map.doors_closed = 0; // all open: no rebuild needed
        let (reach, finder) = cache.for_radius(&map, 14);
        assert!(finder.find(&map, reach, left, right).is_some());
        map.doors_closed = 0b10; // only type 1 shut: type 0 is open
        let (reach, finder) = cache.for_radius(&map, 14);
        assert!(finder.find(&map, reach, left, right).is_some());
    }

    #[test]
    fn press_lasts_one_tick() {
        let mut w = world();
        let mut b = Brain::with_tree(leaf(repel_on_tick_5), Skill::Normal, 1);
        let mut cache = MapCache::new();
        while w.tick < 7 {
            let i = b.think(&w, 0, &mut cache);
            assert_eq!(i.repel, w.tick == 5, "tick {}", w.tick);
            w.step(&[i]);
        }
    }

    #[test]
    fn dead_bot_thinks_nothing() {
        let mut w = world();
        let mut b = Brain::with_tree(leaf(always_fire), Skill::Normal, 1);
        let mut cache = MapCache::new();
        assert!(b.think(&w, 0, &mut cache).bullet);
        w.players[0].enter_delay = 50;
        assert_eq!(b.think(&w, 0, &mut cache), Input::NONE);
        w.players[0].enter_delay = 0;
        w.remove_player(0);
        assert_eq!(b.think(&w, 0, &mut cache), Input::NONE);
        assert_eq!(b.think(&w, 9, &mut cache), Input::NONE);
    }

    #[test]
    fn timers_count_down() {
        let w = world();
        let mut b = Brain::with_tree(leaf(always_fire), Skill::Normal, 1);
        b.bb.set_timer(crate::tree::Timer::Defense, 3);
        let mut cache = MapCache::new();
        b.think(&w, 0, &mut cache);
        assert_eq!(b.bb.timer(crate::tree::Timer::Defense), 2);
    }
}
