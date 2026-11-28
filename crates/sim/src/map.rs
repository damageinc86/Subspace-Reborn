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

/// Why a `.lvl` file could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LvlError {
    /// The file ends in the middle of the tileset or a tile record.
    Truncated,
}

/// A full-size map. Coordinates outside the map count as solid walls.
#[derive(Clone, PartialEq, Eq)]
pub struct TileMap {
    tiles: Vec<u8>,
}

impl core::fmt::Debug for TileMap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "TileMap({} tiles)", self.tile_count())
    }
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

    /// Load the tiles of a `.lvl` map file.
    ///
    /// Format: an optional embedded tileset bitmap (starts with `BM`; its
    /// length is the little-endian `u32` at byte 2, and any eLVL extra data
    /// lives inside it), followed by 4-byte little-endian tile records:
    /// bits 0-11 x, bits 12-23 y, bits 24-31 tile id.
    /// The tileset and eLVL data are skipped here (Milestone 2 reads them).
    pub fn from_lvl(bytes: &[u8]) -> Result<Self, LvlError> {
        let mut offset = 0;
        if bytes.starts_with(b"BM") {
            let len = bytes.get(2..6).ok_or(LvlError::Truncated)?;
            offset = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
            if offset > bytes.len() {
                return Err(LvlError::Truncated);
            }
        }
        let data = &bytes[offset..];
        if !data.len().is_multiple_of(4) {
            return Err(LvlError::Truncated);
        }
        let mut map = Self::empty();
        for rec in data.chunks_exact(4) {
            let v = u32::from_le_bytes([rec[0], rec[1], rec[2], rec[3]]);
            let x = (v & 0xFFF) as i64;
            let y = ((v >> 12) & 0xFFF) as i64;
            map.set(x, y, (v >> 24) as u8);
        }
        Ok(map)
    }

    /// Number of non-empty tiles.
    pub fn tile_count(&self) -> usize {
        self.tiles.iter().filter(|&&t| t != 0).count()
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
    fn loads_the_svs_map() {
        let map = TileMap::from_lvl(include_bytes!("../../../testdata/svs/svs.lvl")).unwrap();
        assert_eq!(map.tile_count(), 30_903);
        assert_eq!(map.get(0, 0), 18); // first record in the file
        assert_eq!(map.get(678, 256), 220); // the wormhole
        assert_eq!(map.get(333, 317), 219); // the space station
    }

    #[test]
    fn lvl_with_tileset_and_bad_lengths() {
        // A fake 10-byte "bitmap" followed by one record: tile 5 at (3, 4).
        let mut bytes = b"BM".to_vec();
        bytes.extend_from_slice(&10u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&(3u32 | (4 << 12) | (5 << 24)).to_le_bytes());
        let map = TileMap::from_lvl(&bytes).unwrap();
        assert_eq!((map.get(3, 4), map.tile_count()), (5, 1));
        assert_eq!(TileMap::from_lvl(&bytes[..13]), Err(LvlError::Truncated));
        assert_eq!(TileMap::from_lvl(b"BM\xff\xff"), Err(LvlError::Truncated));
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
