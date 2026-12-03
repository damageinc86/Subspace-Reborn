//! Translated from zero's `zero/zones/trenchwars/TrenchWars.cpp/.h` and
//! the flag-room parts of `zones/trenchwars/nodes/BaseNode.h` (plushmonkey,
//! MIT licence; see THIRD_PARTY_NOTICES.md): what zero works out about a
//! Trench Wars map when it joins: the flag room (a flood from the flags'
//! middle), the whole base (a flood with the outer doors shut), the base's
//! bottom row, the two routes from the entrance to the flags, and the side
//! corridors.
//!
//! zero builds this per bot with that bot's path graph. Here it is built
//! once per ship radius, straight after that radius's graph (as zero does
//! it on joining, before any path search).

use super::map::{fu16, ZMap};
use super::math::*;
use super::path::{find_path, Graph, Path, Search};
use sim::map::TileMap;
use std::collections::VecDeque;

/// Flag tile id (`kTileIdFlag`).
const FLAG_TILE: u8 = 170;
/// Tiles from 191 up are special (`kSpecialTileStart`).
const SPECIAL_TILE_START: u8 = 191;

/// `RegionBitset` (Trench Wars' own: a full-map bitset).
#[derive(Clone)]
pub struct RegionBitset {
    data: Vec<u64>,
}

impl Default for RegionBitset {
    fn default() -> Self {
        Self {
            data: vec![0; 1024 * 1024 / 64],
        }
    }
}

impl std::fmt::Debug for RegionBitset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RegionBitset({} set)", self.count())
    }
}

impl RegionBitset {
    pub fn test(&self, x: u16, y: u16) -> bool {
        if x > 1023 || y > 1023 {
            return false;
        }
        let i = y as usize * 1024 + x as usize;
        self.data[i / 64] >> (i % 64) & 1 != 0
    }
    pub fn test_v(&self, p: Vector2f) -> bool {
        self.test(fu16(p.x), fu16(p.y))
    }
    pub fn set(&mut self, x: u16, y: u16, val: bool) {
        if x > 1023 || y > 1023 {
            return;
        }
        let i = y as usize * 1024 + x as usize;
        if val {
            self.data[i / 64] |= 1 << (i % 64);
        } else {
            self.data[i / 64] &= !(1 << (i % 64));
        }
    }
    pub fn count(&self) -> usize {
        self.data.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// `FlagroomQuadrantRegion`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quadrant {
    NorthEast = 0,
    NorthWest = 1,
    SouthWest = 2,
    SouthEast = 3,
}

impl Quadrant {
    pub fn from_index(i: usize) -> Quadrant {
        match i % 4 {
            0 => Quadrant::NorthEast,
            1 => Quadrant::NorthWest,
            2 => Quadrant::SouthWest,
            _ => Quadrant::SouthEast,
        }
    }
}

/// `FlagroomQuadrant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagroomQuadrant {
    pub enemy_count: u16,
    pub team_count: u16,
}

/// `FlagroomPartition`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagroomPartition {
    pub quadrants: [FlagroomQuadrant; 4],
}

/// `GetQuadrantRegion`.
pub fn quadrant_region(center: Vector2f, position: Vector2f) -> Quadrant {
    let o = position - center;
    if o.x >= 0.0 && o.y <= 0.0 {
        Quadrant::NorthEast
    } else if o.x < 0.0 && o.y <= 0.0 {
        Quadrant::NorthWest
    } else if o.x < 0.0 && o.y > 0.0 {
        Quadrant::SouthWest
    } else if o.x >= 0.0 && o.y > 0.0 {
        Quadrant::SouthEast
    } else {
        Quadrant::NorthEast
    }
}

