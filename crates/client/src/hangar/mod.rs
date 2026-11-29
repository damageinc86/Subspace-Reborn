//! The hangar ("Hangar 18"): the home screen, a still pixel-art picture
//! (design: docs/superpowers/specs/2026-11-29-hangar-design.md).

pub mod layout;
pub mod logic;
pub mod panels;

use crate::art::{self, Art, Rgba};
use crate::ui::{Action, BarState, BitmapFont, Menu, MenuKeys, TextColour};
use logic::{Focus, DEPARTURE_TICKS, LANDING_TICKS, SPIN_TICKS, SWAP_TICKS};
use macroquad::prelude::*;
use panels::{Panel, PanelResult};
use sim::settings::ShipKind;

/// The built-in hangar pictures (`tools/hangar-art/make_hangar.py`). A
/// `hangar` folder next to the program overrides any of them (the owner
/// can repaint them).
const BUILT_IN: [(&str, &[u8]); 10] = [
    (
        "back.png",
        include_bytes!("../../../../assets/hangar/back.png"),
    ),
    (
        "front.png",
        include_bytes!("../../../../assets/hangar/front.png"),
    ),
    (
        "beacon.png",
        include_bytes!("../../../../assets/hangar/anims/beacon.png"),
    ),
    (
        "sparks.png",
        include_bytes!("../../../../assets/hangar/anims/sparks.png"),
    ),
    (
        "mechanic.png",
        include_bytes!("../../../../assets/hangar/anims/mechanic.png"),
    ),
    (
        "welder.png",
        include_bytes!("../../../../assets/hangar/anims/welder.png"),
    ),
    (
        "cart.png",
        include_bytes!("../../../../assets/hangar/anims/cart.png"),
    ),
    (
        "drone.png",
        include_bytes!("../../../../assets/hangar/anims/drone.png"),
    ),
    (
        "scan.png",
        include_bytes!("../../../../assets/hangar/anims/scan.png"),
    ),
    (
        "pilot.png",
        include_bytes!("../../../../assets/hangar/anims/pilot.png"),
    ),
];
const BUILT_IN_LAYOUT: &str = include_str!("../../../../assets/hangar/layout.txt");

/// Speed of moving parts along their paths (picture pixels per update).
const ANIM_SPEED: f32 = 0.25;

/// What the hangar asks of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HangarEvent {
    /// Fly this ship to the zone at this index in `ui::ZONES` (after the
    /// departure has been shown).
    Depart(ShipKind, usize),
    OpenSettings,
    Quit,
}

/// One frame of input, already turned into picture coordinates.
#[derive(Clone, Copy, Debug)]
pub struct HangarInput {
    /// Time passed this frame, in hundredths of a second (the game's
    /// 100 Hz clock), so animations run at the same speed at any frame
    /// rate.
    pub ticks: u32,
    /// The menu bar had the mouse or a pop-up open before this frame's
    /// clicks (so a click that closed a pop-up does nothing else).
    pub bar_busy: bool,
    pub keys: MenuKeys,
    /// The mouse in picture pixels (None outside the window).
    pub mouse: Option<(i32, i32)>,
    pub click: bool,
    /// What a click on the menu bar chose this frame.
    pub bar_mouse: Option<Action>,
    /// A click on a line of the open panel.
    pub panel_line: Option<usize>,
}

impl Default for HangarInput {
    fn default() -> Self {
        Self {
            ticks: 1,
            bar_busy: false,
            keys: MenuKeys::default(),
            mouse: None,
            click: false,
            bar_mouse: None,
            panel_line: None,
        }
    }
}

struct Textures {
    back: Texture2D,
    front: Texture2D,
    anims: Vec<Option<Texture2D>>,
    ships: Texture2D,
    nightwasp: Texture2D,
    /// Frame size of one ship picture in `ships` (36 in the originals; a
    /// player's own ship set may differ).
    ship_frame: u32,
    nightwasp_frame: u32,
}

