//! Tile and ship pictures.
//!
//! The game uses the original SubSpace/Continuum graphics when they are
//! available (a `graphics` folder next to the program, or a tileset built
//! into the `.lvl` map). Until then it draws simple stand-in pictures with
//! the same layout, so the rest of the game does not care which it gets.
//!
//! Layouts (the original files):
//! - `tiles.bm2`: 19 columns x 10 rows of 16 x 16 tiles; tile id `n` is
//!   picture number `n - 1`, counting left to right, top to bottom.
//! - `ships.bm2`: for each of the 8 ships, 4 rows of 10 frames (40 facing
//!   directions, direction 0 = up, clockwise); frames are square, so the
//!   frame size is the image width / 10. Pure black is see-through.
//!
//! Everything here works on plain RGBA pixel buffers so it can be tested
//! without opening a window.

use std::path::{Path, PathBuf};

/// Tile edge in pixels.
pub const TILE: u32 = 16;
/// Tiles per row in a tileset.
pub const TILESET_COLUMNS: u32 = 19;
/// Number of pictures in a tileset (ids 1..=190).
pub const TILESET_TILES: u32 = 190;
/// Facing directions per ship.
pub const DIRECTIONS: u32 = 40;

/// An RGBA picture in memory (4 bytes per pixel, rows top to bottom).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Rgba {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width * height * 4) as usize],
        }
    }

    pub fn put(&mut self, x: u32, y: u32, c: [u8; 4]) {
        if x < self.width && y < self.height {
            let i = ((y * self.width + x) * 4) as usize;
            self.pixels[i..i + 4].copy_from_slice(&c);
        }
    }

    #[cfg(test)]
    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }

    /// Make every pure-black pixel see-through (how the original marks
    /// transparency in ship and object pictures).
    pub fn black_to_transparent(&mut self) {
        for px in self.pixels.as_chunks_mut::<4>().0 {
            if px[0] == 0 && px[1] == 0 && px[2] == 0 {
                px[3] = 0;
            }
        }
    }
}

/// Where the pictures came from (shown on screen so the owner can tell).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    StandIn,
    File(PathBuf),
    MapTileset,
}

/// The pictures the game draws with.
pub struct Art {
    pub tiles: Rgba,
    pub tiles_source: Source,
    pub ships: Rgba,
    pub ships_source: Source,
}

impl Art {
    /// Original graphics where found, stand-ins otherwise.
    /// `map_bytes` is the `.lvl` file, which may carry its own tileset.
    pub fn load(map_bytes: &[u8]) -> Self {
        let folders = graphics_folders();
        let (tiles, tiles_source) = if let Some(t) = tileset_from_lvl(map_bytes) {
            (t, Source::MapTileset)
        } else if let Some((t, p)) = find_image(&folders, &["tiles.bm2", "tiles.bmp"]) {
            (t, Source::File(p))
        } else {
            (stand_in_tileset(), Source::StandIn)
        };
        let (ships, ships_source) = match find_image(&folders, &["ships.bm2", "ships.bmp"]) {
            Some((mut s, p)) => {
                s.black_to_transparent();
                (s, Source::File(p))
            }
            None => (stand_in_ships(), Source::StandIn),
        };
        Self {
            tiles,
            tiles_source,
            ships,
            ships_source,
        }
    }

    /// Frame size of one ship picture.
    pub fn ship_frame(&self) -> u32 {
        self.ships.width / 10
    }
}

/// Folders searched for original graphics: `graphics` next to the program,
/// then `graphics` in the current folder.
fn graphics_folders() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("graphics"));
        }
    }
    v.push(PathBuf::from("graphics"));
    v
}

fn find_image(folders: &[PathBuf], names: &[&str]) -> Option<(Rgba, PathBuf)> {
    for folder in folders {
        for name in names {
            let path = folder.join(name);
            if let Some(img) = decode_file(&path) {
                return Some((img, path));
            }
        }
    }
    None
}