/// `TrenchWars`.
#[derive(Clone, Debug, Default)]
pub struct TrenchWars {
    /// Every tile of the flag room.
    pub fr_bitset: RegionBitset,
    /// Every tile of the base.
    pub base_bitset: RegionBitset,
    /// The flags' average position (the middle flag).
    pub flag_position: Vector2f,
    /// The corridor below the flag room (`flag_position + (0, 12)`).
    pub entrance_position: Vector2f,
    pub left_entrance_path: Path,
    pub right_entrance_path: Path,
    pub corridors: Vec<Vector2f>,
    /// Flag-room tiles above it whose membership depends on a door.
    pub roof_fr_set: Vec<(u16, u16)>,
    /// The most common first wall hit by rays shot up from below the base.
    pub base_bottom_y: u16,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Corridor {
    None,
    Vertical,
    Horizontal,
}

impl TrenchWars {
    /// `BuildFlagroom` (and `BuildBase`) for ships of `graph`'s radius.
    /// `None` if the map hasn't 1 or 3 flags (zero logs a warning and
    /// leaves the zone without a flag room).
    pub fn build(
        map: &TileMap,
        graph: &mut Graph,
        search: &mut Search,
        door_mode: i16,
    ) -> Option<TrenchWars> {
        let z = ZMap::new(map);
        // The map's flag tiles (zero's animated flag tile set).
        let mut flags = Vec::new();
        for y in 0..1024i64 {
            for x in 0..1024i64 {
                if map.get(x, y) == FLAG_TILE {
                    flags.push((x, y));
                }
            }
        }
        if flags.len() != 1 && flags.len() != 3 {
            return None;
        }
        let mut avg = Vector2f::default();
        for &(x, y) in &flags {
            avg += v2(x as f32, y as f32);
        }
        avg = avg * (1.0 / flags.len() as f32);
        let flag_x = avg.x as i32;
        let flag_y = avg.y as i32;
        let mut tw = TrenchWars {
            flag_position: v2(flag_x as f32, flag_y as f32),
            ..Default::default()
        };
        tw.entrance_position = tw.flag_position + v2(0.0, 12.0);
        tw.flood_flagroom(z, graph, flag_x, flag_y);
        tw.left_entrance_path = find_path(
            graph,
            search,
            z,
            tw.entrance_position,
            tw.flag_position + v2(-1.0, 0.0),
            0xFFFF,
        );
        tw.right_entrance_path = find_path(
            graph,
            search,
            z,
            tw.entrance_position,
            tw.flag_position + v2(1.0, 0.0),
            0xFFFF,
        );
        // "Fake a door update so we get the right flagroom."
        tw.door_toggle(door_mode);
        tw.build_base(map, graph, door_mode);
        Some(tw)
    }

