//! Subspace Reborn game client.
//!
//! Milestone 2 (in progress): fly one ship on the SVS map, locally.
//! Arrow keys fly, 1-8 change ship. Uses the original graphics when a
//! `graphics` folder with `tiles.bm2` / `ships.bm2` sits next to the program;
//! otherwise simple stand-in pictures.

mod art;
mod game;

use art::{Art, Source};
use game::Game;
use macroquad::prelude::*;
use sim::map::{TileMap, TILE_LARGE_ASTEROID, TILE_SPACE_STATION, TILE_WORMHOLE};
use sim::settings::ShipKind;
use sim::ship::Input;

const MAP_BYTES: &[u8] = include_bytes!("../../../assets/maps/svs.lvl");
const MENU_FONT: &[u8] = include_bytes!("../../../assets/fonts/SquarishSansCT-RegularSC.ttf");

/// Colours from the owner's menu mockup.
const PANEL: Color = Color::new(10.0 / 255.0, 25.0 / 255.0, 10.0 / 255.0, 0.92);
const MENU_TEXT: Color = Color::new(103.0 / 255.0, 238.0 / 255.0, 88.0 / 255.0, 1.0);
const MENU_DIM: Color = Color::new(50.0 / 255.0, 110.0 / 255.0, 45.0 / 255.0, 1.0);
const EDGES: [Color; 3] = [
    Color::new(132.0 / 255.0, 132.0 / 255.0, 132.0 / 255.0, 1.0),
    Color::new(107.0 / 255.0, 99.0 / 255.0, 99.0 / 255.0, 1.0),
    Color::new(82.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0),
];
const NAME_YELLOW: Color = Color::new(1.0, 0.85, 0.25, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: "Subspace Reborn".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

fn texture(img: &art::Rgba) -> Texture2D {
    let t = Texture2D::from_rgba8(img.width as u16, img.height as u16, &img.pixels);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Developer options read from environment variables (used for automated
/// screenshots; players never need them).
struct DevOptions {
    autopilot: bool,
    screenshot: Option<(String, u32)>,
}

impl DevOptions {
    fn from_env() -> Self {
        let screenshot = std::env::var("SSR_SCREENSHOT").ok().and_then(|v| {
            let (path, frames) = v.rsplit_once(',')?;
            Some((path.to_owned(), frames.parse().ok()?))
        });
        Self {
            autopilot: std::env::var("SSR_AUTOPILOT").is_ok(),
            screenshot,
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let dev = DevOptions::from_env();
    let map = TileMap::from_lvl(MAP_BYTES).expect("built-in map is valid");
    let art = Art::load(MAP_BYTES);
    let tiles_tex = texture(&art.tiles);
    let ships_tex = texture(&art.ships);
    let radar_tex = texture(&radar_image(&map, 192));
    let font = load_ttf_font_from_bytes(MENU_FONT).expect("built-in font is valid");
    let mut game = Game::new(map);
    let mut frame = 0u32;

    loop {
        // Controls.
        let mut input = Input {
            forward: is_key_down(KeyCode::Up),
            backward: is_key_down(KeyCode::Down),
            left: is_key_down(KeyCode::Left),
            right: is_key_down(KeyCode::Right),
        };
        if dev.autopilot {
            input = autopilot(game.tick);
        }
        for (i, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
        ]
        .into_iter()
        .enumerate()
        {
            if is_key_pressed(key) {
                game.change_ship(ShipKind::ALL[i]);
            }
        }

        // Physics at exactly 100 ticks per second.
        let dt = if dev.screenshot.is_some() {
            1.0 / 60.0
        } else {
            get_frame_time() as f64
        };
        game.advance(dt, input);

        // Picture.
        clear_background(BLACK);
        let cam = (game.ship.x as f32 / 1000.0, game.ship.y as f32 / 1000.0);
        draw_stars(cam);
        draw_tiles(&game.map, &tiles_tex, cam);
        draw_objects(&game.map, cam);
        draw_ship(&game, &art, &ships_tex, &font);
        draw_radar(&game, &radar_tex);
        draw_hud(&game, &art, &font);
        draw_menu_bar(&font);

        frame += 1;
        if let Some((path, at)) = &dev.screenshot {
            if frame >= *at {
                get_screen_data().export_png(path);
                break;
            }
        }
        next_frame().await;
    }
}

/// A fixed flight pattern for automated screenshots.
fn autopilot(tick: u64) -> Input {
    let phase = (tick / 120) % 4;
    Input {
        forward: phase != 3,
        backward: false,
        left: phase == 1,
        right: phase == 2,
    }
}

/// Screen position of a world pixel.
fn to_screen(cam: (f32, f32), wx: f32, wy: f32) -> (f32, f32) {
    (
        (wx - cam.0 + screen_width() / 2.0).round(),
        (wy - cam.1 + screen_height() / 2.0).round(),
    )
}

/// Two layers of background stars that move slower than the map.
fn draw_stars(cam: (f32, f32)) {
    for (parallax, cell, bright) in [(0.5f32, 64.0f32, 0.55f32), (0.25, 96.0, 0.35)] {
        let (ox, oy) = (cam.0 * parallax, cam.1 * parallax);
        let (sw, sh) = (screen_width(), screen_height());
        let x0 = ((ox - sw / 2.0) / cell).floor() as i64;
        let y0 = ((oy - sh / 2.0) / cell).floor() as i64;
        for cy in y0..=y0 + (sh / cell) as i64 + 1 {
            for cx in x0..=x0 + (sw / cell) as i64 + 1 {
                let h = (cx.wrapping_mul(73_856_093) ^ cy.wrapping_mul(19_349_663)) as u64;
                let h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let sx = cx as f32 * cell + (h % 64) as f32 * cell / 64.0 - ox + sw / 2.0;
                let sy = cy as f32 * cell + ((h >> 8) % 64) as f32 * cell / 64.0 - oy + sh / 2.0;
                let b = bright * (0.6 + ((h >> 16) % 40) as f32 / 100.0);
                draw_rectangle(sx.round(), sy.round(), 1.0, 1.0, Color::new(b, b, b, 1.0));
            }
        }
    }
}

fn draw_tiles(map: &TileMap, tiles: &Texture2D, cam: (f32, f32)) {
    let (sw, sh) = (screen_width(), screen_height());
    let tx0 = ((cam.0 - sw / 2.0) / 16.0).floor() as i64;
    let ty0 = ((cam.1 - sh / 2.0) / 16.0).floor() as i64;
    for ty in ty0..=ty0 + (sh / 16.0) as i64 + 1 {
        for tx in tx0..=tx0 + (sw / 16.0) as i64 + 1 {
            let Some((x, y, w, h)) = art::tile_rect(map.get(tx, ty)) else {
                continue;
            };
            let (px, py) = to_screen(cam, (tx * 16) as f32, (ty * 16) as f32);
            draw_texture_ex(
                tiles,
                px,
                py,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),
                    ..Default::default()
                },
            );
        }
    }
}

/// Asteroids, stations and wormholes (stand-in shapes for now).
fn draw_objects(map: &TileMap, cam: (f32, f32)) {
    let (sw, sh) = (screen_width(), screen_height());
    let visible =
        |x: f32, y: f32, size: f32| x > -size && y > -size && x < sw + size && y < sh + size;
    let rock = Color::new(0.45, 0.33, 0.22, 1.0);
    // Small asteroids are single tiles.
    let tx0 = ((cam.0 - sw / 2.0) / 16.0).floor() as i64;
    let ty0 = ((cam.1 - sh / 2.0) / 16.0).floor() as i64;
    for ty in ty0..=ty0 + (sh / 16.0) as i64 + 1 {
        for tx in tx0..=tx0 + (sw / 16.0) as i64 + 1 {
            if matches!(map.get(tx, ty), 216 | 218) {
                let (px, py) = to_screen(cam, (tx * 16) as f32, (ty * 16) as f32);
                draw_circle(px + 8.0, py + 8.0, 7.0, rock);
            }
        }
    }
    for o in &map.objects {
        let size = sim::map::object_size(o.id) as f32 * 16.0;
        let (px, py) = to_screen(cam, (o.x * 16) as f32, (o.y * 16) as f32);
        if !visible(px, py, size) {
            continue;
        }
        let (cx, cy) = (px + size / 2.0, py + size / 2.0);
        match o.id {
            TILE_LARGE_ASTEROID => draw_circle(cx, cy, size / 2.0 - 1.0, rock),
            TILE_SPACE_STATION => {
                draw_rectangle(
                    px + 4.0,
                    py + 4.0,
                    size - 8.0,
                    size - 8.0,
                    Color::new(0.35, 0.37, 0.42, 1.0),
                );
                draw_rectangle_lines(px + 4.0, py + 4.0, size - 8.0, size - 8.0, 2.0, GRAY);
                draw_circle(cx, cy, 10.0, Color::new(0.6, 0.8, 1.0, 1.0));
            }
            TILE_WORMHOLE => {
                for (i, r) in [36.0, 28.0, 20.0, 12.0].into_iter().enumerate() {
                    let c = 0.3 + i as f32 * 0.15;
                    draw_circle_lines(cx, cy, r, 2.0, Color::new(c, 0.2, c + 0.2, 1.0));
                }
            }
            _ => {}
        }
    }
}

fn draw_ship(game: &Game, art: &Art, ships: &Texture2D, font: &Font) {
    let frame = art.ship_frame();
    let index = ShipKind::ALL
        .iter()
        .position(|k| *k == game.kind)
        .unwrap_or(0) as u32;
    let (x, y, w, h) = art::ship_rect(frame, index, game.ship.direction());
    let (cx, cy) = (screen_width() / 2.0, screen_height() / 2.0);
    let half = frame as f32 / 2.0;
    draw_texture_ex(
        ships,
        (cx - half).round(),
        (cy - half).round(),
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),
            ..Default::default()
        },
    );
    text(
        font,
        "You",
        cx + half - 4.0,
        cy + half + 6.0,
        16,
        NAME_YELLOW,
    );
}

/// The whole map shrunk to `size` x `size` pixels: walls light, the rest dark.
fn radar_image(map: &TileMap, size: u32) -> art::Rgba {
    let mut img = art::Rgba::new(size, size);
    let per = 1024.0 / size as f32;
    for ry in 0..size {
        for rx in 0..size {
            let (x0, y0) = ((rx as f32 * per) as i64, (ry as f32 * per) as i64);
            let (x1, y1) = (
                ((rx + 1) as f32 * per) as i64,
                ((ry + 1) as f32 * per) as i64,
            );
            let wall = (y0..y1).any(|y| (x0..x1).any(|x| map.get(x, y) != 0));
            let c = if wall {
                [150, 160, 170, 255]
            } else {
                [6, 14, 8, 230]
            };
            img.put(rx, ry, c);
        }
    }
    img
}

fn draw_radar(game: &Game, radar: &Texture2D) {
    let size = radar.width();
    let x = screen_width() - size - 16.0;
    let y = screen_height() - size - 60.0;
    draw_texture(radar, x, y, WHITE);
    for (i, c) in EDGES.iter().enumerate() {
        let i = i as f32;
        draw_rectangle_lines(
            x - 3.0 + i,
            y - 3.0 + i,
            size + 6.0 - 2.0 * i,
            size + 6.0 - 2.0 * i,
            1.0,
            *c,
        );
    }
    let (px, py) = game.ship.pixel_pos();
    let s = size / 16384.0;
    draw_rectangle(
        x + px as f32 * s - 1.5,
        y + py as f32 * s - 1.5,
        3.0,
        3.0,
        NAME_YELLOW,
    );
}

fn text(font: &Font, s: &str, x: f32, y: f32, size: u16, color: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

fn draw_hud(game: &Game, art: &Art, font: &Font) {
    let (px, py) = game.ship.pixel_pos();
    let speed = game.speed();
    let limit = game.ship.speed;
    text(font, &format!("{:?}", game.kind), 16.0, 28.0, 22, MENU_TEXT);
    text(
        font,
        &format!(
            "Speed {speed} / {limit}     Tile ({}, {})     Facing {}",
            px / 16,
            py / 16,
            game.ship.direction()
        ),
        16.0,
        52.0,
        16,
        LIGHTGRAY,
    );
    let describe = |s: &Source| match s {
        Source::StandIn => "stand-in pictures".to_owned(),
        Source::MapTileset => "map's own tileset".to_owned(),
        Source::File(p) => format!("original ({})", p.display()),
    };
    text(
        font,
        &format!(
            "Tiles: {}     Ships: {}",
            describe(&art.tiles_source),
            describe(&art.ships_source)
        ),
        16.0,
        74.0,
        14,
        GRAY,
    );
    text(
        font,
        "Arrow keys fly     1-8 change ship",
        16.0,
        96.0,
        14,
        GRAY,
    );
}

/// The bottom menu bar from the owner's in-game mockup. Only Ships works
/// so far (keys 1-8); the others light up in later milestones.
fn draw_menu_bar(font: &Font) {
    let labels = [
        "-= Ships =-",
        "-= Arenas =-",
        "-= Zones =-",
        "-= To Hangar =-",
    ];
    let (w, h, gap) = (190.0, 26.0, 40.0);
    let total = labels.len() as f32 * w + (labels.len() - 1) as f32 * gap;
    let x0 = ((screen_width() - total) / 2.0).round();
    let y = screen_height() - h - 10.0;
    for (i, label) in labels.iter().enumerate() {
        let x = x0 + i as f32 * (w + gap);
        for (j, c) in EDGES.iter().enumerate() {
            let j = j as f32;
            draw_rectangle_lines(x + j, y + j, w - 2.0 * j, h - 2.0 * j, 1.0, *c);
        }
        draw_rectangle(x + 3.0, y + 3.0, w - 6.0, h - 6.0, PANEL);
        let color = if i == 0 { MENU_TEXT } else { MENU_DIM };
        let dim = measure_text(label, Some(font), 15, 1.0);
        text(
            font,
            label,
            (x + (w - dim.width) / 2.0).round(),
            (y + h / 2.0 + dim.offset_y / 2.0).round(),
            15,
            color,
        );
    }
    text(font, "1-8", x0 + w / 2.0 - 10.0, y - 6.0, 13, MENU_DIM);
}