fn decode_file(path: &Path) -> Option<Rgba> {
    decode(&std::fs::read(path).ok()?)
}

/// Decode a BMP (the `.bm2` files are BMPs) or PNG.
pub fn decode(bytes: &[u8]) -> Option<Rgba> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    Some(Rgba {
        width: img.width(),
        height: img.height(),
        pixels: img.into_raw(),
    })
}

/// The tileset bitmap built into a `.lvl` file, if it has one.
pub fn tileset_from_lvl(bytes: &[u8]) -> Option<Rgba> {
    if !bytes.starts_with(b"BM") || bytes.len() < 6 {
        return None;
    }
    let len = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]) as usize;
    decode(bytes.get(..len)?)
}

/// Pixel rectangle `(x, y, w, h)` of tile id `id` in a tileset.
pub fn tile_rect(id: u8) -> Option<(u32, u32, u32, u32)> {
    let n = id as u32;
    if n == 0 || n > TILESET_TILES {
        return None;
    }
    let i = n - 1;
    Some((
        (i % TILESET_COLUMNS) * TILE,
        (i / TILESET_COLUMNS) * TILE,
        TILE,
        TILE,
    ))
}

/// Pixel rectangle of ship `ship` (0..8) facing `direction` (0..40).
pub fn ship_rect(frame: u32, ship: u32, direction: u32) -> (u32, u32, u32, u32) {
    let row = ship * 4 + direction / 10;
    ((direction % 10) * frame, row * frame, frame, frame)
}

/// Stand-in colour for a tile id, roughly like the original look.
fn tile_colour(id: u32) -> [u8; 4] {
    match id {
        162..=169 => [120, 70, 150, 255], // doors
        170 => [230, 200, 40, 255],       // flag
        171 => [20, 70, 30, 255],         // safe zone
        172 => [140, 40, 40, 255],        // goal
        173..=190 => [70, 70, 90, 255],   // fly-over / fly-under
        _ => {
            // Regular walls: blue-grey, varied a little by id.
            let v = (id * 37 % 40) as u8;
            [80 + v, 90 + v, 130 + v, 255]
        }
    }
}

/// A tileset of plain bevelled squares in the original layout.
pub fn stand_in_tileset() -> Rgba {
    let rows = TILESET_TILES.div_ceil(TILESET_COLUMNS);
    let mut img = Rgba::new(TILESET_COLUMNS * TILE, rows * TILE);
    for id in 1..=TILESET_TILES {
        let (x0, y0, _, _) = tile_rect(id as u8).unwrap();
        let c = tile_colour(id);
        for y in 0..TILE {
            for x in 0..TILE {
                let edge = x == 0 || y == 0 || x == TILE - 1 || y == TILE - 1;
                let light = x == 0 || y == 0;
                let px = if !edge {
                    c
                } else if light {
                    [
                        c[0].saturating_add(50),
                        c[1].saturating_add(50),
                        c[2].saturating_add(50),
                        255,
                    ]
                } else {
                    [c[0] / 2, c[1] / 2, c[2] / 2, 255]
                };
                img.put(x0 + x, y0 + y, px);
            }
        }
    }
    img
}

/// Ship colours for the stand-in pictures (Warbird ... Shark).
const SHIP_COLOURS: [[u8; 4]; 8] = [
    [90, 220, 90, 255],
    [230, 90, 70, 255],
    [90, 160, 240, 255],
    [220, 200, 80, 255],
    [200, 120, 230, 255],
    [150, 150, 150, 255],
    [240, 150, 60, 255],
    [80, 220, 210, 255],
];