pub struct Hangar {
    pub layout: layout::Layout,
    tex: Option<Textures>,
    pub focus: Option<Focus>,
    hover: Option<usize>,
    pub panel: Option<Panel>,
    picked: ShipKind,
    /// When the player last clicked a ship (for the outline's flashes).
    picked_at: Option<u32>,
    tick: u32,
    /// The ship landing (index in `ShipKind::ALL`) and when it started.
    landing: Option<(usize, u32)>,
    /// The zone being left for and when the departure started.
    departing: Option<(usize, u32)>,
    /// A newly clicked ship rolling onto the pad while the old one rolls
    /// back to its spot: (old ship, new ship, start).
    swap: Option<(usize, usize, u32)>,
}

fn find_file(name: &str) -> Option<Rgba> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("hangar"));
        }
    }
    dirs.into_iter().find_map(|d| {
        art::decode_file(&d.join(name)).or_else(|| art::decode_file(&d.join("anims").join(name)))
    })
}

fn load_picture(name: &str) -> Option<Rgba> {
    find_file(name).or_else(|| {
        BUILT_IN
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, b)| art::decode(b))
    })
}

fn tex(img: &Rgba) -> Texture2D {
    let t = Texture2D::from_rgba8(img.width as u16, img.height as u16, &img.pixels);
    t.set_filter(FilterMode::Nearest);
    t
}

impl Hangar {
    /// The hangar with its pictures. `landing`: the last ship flies in.
    pub fn new(art: &Art, last_ship: ShipKind, landing: bool) -> Self {
        let own = std::env::current_exe()
            .ok()
            .and_then(|e| std::fs::read_to_string(e.parent()?.join("hangar/layout.txt")).ok());
        let layout = match own.map(|t| layout::parse(&t)) {
            Some(Ok(l)) => l,
            Some(Err(e)) => {
                // A repainted hangar with a broken layout: say why, and
                // use the built-in one.
                eprintln!("hangar/layout.txt not used: {e}");
                layout::parse(BUILT_IN_LAYOUT).expect("built-in hangar layout")
            }
            None => layout::parse(BUILT_IN_LAYOUT).expect("built-in hangar layout"),
        };
        let blank = Rgba::new(640, 360);
        // The background may be painted at any size (the owner's is
        // 1672 x 941): scaled smoothly unless it is pixel-exact 640 x 360.
        let back = load_picture("back.png").unwrap_or_else(|| blank.clone());
        let back_tex = tex(&back);
        if !back.width.is_multiple_of(640) || !back.height.is_multiple_of(360) {
            back_tex.set_filter(FilterMode::Linear);
        }
        let textures = Textures {
            back: back_tex,
            front: tex(&load_picture("front.png").unwrap_or(blank)),
            anims: layout
                .anims
                .iter()
                .map(|a| load_picture(&a.sheet).map(|i| tex(&i)))
                .collect(),
            ships: tex(&art.ships),
            ship_frame: art.ship_frame().max(1),
            nightwasp_frame: (art.nightwasp.width / 10).max(1),
            nightwasp: tex(&art.nightwasp),
        };
        let mut h = Self::for_test(layout, last_ship, landing);
        h.tex = Some(textures);
        h
    }

    /// Without pictures (tests).
    pub fn for_test(layout: layout::Layout, last_ship: ShipKind, landing: bool) -> Self {
        let ship = ShipKind::ALL
            .iter()
            .position(|k| *k == last_ship)
            .unwrap_or(0);
        Self {
            layout,
            tex: None,
            focus: None,
            hover: None,
            panel: None,
            picked: last_ship,
            picked_at: None,
            tick: 0,
            landing: landing.then_some((ship, 0)),
            departing: None,
            swap: None,
        }
    }

    #[cfg(test)]
    pub fn picked(&self) -> ShipKind {
        self.picked
    }

    fn picked_index(&self) -> usize {
        ShipKind::ALL
            .iter()
            .position(|k| *k == self.picked)
            .unwrap_or(0)
    }

