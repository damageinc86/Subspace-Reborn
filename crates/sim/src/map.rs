//! The 1024 x 1024 tile map.

/// Map width and height in tiles.
pub const MAP_TILES: i64 = 1024;

/// Whether a tile id blocks ships.
///
/// Follows the classic tile numbering: 0 empty, 1-161 regular tiles,
/// 162-169 doors, 170 flag, 171 safe zone, 172 goal, 173-175 fly-over,
/// 176-190 fly-under, 191 invisible, 192+ special/extended tiles.
/// Doors are treated as closed for now (door cycling comes with gameplay).
pub fn tile_is_solid(id: u8) -> bool {
    match id {
        0 => false,
        1..=169 => true,
        220 => false,
        192..=240 => true,
        242..=252 => true,
        _ => false,
    }
}

/// A full-size map. Coordinates outside the map count as solid walls.
#[derive(Clone, PartialEq, Eq)]
pub struct TileMap {
    tiles: Vec<u8>,
}

impl Default for TileMap {
    fn default() -> Self {
        Self::empty()
    }
}

impl TileMap {
    /// A map with no tiles at all.
    pub fn empty() -> Self {
        Self {
            tiles: vec![0; (MAP_TILES * MAP_TILES) as usize],
        }
    }

    fn index(x: i64, y: i64) -> Option<usize> {
        if (0..MAP_TILES).contains(&x) && (0..MAP_TILES).contains(&y) {
            Some((y * MAP_TILES + x) as usize)
        } else {
            None
        }
    }

    /// Tile id at `(x, y)` in tile coordinates (0 outside the map).
    pub fn get(&self, x: i64, y: i64) -> u8 {
        Self::index(x, y).map_or(0, |i| self.tiles[i])
    }

    /// Set the tile at `(x, y)`. Out-of-range coordinates are ignored.
    pub fn set(&mut self, x: i64, y: i64, id: u8) {
        if let Some(i) = Self::index(x, y) {
            self.tiles[i] = id;
        }
    }

    /// Whether the tile blocks ships. Outside the map is always solid.
    pub fn is_solid(&self, x: i64, y: i64) -> bool {
        match Self::index(x, y) {
            Some(i) => tile_is_solid(self.tiles[i]),
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solidity_table() {
        assert!(!tile_is_solid(0));
        assert!(tile_is_solid(1));
        assert!(tile_is_solid(161));
        assert!(tile_is_solid(165)); // door, closed for now
        assert!(!tile_is_solid(170)); // flag
        assert!(!tile_is_solid(171)); // safe zone
        assert!(!tile_is_solid(173)); // fly-over
        assert!(!tile_is_solid(180)); // fly-under
        assert!(tile_is_solid(200));
        assert!(!tile_is_solid(220));
        assert!(!tile_is_solid(241));
        assert!(tile_is_solid(250));
    }

    #[test]
    fn outside_map_is_solid() {
        let m = TileMap::empty();
        assert!(!m.is_solid(0, 0));
        assert!(!m.is_solid(1023, 1023));
        assert!(m.is_solid(-1, 5));
        assert!(m.is_solid(5, 1024));
    }
}