/// Simple arrow-head ships in the original sheet layout (36 x 36 frames).
pub fn stand_in_ships() -> Rgba {
    const F: u32 = 36;
    let mut img = Rgba::new(10 * F, 8 * 4 * F);
    for ship in 0..8 {
        for d in 0..DIRECTIONS {
            let (fx, fy, _, _) = ship_rect(F, ship, d);
            let a = (d as f32) * std::f32::consts::TAU / DIRECTIONS as f32;
            let (s, c) = a.sin_cos();
            // Points in a frame centred on (0, 0), "up" = (0, -1).
            let rot = |x: f32, y: f32| (x * c - y * s, x * s + y * c);
            let nose = rot(0.0, -14.0);
            let left = rot(-10.0, 11.0);
            let right = rot(10.0, 11.0);
            let notch = rot(0.0, 5.0);
            for py in 0..F {
                for px in 0..F {
                    let p = (px as f32 - 17.5, py as f32 - 17.5);
                    let inside =
                        in_triangle(p, nose, left, notch) || in_triangle(p, nose, notch, right);
                    if inside {
                        let col = SHIP_COLOURS[ship as usize];
                        img.put(fx + px, fy + py, col);
                    }
                }
            }
        }
    }
    img
}

fn in_triangle(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let cross = |o: (f32, f32), u: (f32, f32), v: (f32, f32)| {
        (u.0 - o.0) * (v.1 - o.1) - (u.1 - o.1) * (v.0 - o.0)
    };
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_rects_follow_original_layout() {
        assert_eq!(tile_rect(0), None);
        assert_eq!(tile_rect(1), Some((0, 0, 16, 16)));
        assert_eq!(tile_rect(19), Some((18 * 16, 0, 16, 16)));
        assert_eq!(tile_rect(20), Some((0, 16, 16, 16)));
        assert_eq!(tile_rect(190), Some((18 * 16, 9 * 16, 16, 16)));
        assert_eq!(tile_rect(191), None);
    }

    #[test]
    fn ship_rects_follow_original_layout() {
        assert_eq!(ship_rect(36, 0, 0), (0, 0, 36, 36));
        assert_eq!(ship_rect(36, 0, 13), (3 * 36, 36, 36, 36));
        assert_eq!(ship_rect(36, 7, 39), (9 * 36, 31 * 36, 36, 36));
    }

    #[test]
    fn stand_ins_have_original_sizes() {
        let t = stand_in_tileset();
        assert_eq!((t.width, t.height), (304, 160));
        let s = stand_in_ships();
        assert_eq!((s.width, s.height), (360, 1152));
        // Warbird facing up: the nose (top middle) is painted, corners are empty.
        assert_eq!(s.get(18, 6)[3], 255);
        assert_eq!(s.get(1, 1)[3], 0);
    }

    /// A tiny 24-bit BMP (2 x 1: black, white) written by hand.
    fn tiny_bmp() -> Vec<u8> {
        let mut b = Vec::new();
        let row = [0u8, 0, 0, 255, 255, 255, 0, 0]; // 2 pixels BGR + padding
        let size = 14 + 40 + row.len() as u32;
        b.extend_from_slice(b"BM");
        b.extend_from_slice(&size.to_le_bytes());
        b.extend_from_slice(&[0; 4]);
        b.extend_from_slice(&54u32.to_le_bytes());
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(&2i32.to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&24u16.to_le_bytes());
        b.extend_from_slice(&[0; 24]);
        b.extend_from_slice(&row);
        b
    }

    #[test]
    fn decodes_bmp_and_keys_out_black() {
        let mut img = decode(&tiny_bmp()).unwrap();
        assert_eq!((img.width, img.height), (2, 1));
        img.black_to_transparent();
        assert_eq!(img.get(0, 0), [0, 0, 0, 0]);
        assert_eq!(img.get(1, 0), [255, 255, 255, 255]);
    }

    #[test]
    fn finds_tileset_inside_lvl() {
        let mut lvl = tiny_bmp();
        lvl.extend_from_slice(&(3u32 | (4 << 12) | (5 << 24)).to_le_bytes());
        let t = tileset_from_lvl(&lvl).unwrap();
        assert_eq!((t.width, t.height), (2, 1));
        assert!(tileset_from_lvl(include_bytes!("../../../assets/maps/svs.lvl")).is_none());
    }
}