    /// Whether a ship is parked in its spot. The picked ship is on the
    /// pad (or on its way there), never in its spot.
    pub fn ship_in_spot(&self, ship: usize) -> bool {
        let going_back = self.swap.is_some_and(|(old, _, _)| old == ship);
        ship != self.picked_index() && !going_back
    }

    /// The picked ship, when it stands still on the pad.
    pub fn on_pad(&self) -> Option<usize> {
        (self.landing.is_none() && self.departing.is_none() && self.swap.is_none())
            .then(|| self.picked_index())
    }

    /// The pad: where the picked ship stands, and its scale.
    fn pad(&self) -> (f32, f32, f32) {
        let (x, y, s) = self.layout.pad.unwrap_or((320, 180, 2));
        (x as f32, y as f32, s as f32)
    }

    /// True while a ship is flying (for the engine sound).
    pub fn engine_on(&self) -> bool {
        self.landing.is_some() || self.departing.is_some()
    }

    /// One update (one frame).
    pub fn update(&mut self, input: &HangarInput, bar: &mut BarState) -> Option<HangarEvent> {
        self.tick += input.ticks;
        let k = &input.keys;
        let any = k.menu || k.left || k.right || k.up || k.down || k.enter || k.back || input.click;
        // Leaving: watch it go (Esc skips).
        if let Some((zone, start)) = self.departing {
            if k.menu || self.tick - start >= DEPARTURE_TICKS {
                self.departing = None;
                return Some(HangarEvent::Depart(self.picked, zone));
            }
            return None;
        }
        // A click on the menu bar always counts (it closes any window).
        if let Some(a) = input.bar_mouse {
            self.panel = None;
            self.landing = None;
            return self.bar_action(a);
        }
        // Landing: any key or click skips, and does nothing else.
        if let Some((_, start)) = self.landing {
            if any {
                self.landing = None;
                return None;
            }
            if self.tick - start >= LANDING_TICKS + SPIN_TICKS {
                self.landing = None;
            }
        }
        if let Some((_, _, start)) = self.swap {
            if self.tick - start >= SWAP_TICKS {
                self.swap = None;
            }
        }
        // An open window takes the keys. Left/Right move on along the loop,
        // except in "Quit game?", where they choose Yes or No.
        if let Some(panel) = &mut self.panel {
            let moves_on = (k.left || k.right) && !matches!(panel, Panel::Quit { .. });
            if !moves_on {
                let result = match input.panel_line {
                    Some(line) => panel.click_line(line),
                    None => panel.update(k),
                };
                match result {
                    PanelResult::Stay => return None,
                    PanelResult::Close => {
                        self.panel = None;
                        return None;
                    }
                    PanelResult::QuitGame => return Some(HangarEvent::Quit),
                }
            }
            self.panel = None;
        }
        // The menu bar's pop-up takes the keys while open.
        let bar_busy = input.bar_busy || bar.open.is_some();
        if bar.open.is_some() && !(k.left || k.right) {
            if let Some(a) = bar.keys(*k) {
                return self.bar_action(a);
            }
        }
        // The arrow-key loop.
        if k.left || k.right {
            let f = match (self.focus, k.right) {
                (Some(f), true) => logic::next(f),
                (Some(f), false) => logic::prev(f),
                (None, true) => Focus::Station(0),
                (None, false) => Focus::Station(logic::STATIONS - 1),
            };
            self.focus = Some(f);
            bar.open = None;
            match f {
                Focus::Zones => bar.open_menu(Menu::Zones),
                Focus::LocalVs => self.panel = Some(Panel::LocalVs),
                Focus::Options => return Some(HangarEvent::OpenSettings),
                Focus::Station(_) => {}
            }
            return None;
        }
        if bar_busy {
            return None;
        }
        if k.enter {
            match self.focus {
                Some(Focus::Station(i)) => self.panel = Some(Panel::station(i)),
                Some(Focus::Zones) => bar.open_menu(Menu::Zones),
                Some(Focus::LocalVs) => self.panel = Some(Panel::LocalVs),
                Some(Focus::Options) => return Some(HangarEvent::OpenSettings),
                None => {}
            }
        }
        if k.menu {
            self.panel = Some(Panel::Quit { yes: false });
        }
        // The mouse over the picture: ships are in front of the stations.
        let over_ship = input
            .mouse
            .and_then(|p| logic::spot_at(&self.layout, p))
            .filter(|&i| self.ship_in_spot(self.layout.spots[i].ship));
        self.hover = match over_ship {
            Some(_) => None,
            None => input.mouse.and_then(|p| logic::station_at(&self.layout, p)),
        };
        if input.click {
            let on_pad = input.mouse.is_some_and(|p| self.pad_hit(p));
            if let Some(spot) = over_ship.filter(|_| self.swap.is_none() && self.landing.is_none())
            {
                // The clicked ship rolls onto the pad, the old one back.
                let ship = self.layout.spots[spot].ship;
                if ship != self.picked_index() {
                    if let Some(kind) = ShipKind::ALL.get(ship) {
                        self.swap = Some((self.picked_index(), ship, self.tick));
                        self.picked = *kind;
                        self.picked_at = Some(self.tick + SWAP_TICKS);
                    }
                }
            } else if on_pad {
                self.picked_at = Some(self.tick);
            } else if let Some(i) = self.hover {
                self.focus = Some(Focus::Station(i));
                self.panel = Some(Panel::station(i));
            }
        }
        None
    }