    fn flood_flagroom(&mut self, map: ZMap, graph: &Graph, flag_x: i32, flag_y: i32) {
        const MAX_FLOOD_DISTANCE: i32 = 100;
        const MAX_FLAGROOM_DOOR_TRAVERSE: i32 = 2;
        const CORRIDOR_INCLUSION: i32 = 6;
        let door_corridor_size = |x: u16, y: u16, h: i16, v: i16| -> usize {
            let mut first = 0;
            for i in 0..5i16 {
                let (xo, yo) = ((i + 1) * h, (i + 1) * v);
                if !map.is_door(x.wrapping_sub(xo as u16), y.wrapping_sub(yo as u16)) {
                    break;
                }
                first += 1;
            }
            let mut second = 0;
            for i in 0..5i16 {
                let (xo, yo) = ((i + 1) * h, (i + 1) * v);
                if !map.is_door(x.wrapping_add(xo as u16), y.wrapping_add(yo as u16)) {
                    break;
                }
                second += 1;
            }
            first + second + 1
        };
        let empty_corridor_size = |x: u16, y: u16, h: i16, v: i16| -> usize {
            let mut first = 0;
            for i in 0..3i16 {
                let (xo, yo) = ((i + 1) * h, (i + 1) * v);
                let (cx, cy) = (x.wrapping_sub(xo as u16), y.wrapping_sub(yo as u16));
                if map.is_solid_empty_doors(cx, cy, 0xFFFF) {
                    break;
                }
                if !map.is_door(cx, cy) {
                    first += 1;
                }
            }
            let mut second = 0;
            for i in 0..3i16 {
                let (xo, yo) = ((i + 1) * h, (i + 1) * v);
                let (cx, cy) = (x.wrapping_add(xo as u16), y.wrapping_add(yo as u16));
                if map.is_solid_empty_doors(cx, cy, 0xFFFF) {
                    break;
                }
                if !map.is_door(cx, cy) {
                    second += 1;
                }
            }
            1 + first + second
        };
        let corridor_type = |x: u16, y: u16, center: bool| -> Corridor {
            if map.is_door(x, y) {
                let hs = door_corridor_size(x, y, 1, 0);
                let vs = door_corridor_size(x, y, 0, 1);
                if hs == 3 || hs == 5 {
                    return Corridor::Horizontal;
                }
                if vs == 3 || vs == 5 {
                    return Corridor::Vertical;
                }
                if hs == 1 && vs == 1 {
                    return Corridor::Horizontal;
                }
                return Corridor::None;
            }
            let size_check = 2 + center as usize;
            if empty_corridor_size(x, y, 1, 0) <= size_check {
                return Corridor::Horizontal;
            }
            if empty_corridor_size(x, y, 0, 1) <= size_check {
                return Corridor::Vertical;
            }
            Corridor::None
        };

        struct Visit {
            x: u16,
            y: u16,
            depth: i32,
            doors: i32,
            corridors: i32,
        }
        let mut queue: VecDeque<Visit> = VecDeque::new();
        let (fx, fy) = (flag_x as u16, flag_y as u16);
        queue.push_back(Visit {
            x: fx,
            y: fy,
            depth: 0,
            doors: 0,
            corridors: 0,
        });
        self.fr_bitset.set(fx, fy, true);
        // Unreachable tiles next to the flags count too (so Weasels hiding
        // there are in the room).
        for (x, y) in [
            (flag_x - 5, flag_y),
            (flag_x - 5, flag_y + 1),
            (flag_x + 5, flag_y),
            (flag_x + 5, flag_y + 1),
        ] {
            self.fr_bitset.set(x as u16, y as u16, true);
        }
        while let Some(mut current) = queue.pop_front() {
            let (x, y) = (current.x, current.y);
            let mut doors = current.doors;
            if doors > 0 && ((x as f32) - flag_x as f32).abs() < 20.0 {
                self.roof_fr_set.push((x, y));
            }
            if current.corridors >= 4 {
                continue;
            }
            if current.depth >= MAX_FLOOD_DISTANCE {
                continue;
            }
            if map.is_solid_empty_doors(x, y, 0xFFFF) {
                continue;
            }
            if map.is_door(x, y) {
                doors += 1;
            }
            // The roof's curve.
            if doors > 0 && (y as i32) < flag_y - 15 {
                let x_offset = ((flag_x as f32) - x as f32).abs() as i32;
                let max_y_offset = 19 - (x_offset * x_offset) / 60;
                if flag_y - y as i32 > max_y_offset {
                    continue;
                }
            }
            if doors > MAX_FLAGROOM_DOOR_TRAVERSE {
                continue;
            }
            let mut in_corridor_area =
                y as i32 - flag_y > 0 && ((x as f32 - flag_x as f32).abs() as i32) < 3;
            in_corridor_area |= (x as f32 - flag_x as f32).abs() > 34.0;
            let ct = corridor_type(x, y, in_corridor_area);
            if ct != Corridor::None {
                if !in_corridor_area && ct == Corridor::Vertical {
                    let mut c = v2(x as f32, y as f32);
                    c.x += if (x as i32) < flag_x { 1.0 } else { -1.0 };
                    if !self.corridors.iter().any(|k| k.distance_sq(c) < 5.0 * 5.0) {
                        self.corridors.push(c);
                    }
                }
                current.depth = MAX_FLOOD_DISTANCE - CORRIDOR_INCLUSION;
                current.corridors += 1;
            }
            // `FindEdges` with `DoorSolidMethod::AlwaysOpen`: the stored
            // edges.
            let edges = graph.edges(x, y);
            for (i, (nx, ny)) in [
                (2usize, (x.wrapping_sub(1), y)),
                (3, (x.wrapping_add(1), y)),
                (0, (x, y.wrapping_sub(1))),
                (1, (x, y.wrapping_add(1))),
            ] {
                if edges.is_set(i) && !self.fr_bitset.test(nx, ny) {
                    queue.push_back(Visit {
                        x: nx,
                        y: ny,
                        depth: current.depth + 1,
                        doors,
                        corridors: current.corridors,
                    });
                    self.fr_bitset.set(nx, ny, true);
                }
            }
        }
    }

