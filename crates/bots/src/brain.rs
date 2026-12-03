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
use crate::zero::trench::TrenchWars;
use sim::map::TileMap;
use sim::rng::VieRng;
use sim::ship::Input;
use sim::world::World;
use std::sync::Arc;

/// One bot's brain.
pub struct Brain {
    pub behaviour: Option<Behaviour>,
    /// zero's own basing bot (Trench Wars base behaviours), when this is
    /// one.
    pub zero: Option<ZeroBrain>,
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
        if behaviour.is_zero_basing() {
            b.zero = Some(ZeroBrain::new());
        }
        b
    }

    /// A brain running any tree (for tests and future custom behaviours).
    pub fn with_tree(tree: Node, skill: Skill, seed: i32) -> Self {
        Self {
            behaviour: None,
            zero: None,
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
        if let Some(z) = self.zero.as_mut() {
            return z.think(world, me, cache, &mut self.rng);
        }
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

/// One zero basing bot: its tree (with the tree's own memory), its
/// blackboard and its bot controller (zero's `ZeroBot` + `BotController`).
pub struct ZeroBrain {
    tree: crate::zero::behavior::Node,
    pub bb: crate::zero::behavior::Blackboard,
    pub bot: crate::zero::behavior::BotController,
    initialized: bool,
    was_alive: bool,
}

impl Default for ZeroBrain {
    fn default() -> Self {
        Self::new()
    }
}

impl ZeroBrain {
    pub fn new() -> Self {
        let mut bot = crate::zero::behavior::BotController::default();
        // Trench Wars: every door change drops the path
        // (`TrenchWars::HandleEvent(DoorToggleEvent)`).
        bot.mover.clear_on_doors = true;
        Self {
            tree: crate::zero::basing::tree(),
            bb: Default::default(),
            bot,
            initialized: false,
            was_alive: false,
        }
    }

    /// `ZeroBot::Update` + `BotController::Update` for one tick: keys
    /// cleared, events heard, the energy guesses brought up to date, the
    /// tree run, then the actuator turns the steering into movement keys.
    pub fn think(
        &mut self,
        world: &World,
        me: u16,
        cache: &mut MapCache,
        rng: &mut VieRng,
    ) -> Input {
        use crate::zero::behavior::ExecuteContext;
        self.bot.last_input = self.bot.input;
        self.bot.input = Input::NONE;
        self.bot.steering.reset();
        let Some(p) = world.players.get(me as usize) else {
            return Input::NONE;
        };
        if p.left || !p.in_game || p.is_dead() {
            self.was_alive = false;
            self.bot.energy.update(world, rng);
            return Input::NONE;
        }
        if !self.was_alive {
            // `SpawnEvent`: hold off 50 ticks.
            self.was_alive = true;
            self.bb.set(
                crate::zero::basing::SPAWN_EXECUTE_COOLDOWN_KEY,
                world.tick.wrapping_add(50),
            );
        }
        let radius_px = world.ships[p.kind.index()].radius_pixels();
        let tw = cache.zero_tw(world, radius_px);
        if let Some(m) = Me::read(world, me) {
            self.bot.mover.observe(world, &m);
        }
        self.bot.energy.update(world, rng);
        let mut ctx = ExecuteContext {
            bb: &mut self.bb,
            world,
            me,
            bot: &mut self.bot,
            cache,
            tw,
            rng,
            dt: 0.01,
        };
        if !self.initialized {
            crate::zero::basing::on_initialize(&mut ctx);
            self.initialized = true;
        }
        self.tree.execute(&mut ctx);
        let mut input = self.bot.input;
        if let Some(m) = Me::read(world, me) {
            crate::zero::steering::actuate(&m, &self.bot.steering, &mut input);
        }
        self.bot.input = input;
        input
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
    zero: Vec<(i64, ZGraph, Option<Arc<TrenchWars>>)>,
    search: Option<Box<ZSearch>>,
    /// The arena's `DoorMode`, for Trench Wars' flag room (set by
    /// [`MapCache::zero_tw`]).
    door_mode: i16,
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
        let i = self.zero_index(map, radius_px);
        let graph = &mut self.zero[i].1;
        graph.sync_doors(ZMap::new(map));
        let search = self.search.get_or_insert_with(Default::default);
        (graph, search)
    }

    /// Index of the graph for `radius_px`, built (with the Trench Wars
    /// zone's picture of the map, as zero builds it on joining) if new.
    fn zero_index(&mut self, map: &TileMap, radius_px: i64) -> usize {
        if let Some(i) = self.zero.iter().position(|e| e.0 == radius_px) {
            return i;
        }
        let z = ZMap::new(map);
        let mut graph = ZGraph::build(z, radius_px as f32 / 16.0);
        let search = self.search.get_or_insert_with(Default::default);
        let tw = TrenchWars::build(map, &mut graph, search, self.door_mode).map(Arc::new);
        self.zero.push((radius_px, graph, tw));
        self.zero.len() - 1
    }

    /// zero's Trench Wars picture of the map for ships of `radius_px`
    /// (`None`: the map hasn't Trench Wars' 1 or 3 flags).
    pub fn zero_tw(
        &mut self,
        world: &sim::world::World,
        radius_px: i64,
    ) -> Option<Arc<TrenchWars>> {
        self.door_mode = world.arena.door_mode;
        let i = self.zero_index(&world.map, radius_px);
        self.zero[i].2.clone()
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