    /// What a menu bar choice does in the hangar.
    fn bar_action(&mut self, a: Action) -> Option<HangarEvent> {
        match a {
            Action::EnterZone(zone) => {
                self.focus = Some(Focus::Zones);
                self.swap = None;
                self.landing = None;
                self.departing = Some((zone, self.tick));
                None
            }
            Action::OpenSettings => {
                self.focus = Some(Focus::Options);
                Some(HangarEvent::OpenSettings)
            }
            Action::OpenLocalVs => {
                self.focus = Some(Focus::LocalVs);
                self.panel = Some(Panel::LocalVs);
                None
            }
            _ => None,
        }
    }

    /// The station whose name shows (arrow-key focus, else the mouse).
    fn lit_station(&self) -> Option<usize> {
        match self.focus {
            Some(Focus::Station(i)) => Some(i),
            _ => self.hover,
        }
    }

    /// Ships on the move: (ship, centre, scale, direction 0-39).
    /// Landing: down from the bay onto the pad nose first, then turning
    /// round to face the bay. Leaving: from the pad up and out of the bay.
    /// Swapping: the clicked ship rolls onto the pad, the old one back.
    fn movers(&self) -> Vec<(usize, (f32, f32), f32, u32)> {
        let (px, py, ps) = self.pad();
        let bay = self
            .layout
            .runway
            .first()
            .copied()
            .unwrap_or((px as i32, -60));
        let bay = (bay.0 as f32, bay.1 as f32);
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let lerp =
            |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let mut v = Vec::new();
        if let Some((ship, start)) = self.landing {
            let e = self.tick - start;
            if e < LANDING_TICKS {
                let t = ease(e as f32 / LANDING_TICKS as f32);
                v.push((ship, lerp(bay, (px, py), t), ps, 20));
            } else {
                let turn = ((e - LANDING_TICKS) * 20 / SPIN_TICKS).min(20);
                v.push((ship, (px, py), ps, (20 + turn) % 40));
            }
        }
        if let Some((_, start)) = self.departing {
            let t = ease((self.tick - start) as f32 / DEPARTURE_TICKS as f32);
            v.push((self.picked_index(), lerp((px, py), bay, t), ps, 0));
        }
        if let Some((old, new, start)) = self.swap {
            let t = ease((self.tick - start) as f32 / SWAP_TICKS as f32);
            for (ship, to_pad) in [(new, true), (old, false)] {
                if let Some(sp) = self.layout.spots.iter().find(|s| s.ship == ship) {
                    let spot = (sp.x as f32, sp.y as f32);
                    let k = if to_pad { t } else { 1.0 - t };
                    let scale = sp.scale as f32 + (ps - sp.scale as f32) * k;
                    v.push((ship, lerp(spot, (px, py), k), scale, 0));
                }
            }
        }
        v
    }