    /// `BuildBase`: flood from the flags with only the outer base doors
    /// (165, 166, 168) shut, down to the base's bottom row.
    fn build_base(&mut self, map: &TileMap, graph: &mut Graph, _door_mode: i16) {
        const SHIP_RADIUS: f32 = 0.85;
        let bit = |t: u8| 1u8 << (t - 162);
        let mut temp = map.clone();
        temp.doors_closed = bit(165) | bit(166) | bit(168);
        let z = ZMap::new(&temp);
        graph.mark_dynamic();
        let (fx, fy) = (fu16(self.flag_position.x), fu16(self.flag_position.y));
        let mut queue: VecDeque<(u16, u16)> = VecDeque::new();
        queue.push_back((fx, fy));
        self.base_bitset.set(fx, fy, true);
        self.base_bottom_y = base_bottom(z);
        while let Some((x, y)) = queue.pop_front() {
            if y > self.base_bottom_y {
                continue;
            }
            if x > 1023 || y > 1023 {
                continue;
            }
            if graph.is_dynamic_empty(x, y) {
                graph.update_dynamic_node_r(z, x, y, 0xFFFF, SHIP_RADIUS);
            }
            if !graph.is_traversable(x, y) {
                continue;
            }
            let edges = graph.find_edges(z, x, y);
            for (i, (nx, ny)) in [
                (2usize, (x.wrapping_sub(1), y)),
                (3, (x.wrapping_add(1), y)),
                (0, (x, y.wrapping_sub(1))),
                (1, (x, y.wrapping_add(1))),
            ] {
                if edges.is_set(i) && !self.base_bitset.test(nx, ny) {
                    queue.push_back((nx, ny));
                    self.base_bitset.set(nx, ny, true);
                }
            }
        }
        // Doors back as they were: mark the door tiles to be worked out
        // again.
        graph.mark_dynamic();
    }

    /// `TrenchWars::HandleEvent(DoorToggleEvent)`'s flag-room part: the
    /// roof tiles belong to the room while door 168 is set shut in the
    /// arena's `DoorMode`. (zero also clears the bot's path on every door
    /// change; the mover does that for Trench Wars bots.)
    pub fn door_toggle(&mut self, door_mode: i16) {
        if self.roof_fr_set.is_empty() {
            return;
        }
        const DOOR_INDEX: u8 = 168 - 162;
        let is_closed = (door_mode as u8) & (1 << DOOR_INDEX) != 0;
        for &(x, y) in &self.roof_fr_set {
            self.fr_bitset.set(x, y, is_closed);
        }
    }

    /// `InFlagroomNode`'s test.
    pub fn in_flagroom(&self, p: Vector2f) -> bool {
        self.fr_bitset.test_v(p)
    }
}

/// `CalculateBaseBottom`: shoot rays up from y = 460 across x 437..587 and
/// take the row hit most often. (zero picks among equal counts in its hash
/// map's order, which C++ leaves open; the lowest such row is taken here.)
fn base_bottom(map: ZMap) -> u16 {
    let mut counts: std::collections::BTreeMap<u16, usize> = Default::default();
    let (sx, sy) = (512u16, 460u16);
    const RADIUS: u16 = 75;
    for x in sx - RADIUS..sx + RADIUS {
        let mut y = sy;
        while y > sy - 100 {
            if map.is_solid(x, y, 0xFFFF) && map.tile_id(x, y) < SPECIAL_TILE_START {
                *counts.entry(y).or_default() += 1;
                break;
            }
            y -= 1;
        }
    }
    let mut best = (0usize, 0u16);
    for (&y, &c) in &counts {
        if c > best.0 {
            best = (c, y);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trench_map_flag_room_and_base() {
        let m = TileMap::from_lvl(include_bytes!("../../../../assets/maps/trench.lvl")).unwrap();
        let z = ZMap::new(&m);
        let mut g = Graph::build(z, 14.0 / 16.0);
        let mut s = Search::default();
        let tw = TrenchWars::build(&m, &mut g, &mut s, 6).expect("3 flags");
        assert_eq!(tw.flag_position, v2(512.0, 269.0));
        assert_eq!(tw.entrance_position, v2(512.0, 281.0));
        assert!(tw.in_flagroom(v2(512.5, 269.5)));
        assert!(tw.base_bitset.test(512, 269));
        println!(
            "flag room {} tiles, base {} tiles, bottom y {}, corridors {:?}, entrance paths {} / {}",
            tw.fr_bitset.count(),
            tw.base_bitset.count(),
            tw.base_bottom_y,
            tw.corridors,
            tw.left_entrance_path.points.len(),
            tw.right_entrance_path.points.len()
        );
        assert!(!tw.left_entrance_path.is_empty() && !tw.right_entrance_path.is_empty());
        assert!(tw.base_bitset.count() > tw.fr_bitset.count());
    }
}
