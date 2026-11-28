//! Subspace Reborn game client.
//!
//! Milestone 2 (in progress): fly one ship on the SVS map, locally.
//! Arrow keys fly; Esc then 1-8 (or click -= Ships =-) changes ship; type to
//! chat, Enter sends. The original graphics are built in; a
//! `graphics` folder next to the program overrides them (ship packs).

// No extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod chat;
mod game;
mod ui;

use art::{animation_frame, Art, Object, Source};
use game::Game;
use macroquad::prelude::*;
use sim::map::TileMap;
use sim::settings::ShipKind;
use sim::ship::Input;

const MAP_BYTES: &[u8] = include_bytes!("../../../assets/maps/svs.lvl");
const MENU_FONT: &[u8] = include_bytes!("../../../assets/fonts/SquarishSansCT-RegularSC.ttf");

/// Colours from the owner's menu mockup.
const MENU_TEXT: Color = Color::new(103.0 / 255.0, 238.0 / 255.0, 88.0 / 255.0, 1.0);
const EDGES: [Color; 3] = [
    Color::new(132.0 / 255.0, 132.0 / 255.0, 132.0 / 255.0, 1.0),
    Color::new(107.0 / 255.0, 99.0 / 255.0, 99.0 / 255.0, 1.0),
    Color::new(82.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0),
];
const NAME_YELLOW: Color = Color::new(1.0, 0.85, 0.25, 1.0);