    /// Whether picture point `p` is on the ship standing on the pad.
    fn pad_hit(&self, p: (i32, i32)) -> bool {
        let (px, py, ps) = self.pad();
        let half = 18.0 * ps;
        self.on_pad().is_some() && (p.0 as f32 - px).abs() < half && (p.1 as f32 - py).abs() < half
    }

    /// Draw the picture (screen pixels): room, ships, moving parts, front.
    pub fn draw_scene(&self) {
        let Some(t) = &self.tex else { return };
        let (s, ox, oy) = logic::fit((screen_width(), screen_height()));
        clear_background(BLACK);
        let at = |x: f32, y: f32| (ox + x * s, oy + y * s);
        let full = |tex: &Texture2D| {
            draw_texture_ex(
                tex,
                ox,
                oy,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(640.0 * s, 360.0 * s)),
                    ..Default::default()
                },
            )
        };
        full(&t.back);
        // Ships and moving parts, far ones first (by where they touch the
        // floor), so nearer things cover farther ones.
        enum Item<'a> {
            Spot(&'a layout::Spot),
            Pad(usize),
            Mover((usize, (f32, f32), f32, u32)),
            Anim(usize),
        }
        let mut items: Vec<(f32, Item)> = Vec::new();
        for sp in &self.layout.spots {
            items.push((sp.y as f32, Item::Spot(sp)));
        }
        if let Some(ship) = self.on_pad() {
            items.push((self.pad().1, Item::Pad(ship)));
        }
        for m in self.movers() {
            items.push(((m.1).1, Item::Mover(m)));
        }
        for (i, a) in self.layout.anims.iter().enumerate() {
            let (_, y, _) = anim_pos(&a.path, self.tick);
            items.push((y + a.frame_h as f32 / 2.0, Item::Anim(i)));
        }
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, item) in items {
            match item {
                Item::Spot(sp) => {
                    if self.ship_in_spot(sp.ship) {
                        let c = (sp.x as f32, sp.y as f32);
                        self.draw_ship(t, sp.ship, 0, c, sp.scale as f32, s, (ox, oy));
                    }
                }
                Item::Pad(ship) => {
                    let (px, py, ps) = self.pad();
                    self.draw_ship(t, ship, 0, (px, py), ps, s, (ox, oy));
                    // The picked ship's slow flashing outline.
                    if self
                        .picked_at
                        .is_some_and(|p| self.tick >= p && logic::outline_visible(self.tick - p))
                    {
                        let half = 18.0 * ps;
                        let (x, y) = at(px - half - 1.0, py - half - 1.0);
                        let side = (2.0 * half + 2.0) * s;
                        draw_rectangle_lines(x, y, side, side, s, Color::new(0.4, 1.0, 0.45, 0.8));
                    }
                }
                Item::Mover((ship, c, scale, dir)) => {
                    self.draw_ship(t, ship, dir, c, scale, s, (ox, oy));
                }
                Item::Anim(i) => {
                    let a = &self.layout.anims[i];
                    let Some(sheet) = &t.anims[i] else { continue };
                    let frame = (self.tick / a.ticks_per_frame) % a.frames;
                    let (x, y, flip) = anim_pos(&a.path, self.tick);
                    let (sx, sy) = at(x - a.frame_w as f32 / 2.0, y - a.frame_h as f32 / 2.0);
                    draw_texture_ex(
                        sheet,
                        sx.round(),
                        sy.round(),
                        WHITE,
                        DrawTextureParams {
                            source: Some(Rect::new(
                                (frame * a.frame_w) as f32,
                                0.0,
                                a.frame_w as f32,
                                a.frame_h as f32,
                            )),
                            dest_size: Some(vec2(a.frame_w as f32 * s, a.frame_h as f32 * s)),
                            flip_x: flip,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        full(&t.front);
    }

    /// A ship seen from above at `centre`: its original picture turned to
    /// `direction` (0-39, 0 = toward the bay doors at the top), with a
    /// shadow on the floor below and to the right.
    #[allow(clippy::too_many_arguments)]
    fn draw_ship(
        &self,
        t: &Textures,
        ship: usize,
        direction: u32,
        centre: (f32, f32),
        scale: f32,
        s: f32,
        (ox, oy): (f32, f32),
    ) {
        let (tex, frame, index) = if ship < 8 {
            (&t.ships, t.ship_frame, ship as u32)
        } else {
            (&t.nightwasp, t.nightwasp_frame, 0)
        };
        let (sx, sy, sw, sh) = art::ship_rect(frame, index, direction);
        let src = Rect::new(sx as f32, sy as f32, sw as f32, sh as f32);
        let size = 36.0 * scale;
        let draw = |x: f32, y: f32, c: Color| {
            draw_texture_ex(
                tex,
                (ox + x * s).round(),
                (oy + y * s).round(),
                c,
                DrawTextureParams {
                    source: Some(src),
                    dest_size: Some(vec2(size * s, size * s)),
                    ..Default::default()
                },
            );
        };
        let (left, top) = (centre.0 - size / 2.0, centre.1 - size / 2.0);
        let off = 3.0 * scale;
        draw(left + off, top + off, Color::new(0.0, 0.0, 0.0, 0.45));
        draw(left, top, WHITE);
    }

    /// Station names and open windows (HUD pixels; call after
    /// `view::ui_layer()`).
    pub fn draw_ui(&self, font: &BitmapFont) {
        let (s, ox, oy) = logic::fit((screen_width(), screen_height()));
        let ui = crate::view::ui_scale();
        if let Some(i) = self.lit_station() {
            if let Some(st) = self.layout.stations.get(i) {
                // The station's area, faintly outlined in neon green.
                let (x, y, w, h) = st.area;
                let r = Rect::new(
                    (ox + x as f32 * s) / ui,
                    (oy + y as f32 * s) / ui,
                    w as f32 * s / ui,
                    h as f32 * s / ui,
                );
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::new(0.37, 0.86, 0.32, 0.45));
                let name = &st.name;
                let tw = name.len() as f32 * BitmapFont::W;
                let cx = (ox + st.sign.0 as f32 * s) / ui;
                let cy = (oy + st.sign.1 as f32 * s) / ui - BitmapFont::H;
                let lx = (cx - tw / 2.0)
                    .clamp(4.0, crate::view::ui_w() - tw - 4.0)
                    .round();
                draw_rectangle(
                    lx - 4.0,
                    cy - 3.0,
                    tw + 8.0,
                    BitmapFont::H + 6.0,
                    Color::new(0.0, 0.05, 0.0, 0.7),
                );
                draw_rectangle_lines(
                    lx - 4.0,
                    cy - 3.0,
                    tw + 8.0,
                    BitmapFont::H + 6.0,
                    1.0,
                    Color::new(0.37, 0.86, 0.32, 0.5),
                );
                font.draw(name, lx, cy, TextColour::Green);
            }
        }
        if let Some(p) = &self.panel {
            let area = self.panel_area();
            p.draw(font, area, &self.panel_title());
        }
    }

    fn panel_title(&self) -> String {
        match self.panel {
            Some(Panel::Station { index, .. }) => self
                .layout
                .stations
                .get(index)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
            Some(Panel::LocalVs) => "Local VS.".to_owned(),
            Some(Panel::Quit { .. }) => "Quit game?".to_owned(),
            None => String::new(),
        }
    }

    /// Where the open window sits (HUD pixels): centred, a little high.
    pub fn panel_area(&self) -> Rect {
        let Some(p) = &self.panel else {
            return Rect::default();
        };
        let (w, h) = p.size(&self.panel_title());
        let x = ((crate::view::ui_w() - w) / 2.0).round();
        let y = ((crate::view::ui_h() - h) / 2.0 - 40.0).round();
        Rect::new(x, y, w, h)
    }

    /// Which panel line a HUD-pixel point is on ("Quit game?": 0 = Yes,
    /// 1 = No).
    pub fn panel_line_at(&self, p: (f32, f32)) -> Option<usize> {
        let area = self.panel_area();
        let p = vec2(p.0, p.1);
        match self.panel? {
            Panel::Station { index, .. } => (0..panels::station_entries(index).len())
                .find(|&i| Panel::line_rect(area, i).contains(p)),
            Panel::Quit { .. } => (0..2).find(|&i| Panel::answer_rect(area, i).contains(p)),
            Panel::LocalVs => None,
        }
    }
}

/// A moving part's place: back and forth along its path at `ANIM_SPEED`;
/// `flip` while going back (so a cart faces where it goes).
fn anim_pos(path: &[(i32, i32)], tick: u32) -> (f32, f32, bool) {
    let len: f32 = path
        .windows(2)
        .map(|w| ((w[1].0 - w[0].0) as f32).hypot((w[1].1 - w[0].1) as f32))
        .sum();
    if len <= 0.0 {
        let p = path.first().copied().unwrap_or((0, 0));
        return (p.0 as f32, p.1 as f32, false);
    }
    let period = 2.0 * len / ANIM_SPEED;
    let phase = (tick as f32 % period) / period * 2.0;
    let (t, back) = if phase <= 1.0 {
        (phase, false)
    } else {
        (2.0 - phase, true)
    };
    let (x, y) = logic::path_pos(path, t);
    (x, y, back)
}

#[cfg(test)]
mod tests {
    use super::logic::{DEPARTURE_TICKS, LANDING_TICKS, SPIN_TICKS, SWAP_TICKS};
    use super::*;
    use crate::ui::{BarMode, BarState, Menu, MenuKeys};
    use sim::settings::ShipKind;

    fn hangar(landing: bool) -> Hangar {
        let l = layout::parse(include_str!("../../../../assets/hangar/layout.txt")).unwrap();
        Hangar::for_test(l, ShipKind::Warbird, landing)
    }

    fn idle() -> HangarInput {
        HangarInput::default()
    }

    fn keys(f: fn(&mut MenuKeys)) -> HangarInput {
        let mut k = MenuKeys::default();
        f(&mut k);
        HangarInput {
            keys: k,
            ..Default::default()
        }
    }

    #[test]
    fn quit_can_be_answered_yes() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        h.update(&keys(|k| k.menu = true), &mut bar);
        h.update(&keys(|k| k.left = true), &mut bar);
        assert_eq!(h.panel, Some(panels::Panel::Quit { yes: true }));
        assert_eq!(
            h.update(&keys(|k| k.enter = true), &mut bar),
            Some(HangarEvent::Quit)
        );
    }

    #[test]
    fn quit_answer_by_mouse() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        h.update(&keys(|k| k.menu = true), &mut bar);
        let click_yes = HangarInput {
            panel_line: Some(0),
            ..Default::default()
        };
        assert_eq!(h.update(&click_yes, &mut bar), Some(HangarEvent::Quit));
    }

    #[test]
    fn bar_click_while_a_panel_is_open() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        h.panel = Some(panels::Panel::station(2));
        let click = HangarInput {
            bar_mouse: Some(Action::OpenSettings),
            bar_busy: true,
            ..Default::default()
        };
        assert_eq!(h.update(&click, &mut bar), Some(HangarEvent::OpenSettings));
        assert_eq!(h.panel, None);
    }

    #[test]
    fn time_not_frames() {
        // At a high frame rate each update carries less time: the landing
        // still lasts LANDING_TICKS hundredths of a second.
        let mut h = hangar(true);
        let mut bar = BarState::new(BarMode::Hangar);
        let fast = HangarInput {
            ticks: 0,
            ..Default::default()
        };
        for _ in 0..LANDING_TICKS * 2 {
            h.update(&fast, &mut bar);
        }
        assert_eq!(h.on_pad(), None, "no time has passed");
        let slow = HangarInput {
            ticks: 3,
            ..Default::default()
        };
        for _ in 0..(LANDING_TICKS + SPIN_TICKS) / 3 + 1 {
            h.update(&slow, &mut bar);
        }
        assert_eq!(h.on_pad(), Some(0));
    }

    #[test]
    fn landing_ends_on_the_pad() {
        let mut h = hangar(true);
        let mut bar = BarState::new(BarMode::Hangar);
        assert_eq!(h.on_pad(), None, "still flying in");
        assert!(!h.ship_in_spot(0), "the picked ship is never in its spot");
        assert!(h.ship_in_spot(3));
        for _ in 0..LANDING_TICKS + SPIN_TICKS {
            h.update(&idle(), &mut bar);
        }
        assert_eq!(h.on_pad(), Some(0));
        assert!(!h.ship_in_spot(0));
    }

    #[test]
    fn any_key_skips_landing() {
        let mut h = hangar(true);
        let mut bar = BarState::new(BarMode::Hangar);
        let input = HangarInput {
            keys: MenuKeys {
                enter: true,
                ..Default::default()
            },
            ..Default::default()
        };
        h.update(&input, &mut bar);
        assert_eq!(h.on_pad(), Some(0));
        assert_eq!(h.panel, None, "the skipping key does nothing else");
    }

    #[test]
    fn click_rolls_ship_onto_the_pad() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        assert_eq!(h.picked(), ShipKind::Warbird);
        assert_eq!(h.on_pad(), Some(0));
        let spot = h.layout.spots.iter().find(|s| s.ship == 3).unwrap().clone();
        let input = HangarInput {
            mouse: Some((spot.x, spot.y)),
            click: true,
            ..Default::default()
        };
        h.update(&input, &mut bar);
        assert_eq!(h.picked(), ShipKind::Leviathan);
        assert!(!h.ship_in_spot(3), "on its way to the pad");
        assert!(!h.ship_in_spot(0), "on its way back to its spot");
        assert_eq!(h.on_pad(), None);
        for _ in 0..SWAP_TICKS {
            h.update(&idle(), &mut bar);
        }
        assert_eq!(h.on_pad(), Some(3));
        assert!(h.ship_in_spot(0));
    }

    #[test]
    fn enter_zone_departs_after_animation() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        bar.open = Some(Menu::Zones);
        let enter = HangarInput {
            keys: MenuKeys {
                enter: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(h.update(&enter, &mut bar), None);
        assert_eq!(h.on_pad(), None, "the picked ship has left the pad");
        let mut last = None;
        for _ in 0..DEPARTURE_TICKS {
            last = h.update(&idle(), &mut bar);
        }
        assert_eq!(last, Some(HangarEvent::Depart(ShipKind::Warbird, 0)));
    }

    #[test]
    fn esc_asks_quit_and_arrows_reach_stations() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        let key = |f: fn(&mut MenuKeys)| {
            let mut k = MenuKeys::default();
            f(&mut k);
            HangarInput {
                keys: k,
                ..Default::default()
            }
        };
        h.update(&key(|k| k.menu = true), &mut bar);
        assert_eq!(h.panel, Some(panels::Panel::Quit { yes: false }));
        h.update(&key(|k| k.menu = true), &mut bar);
        assert_eq!(h.panel, None);
        h.update(&key(|k| k.right = true), &mut bar);
        assert_eq!(h.focus, Some(logic::Focus::Station(0)));
        h.update(&key(|k| k.enter = true), &mut bar);
        assert_eq!(h.panel, Some(panels::Panel::station(0)));
        // Right from an open station menu moves on to the next station.
        h.update(&key(|k| k.right = true), &mut bar);
        assert_eq!(h.panel, None);
        assert_eq!(h.focus, Some(logic::Focus::Station(1)));
    }
}
