//! The hangar ("Hangar 18"): the home screen, a still pixel-art picture
//! (design: docs/superpowers/specs/2026-11-29-hangar-design.md).

pub mod layout;
pub mod logic;
pub mod panels;

use crate::art::{self, Art, Rgba};
use crate::ui::{Action, BarState, BitmapFont, Menu, MenuKeys, TextColour};
use logic::{Focus, DEPARTURE_TICKS, LANDING_TICKS};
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
        "door_light.png",
        include_bytes!("../../../../assets/hangar/anims/door_light.png"),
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
        "screen.png",
        include_bytes!("../../../../assets/hangar/anims/screen.png"),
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
#[derive(Clone, Copy, Debug, Default)]
pub struct HangarInput {
    pub keys: MenuKeys,
    /// The mouse in picture pixels (None outside the window).
    pub mouse: Option<(i32, i32)>,
    pub click: bool,
    /// What a click on the menu bar chose this frame.
    pub bar_mouse: Option<Action>,
    /// A click on a line of the open panel.
    pub panel_line: Option<usize>,
}

struct Textures {
    back: Texture2D,
    front: Texture2D,
    anims: Vec<Option<Texture2D>>,
    ships: Texture2D,
    nightwasp: Texture2D,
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
        let layout = std::env::current_exe()
            .ok()
            .and_then(|e| std::fs::read_to_string(e.parent()?.join("hangar/layout.txt")).ok())
            .and_then(|t| layout::parse(&t).ok())
            .unwrap_or_else(|| layout::parse(BUILT_IN_LAYOUT).expect("built-in hangar layout"));
        let blank = Rgba::new(640, 360);
        let textures = Textures {
            back: tex(&load_picture("back.png").unwrap_or_else(|| blank.clone())),
            front: tex(&load_picture("front.png").unwrap_or(blank)),
            anims: layout
                .anims
                .iter()
                .map(|a| load_picture(&a.sheet).map(|i| tex(&i)))
                .collect(),
            ships: tex(&art.ships),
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

    /// Whether a ship is standing in its spot (not landing or leaving).
    pub fn ship_in_spot(&self, ship: usize) -> bool {
        let landing = self.landing.is_some_and(|(s, _)| s == ship);
        let leaving = self.departing.is_some() && ship == self.picked_index();
        !landing && !leaving
    }

    /// True while a ship is flying (for the engine sound).
    pub fn engine_on(&self) -> bool {
        self.landing.is_some() || self.departing.is_some()
    }

    /// One update (one frame).
    pub fn update(&mut self, input: &HangarInput, bar: &mut BarState) -> Option<HangarEvent> {
        self.tick += 1;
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
        // Landing: any key or click skips, and does nothing else.
        if let Some((_, start)) = self.landing {
            if any {
                self.landing = None;
                return None;
            }
            if self.tick - start >= LANDING_TICKS {
                self.landing = None;
            }
        }
        // An open window takes the keys (Left/Right move on along the loop).
        if let Some(panel) = &mut self.panel {
            if !(k.left || k.right) {
                if let Some(line) = input.panel_line {
                    panel.click_line(line);
                    return None;
                }
                match panel.update(k) {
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
        // The menu bar: clicks, and keys while a pop-up is open.
        let bar_action = input.bar_mouse.or_else(|| {
            (bar.open.is_some() && !(k.left || k.right))
                .then(|| bar.keys(*k))
                .flatten()
        });
        let bar_took_keys = bar.open.is_some() || input.bar_mouse.is_some();
        match bar_action {
            Some(Action::EnterZone(zone)) => {
                self.departing = Some((zone, self.tick));
                return None;
            }
            Some(Action::OpenSettings) => return Some(HangarEvent::OpenSettings),
            Some(Action::OpenLocalVs) => {
                self.focus = Some(Focus::LocalVs);
                self.panel = Some(Panel::LocalVs);
                return None;
            }
            _ => {}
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
        if bar_took_keys {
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
        // The mouse over the picture.
        self.hover = input.mouse.and_then(|p| logic::station_at(&self.layout, p));
        if input.click {
            if let Some(p) = input.mouse {
                if let Some(i) = logic::station_at(&self.layout, p) {
                    self.focus = Some(Focus::Station(i));
                    self.panel = Some(Panel::station(i));
                } else if let Some(spot) = logic::spot_at(&self.layout, p) {
                    let ship = self.layout.spots[spot].ship;
                    if let Some(kind) = ShipKind::ALL.get(ship) {
                        self.picked = *kind;
                        self.picked_at = Some(self.tick);
                    }
                }
            }
        }
        None
    }

    /// The station whose name shows (arrow-key focus, else the mouse).
    fn lit_station(&self) -> Option<usize> {
        match self.focus {
            Some(Focus::Station(i)) => Some(i),
            _ => self.hover,
        }
    }

    /// A flying ship's place and size (landing: door → runway → spot;
    /// leaving: the other way).
    fn flying(&self) -> Option<(usize, (f32, f32), f32)> {
        let (ship, t) = if let Some((ship, start)) = self.landing {
            (ship, (self.tick - start) as f32 / LANDING_TICKS as f32)
        } else if let Some((_, start)) = self.departing {
            (
                self.picked_index(),
                1.0 - (self.tick - start) as f32 / DEPARTURE_TICKS as f32,
            )
        } else {
            return None;
        };
        let spot = self.layout.spots.iter().find(|s| s.ship == ship)?;
        // Up the runway from below the screen to the spot's row, then
        // across to the spot.
        let start = *self.layout.runway.first()?;
        let path = [start, (start.0, spot.y), (spot.x, spot.y)];
        let t = t.clamp(0.0, 1.0);
        // Ease in and out.
        let e = t * t * (3.0 - 2.0 * t);
        let pos = logic::path_pos(&path, e);
        Some((ship, pos, flying_scale(pos.1, spot)))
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
            Anim(usize),
            Flying,
        }
        let mut items: Vec<(f32, Item)> = Vec::new();
        for sp in &self.layout.spots {
            items.push((sp.y as f32, Item::Spot(sp)));
        }
        for (i, a) in self.layout.anims.iter().enumerate() {
            let (_, y, _) = anim_pos(&a.path, self.tick);
            items.push((y + a.frame_h as f32 / 2.0, Item::Anim(i)));
        }
        if let Some((_, (_, y), _)) = self.flying() {
            items.push((y, Item::Flying));
        }
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, item) in items {
            match item {
                Item::Spot(sp) => {
                    if !self.ship_in_spot(sp.ship) {
                        continue;
                    }
                    self.draw_ship(
                        t,
                        sp.ship,
                        true,
                        (sp.x as f32, sp.y as f32),
                        sp.scale as f32,
                        s,
                        (ox, oy),
                    );
                    let picked = sp.ship == self.picked_index();
                    if picked
                        && self
                            .picked_at
                            .is_some_and(|p| logic::outline_visible(self.tick - p))
                    {
                        let k = sp.scale as f32;
                        let h = (36.0 * logic::SQUASH).round() * k + (logic::LIFT + 1) as f32 * k;
                        let (x, y) = at(sp.x as f32 - 18.0 * k - 1.0, sp.y as f32 - h - 1.0);
                        draw_rectangle_lines(
                            x,
                            y,
                            (36.0 * k + 2.0) * s,
                            (h + 3.0) * s,
                            s,
                            Color::new(0.4, 1.0, 0.45, 0.8),
                        );
                    }
                }
                Item::Flying => {
                    if let Some((ship, (x, y), scale)) = self.flying() {
                        let toward = self.departing.is_some();
                        self.draw_ship(t, ship, toward, (x, y), scale, s, (ox, oy));
                    }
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

    /// A ship standing (or rolling) on the floor at `foot`: its own
    /// top-down picture facing you (`toward`) or away, seen from a little
    /// above (squashed), lifted off the floor with a few pixels of body
    /// thickness and a shadow underneath. Angle and perspective only; the
    /// picture itself is the original.
    #[allow(clippy::too_many_arguments)]
    fn draw_ship(
        &self,
        t: &Textures,
        ship: usize,
        toward: bool,
        foot: (f32, f32),
        scale: f32,
        s: f32,
        (ox, oy): (f32, f32),
    ) {
        let direction = if toward { 20 } else { 0 };
        let (tex, (sx, sy, sw, sh)) = if ship < 8 {
            (&t.ships, art::ship_rect(36, ship as u32, direction))
        } else {
            (&t.nightwasp, art::ship_rect(36, 0, direction))
        };
        let src = Rect::new(sx as f32, sy as f32, sw as f32, sh as f32);
        let w = 36.0 * scale;
        let h = (36.0 * scale * logic::SQUASH).round();
        let lift = logic::LIFT as f32 * scale;
        let draw = |x: f32, y: f32, w: f32, h: f32, c: Color| {
            draw_texture_ex(
                tex,
                (ox + x * s).round(),
                (oy + y * s).round(),
                c,
                DrawTextureParams {
                    source: Some(src),
                    dest_size: Some(vec2(w * s, h * s)),
                    ..Default::default()
                },
            );
        };
        let left = foot.0 - w / 2.0;
        // Shadow on the floor.
        draw(
            left,
            foot.1 - h / 4.0,
            w,
            (h / 2.0).max(2.0),
            Color::new(0.0, 0.0, 0.0, 0.45),
        );
        // Body thickness, then the top.
        let top = foot.1 - h - lift;
        let thick = (logic::THICKNESS as f32 * scale).round().max(1.0) as i32;
        for k in (1..=thick).rev() {
            draw(
                left,
                top + k as f32,
                w,
                h,
                Color::new(0.35, 0.35, 0.35, 1.0),
            );
        }
        draw(left, top, w, h, WHITE);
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

    /// Which panel line a HUD-pixel point is on.
    pub fn panel_line_at(&self, p: (f32, f32)) -> Option<usize> {
        let Some(Panel::Station { index, .. }) = self.panel else {
            return None;
        };
        let area = self.panel_area();
        (0..panels::station_entries(index).len())
            .find(|&i| Panel::line_rect(area, i).contains(vec2(p.0, p.1)))
    }
}

/// A rolling ship's size: bigger the nearer it is to you (lower on the
/// screen), matching the parked ships at their rows.
fn flying_scale(y: f32, spot: &layout::Spot) -> f32 {
    let horizon = 118.0;
    let k = spot.scale as f32 / (spot.y as f32 - horizon).max(1.0);
    ((y - horizon) * k).clamp(0.5, 6.0)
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
    use super::logic::{DEPARTURE_TICKS, LANDING_TICKS};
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

    #[test]
    fn landing_spot_empty_until_arrival() {
        let mut h = hangar(true);
        let mut bar = BarState::new(BarMode::Hangar);
        assert!(!h.ship_in_spot(0));
        assert!(h.ship_in_spot(3));
        for _ in 0..LANDING_TICKS {
            h.update(&idle(), &mut bar);
        }
        assert!(h.ship_in_spot(0));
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
        assert!(h.ship_in_spot(0));
        assert_eq!(h.panel, None, "the skipping key does nothing else");
    }

    #[test]
    fn click_picks_ship() {
        let mut h = hangar(false);
        let mut bar = BarState::new(BarMode::Hangar);
        assert_eq!(h.picked(), ShipKind::Warbird);
        let spot = h.layout.spots.iter().find(|s| s.ship == 3).unwrap().clone();
        let input = HangarInput {
            mouse: Some((spot.x, spot.y)),
            click: true,
            ..Default::default()
        };
        h.update(&input, &mut bar);
        assert_eq!(h.picked(), ShipKind::Leviathan);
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
        assert!(!h.ship_in_spot(0), "the picked ship has left its spot");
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