fn window_conf() -> Conf {
    // Developer option SSR_WINDOW=1920x1080 (for screenshots).
    let (w, h) = std::env::var("SSR_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280, 720));
    Conf {
        window_title: "Subspace Reborn".to_owned(),
        window_width: w,
        window_height: h,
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
    menu: Option<ui::Menu>,
    screenshot: Option<(String, u32)>,
    start: Option<(i64, i64)>,
}

impl DevOptions {
    fn from_env() -> Self {
        let screenshot = std::env::var("SSR_SCREENSHOT").ok().and_then(|v| {
            let (path, frames) = v.rsplit_once(',')?;
            Some((path.to_owned(), frames.parse().ok()?))
        });
        let start = std::env::var("SSR_START").ok().and_then(|v| {
            let (x, y) = v.split_once(',')?;
            Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
        });
        let menu = match std::env::var("SSR_MENU").as_deref() {
            Ok("ships") => Some(ui::Menu::Ships),
            Ok("arenas") => Some(ui::Menu::Arenas),
            Ok("zones") => Some(ui::Menu::Zones),
            Ok("hangar") => Some(ui::Menu::Hangar),
            _ => None,
        };
        Self {
            autopilot: std::env::var("SSR_AUTOPILOT").is_ok(),
            menu,
            screenshot,
            start,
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
    let object_tex: Vec<Texture2D> = art.objects.iter().map(|s| texture(&s.image)).collect();
    let radar_tex = texture(&radar_image(&map, 192));
    let font = load_ttf_font_from_bytes(MENU_FONT).expect("built-in font is valid");
    let mut game = match dev.start {
        Some(tile) => Game::new_at(map, tile),
        None => Game::new(map),
    };
    let mut menu = ui::MenuBar::new(
        ui::BitmapFont::new(&ui::tallfont()),
        load_ttf_font_from_bytes(MENU_FONT).expect("built-in font is valid"),
        &ui::zones_frame(),
        &ui::ticks(),
    );
    let mut chat = chat::Chat::default();
    chat.add(
        chat::Kind::Arena,
        "",
        "Welcome to Subspace Reborn! Press Esc for the menus; type to chat.",
    );
    // Developer options for screenshots: SSR_CHAT="line|line" sends lines,
    // SSR_TYPING="text" leaves text on the input line.
    for line in std::env::var("SSR_CHAT")
        .unwrap_or_default()
        .split('|')
        .filter(|l| !l.is_empty())
    {
        chat.input = line.to_owned();
        chat.send("You");
    }
    chat.input = std::env::var("SSR_TYPING").unwrap_or_default();
    menu.open = dev.menu;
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
        match menu.update() {
            Some(ui::Action::ChangeShip(kind)) => game.change_ship(kind),
            Some(ui::Action::ReturnToHangar) => chat.add(
                chat::Kind::Arena,
                "",
                "The Hangar (Hangar 18) is coming in a later milestone.",
            ),
            None => {}
        }
        chat.update(!menu.selectable(), "You");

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
        draw_tiles(&game.map, &tiles_tex, cam, TileLayer::UnderShips);
        draw_objects(&game, &art, &object_tex, cam);
        draw_ship(&game, &art, &ships_tex, &font);
        draw_tiles(&game.map, &tiles_tex, cam, TileLayer::OverShips);
        draw_radar(&game, &radar_tex);
        draw_hud(&game, &art, &font);
        // Chat sits just above the menu bar, left of the radar.
        chat.draw(
            &menu.font,
            screen_height() - 32.0,
            screen_width() - 230.0,
            menu.selectable(),
            game.tick,
        );
        menu.draw();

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum TileLayer {
    UnderShips,
    OverShips,
}

/// Which tileset picture to draw at a tile, following the reference
/// client: outside the map shows border tile 20; empty space, flags (170),
/// goals (172) and objects above 190 are drawn separately. Doors (162-169)
/// show their closed picture until door opening is built. Fly-over tiles
/// (173-175) go on top of ships, everything else underneath.
fn tile_to_draw(map: &TileMap, tx: i64, ty: i64, layer: TileLayer) -> Option<u8> {
    let outside = !(0..1024).contains(&tx) || !(0..1024).contains(&ty);
    let id = if outside { 20 } else { map.get(tx, ty) };
    let over = (173..=175).contains(&id);
    let drawn = id != 0 && id != 170 && id != 172 && id <= 190;
    (drawn && over == (layer == TileLayer::OverShips)).then_some(id)
}

fn draw_sub(tex: &Texture2D, x: f32, y: f32, rect: (u32, u32, u32, u32)) {
    let (sx, sy, w, h) = rect;
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(sx as f32, sy as f32, w as f32, h as f32)),
            ..Default::default()
        },
    );
}

/// Range of tiles on screen (with a margin of `extra` tiles).
fn visible_tiles(
    cam: (f32, f32),
    extra: i64,
) -> (std::ops::RangeInclusive<i64>, std::ops::RangeInclusive<i64>) {
    let (sw, sh) = (screen_width(), screen_height());
    let tx0 = ((cam.0 - sw / 2.0) / 16.0).floor() as i64 - extra;
    let ty0 = ((cam.1 - sh / 2.0) / 16.0).floor() as i64 - extra;
    (
        tx0..=tx0 + (sw / 16.0) as i64 + 1 + 2 * extra,
        ty0..=ty0 + (sh / 16.0) as i64 + 1 + 2 * extra,
    )
}

fn draw_tiles(map: &TileMap, tiles: &Texture2D, cam: (f32, f32), layer: TileLayer) {
    let (xs, ys) = visible_tiles(cam, 0);
    for ty in ys {
        for tx in xs.clone() {
            let Some(id) = tile_to_draw(map, tx, ty, layer) else {
                continue;
            };
            let Some(rect) = art::tile_rect(id) else {
                continue;
            };
            let (px, py) = to_screen(cam, (tx * 16) as f32, (ty * 16) as f32);
            draw_sub(tiles, px, py, rect);
        }
    }
}

/// Animated asteroids, stations, wormholes and goals from their own pictures.
fn draw_objects(game: &Game, art: &Art, textures: &[Texture2D], cam: (f32, f32)) {
    let draw = |o: Object, tx: i64, ty: i64, row_offset: u32| {
        let i = Object::ALL.iter().position(|x| *x == o).unwrap();
        let sheet = art.object(o);
        let frame = animation_frame(game.tick, o.loop_frames(sheet), o.duration()) + row_offset;
        let (px, py) = to_screen(cam, (tx * 16) as f32, (ty * 16) as f32);
        draw_sub(&textures[i], px, py, sheet.frame_rect(frame));
    };
    // Single-tile objects: small asteroids and goals (enemy-goal row until
    // teams exist).
    let (xs, ys) = visible_tiles(cam, 0);
    for ty in ys {
        for tx in xs.clone() {
            match game.map.get(tx, ty) {
                216 => draw(Object::SmallAsteroid, tx, ty, 0),
                218 => draw(Object::SmallAsteroid2, tx, ty, 0),
                172 => draw(Object::Goal, tx, ty, 9),
                _ => {}
            }
        }
    }
    // Multi-tile objects, drawn once from their top-left record.
    let (xs, ys) = visible_tiles(cam, 6);
    for o in &game.map.objects {
        if !xs.contains(&o.x) || !ys.contains(&o.y) {
            continue;
        }
        let kind = match o.id {
            217 => Object::LargeAsteroid,
            219 => Object::SpaceStation,
            220 => Object::Wormhole,
            _ => continue,
        };
        draw(kind, o.x, o.y, 0);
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
        Source::BuiltIn => "original (built in)".to_owned(),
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
