//! The bottom menu bar and its pop-up menus, after the owner's mockups
//! (`docs/mockups/`). Sizes and colours are measured from the 1920 x 1080
//! mockup and drawn at 1:1 pixels, centred along the bottom of the screen.
//!
//! Esc switches the bar into "selectable" mode and opens Ships; flying (and
//! everything else in game) carries on. While selectable: 1-8 pick a ship,
//! A expands Arenas, Z Zones, H To Hangar ("Return to hangar?" with a red
//! tick moved by PgUp/PgDn, Enter to confirm), O opens Options (the
//! Settings window); Esc returns to Ships, or closes when Ships is already
//! open. (Esc is the Menu key in Settings > Keys and can be changed.) Buttons also open by mouse click.
//! Outside selectable mode the keyboard types into chat.

use crate::art::{self, Rgba};
use crate::view;
use macroquad::prelude::*;
use sim::settings::ShipKind;

/// Mockup colours.
const FILL: Color = rgb(10, 25, 10);
const LABEL: Color = rgb(95, 219, 81);
const LIT_FILL: Color = rgb(59, 136, 51);
const HINT: Color = rgb(154, 153, 146);
/// The 3-pixel frame "tube", outside to inside.
const TUBE: [Color; 3] = [rgb(82, 82, 82), rgb(107, 99, 99), rgb(132, 132, 132)];
/// Zone list scanlines.
const SCAN_DARK: Color = rgb(1, 1, 1);
const SCAN_GREEN: Color = rgb(15, 66, 42);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Colours of the original `tallfont` (one band each).
#[derive(Clone, Copy)]
pub enum TextColour {
    White = 0,
    Green = 1,
    Blue = 2,
    /// The deep red band (headings in Settings).
    Crimson = 3,
    Yellow = 4,
    Red = 6,
}

/// The original Continuum 8 x 12 pixel font (`tallfont.bm2`).
pub struct BitmapFont {
    texture: Texture2D,
}

impl BitmapFont {
    pub const W: f32 = 8.0;
    pub const H: f32 = 12.0;

    pub fn new(image: &Rgba) -> Self {
        let texture = Texture2D::from_rgba8(image.width as u16, image.height as u16, &image.pixels);
        texture.set_filter(FilterMode::Nearest);
        Self { texture }
    }

    /// Draw `text` with its top-left corner at (x, y).
    pub fn draw(&self, text: &str, x: f32, y: f32, colour: TextColour) {
        let band = colour as u32 * 2;
        for (i, ch) in text.chars().enumerate() {
            let c = ch as u32;
            if !(33..128).contains(&c) {
                continue;
            }
            let n = c - 32;
            let (col, row) = (n % 48, band + n / 48);
            draw_texture_ex(
                &self.texture,
                (x + i as f32 * Self::W).round(),
                y.round(),
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(
                        col as f32 * Self::W,
                        row as f32 * Self::H,
                        Self::W,
                        Self::H,
                    )),
                    ..Default::default()
                },
            );
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Ships,
    Arenas,
    Zones,
    Hangar,
    Options,
}

/// What the player asked for this frame.
pub enum Action {
    ChangeShip(ShipKind),
    ReturnToHangar,
    OpenSettings,
}

/// A button's place, relative to the screen's bottom centre, from the
/// mockup (x from 960, width, height of its open pop-up).
struct Slot {
    menu: Menu,
    label: &'static str,
    hint: Option<&'static str>,
    left: f32,
    width: f32,
    popup_height: f32,
}

const SLOTS: [Slot; 5] = [
    Slot {
        menu: Menu::Ships,
        label: "-= Ships =-",
        hint: Some("ESC+#"),
        left: -470.0,
        width: 115.0,
        popup_height: 160.0,
    },
    Slot {
        menu: Menu::Arenas,
        label: "-= Arenas =-",
        hint: Some("ESC+A"),
        left: -250.0,
        width: 170.0,
        popup_height: 111.0,
    },
    Slot {
        menu: Menu::Zones,
        label: "-= Zones =-",
        hint: None,
        left: 25.0,
        width: 170.0,
        popup_height: 380.0,
    },
    Slot {
        menu: Menu::Hangar,
        label: "-= To Hangar =-",
        hint: None,
        left: 300.0,
        width: 170.0,
        popup_height: 111.0,
    },
    // Owner, 2026-11-28: an Options item for the Settings window. It opens
    // the window rather than a pop-up. Same spacing as the others.
    Slot {
        menu: Menu::Options,
        label: "-= Options =-",
        hint: Some("ESC+O"),
        left: 575.0,
        width: 150.0,
        popup_height: 0.0,
    },
];
/// The bar is centred with its key hints: the Options button made it
/// wider on the right, so everything moves left by half of that.
const BAR_SHIFT: f32 = -96.0;
const BUTTON_H: f32 = 22.0;
const BOTTOM_GAP: f32 = 5.0;
/// The zone frame art is wider than its button: its left edge sits 105 px
/// left of the button.
const ZONES_ART_LEFT: f32 = -80.0;

pub struct MenuBar {
    /// The expanded menu; `Some` means the bar is in selectable mode.
    pub open: Option<Menu>,
    /// "Return to hangar?" answer under the red tick (true = Yes).
    pub hangar_yes: bool,
    pub font: BitmapFont,
    tick: Texture2D,
    label_font: Font,
    zones_art: Texture2D,
}

impl MenuBar {
    pub fn new(font: BitmapFont, label_font: Font, zones_art: &Rgba, ticks: &Rgba) -> Self {
        let tex = |img: &Rgba| {
            let t = Texture2D::from_rgba8(img.width as u16, img.height as u16, &img.pixels);
            t.set_filter(FilterMode::Nearest);
            t
        };
        Self {
            open: None,
            hangar_yes: false,
            font,
            tick: tex(ticks),
            label_font,
            zones_art: tex(zones_art),
        }
    }

    /// True while the keyboard belongs to the menus (not to chat).
    pub fn selectable(&self) -> bool {
        self.open.is_some()
    }

    fn open_menu(&mut self, menu: Menu) {
        if menu == Menu::Hangar && self.open != Some(Menu::Hangar) {
            self.hangar_yes = false;
        }
        self.open = Some(menu);
    }

    fn button_rect(slot: &Slot) -> Rect {
        let x = (view::ui_w() / 2.0 + BAR_SHIFT + slot.left).round();
        let y = view::ui_h() - BOTTOM_GAP - BUTTON_H;
        Rect::new(x, y, slot.width, BUTTON_H)
    }

    fn popup_rect(slot: &Slot) -> Rect {
        let b = Self::button_rect(slot);
        if slot.menu == Menu::Zones {
            let x = (view::ui_w() / 2.0 + BAR_SHIFT + ZONES_ART_LEFT).round();
            return Rect::new(
                x,
                view::ui_h() - slot.popup_height,
                382.0,
                slot.popup_height,
            );
        }
        Rect::new(b.x, b.y + b.h - slot.popup_height, b.w, slot.popup_height)
    }

    /// Keyboard and mouse handling. `menu_key` is the Menu key (Esc) this
    /// frame. Returns what the player chose.
    pub fn update(&mut self, menu_key: bool) -> Option<Action> {
        let mut action = None;
        if menu_key {
            if self.open == Some(Menu::Ships) {
                self.open = None;
            } else {
                self.open_menu(Menu::Ships);
            }
        } else if self.open.is_some() {
            const SHIP_KEYS: [KeyCode; 9] = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
                KeyCode::Key9,
            ];
            for (i, key) in SHIP_KEYS.into_iter().enumerate() {
                if is_key_pressed(key) {
                    action = Some(Action::ChangeShip(ShipKind::ALL[i]));
                    self.open = None;
                }
            }
            for (key, menu) in [
                (KeyCode::A, Menu::Arenas),
                (KeyCode::Z, Menu::Zones),
                (KeyCode::H, Menu::Hangar),
            ] {
                if is_key_pressed(key) {
                    self.open_menu(menu);
                }
            }
            if is_key_pressed(KeyCode::O) {
                self.open = None;
                action = Some(Action::OpenSettings);
            }
            if self.open == Some(Menu::Hangar) {
                if is_key_pressed(KeyCode::PageUp) {
                    self.hangar_yes = true;
                }
                if is_key_pressed(KeyCode::PageDown) {
                    self.hangar_yes = false;
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                    if self.hangar_yes {
                        action = Some(Action::ReturnToHangar);
                    }
                    self.open = None;
                }
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = view::ui_mouse();
            let p = vec2(mx, my);
            let clicked_button = SLOTS.iter().find(|s| Self::button_rect(s).contains(p));
            if let Some(slot) = clicked_button.filter(|s| s.menu == Menu::Options) {
                let _ = slot;
                self.open = None;
                action = Some(Action::OpenSettings);
            } else if let Some(slot) = clicked_button {
                self.open = if self.open == Some(slot.menu) {
                    None
                } else {
                    Some(slot.menu)
                };
            } else if self.open == Some(Menu::Ships) {
                // A click on a ship line picks that ship.
                let slot = &SLOTS[0];
                let r = Self::popup_rect(slot);
                let line = ((my - (r.y + 6.0)) / BitmapFont::H).floor();
                if r.contains(p) && (0.0..9.0).contains(&line) {
                    action = Some(Action::ChangeShip(ShipKind::ALL[line as usize]));
                    self.open = None;
                }
            } else if let Some(open) = self.open {
                let slot = SLOTS.iter().find(|s| s.menu == open).unwrap();
                if !Self::popup_rect(slot).contains(p) {
                    self.open = None;
                }
            }
        }
        action
    }

    /// Draw the bar; `options_lit` while the Settings window is open.
    pub fn draw(&self, options_lit: bool) {
        for slot in &SLOTS {
            if let Some(hint) = slot.hint {
                let b = Self::button_rect(slot);
                let d = measure_text(hint, Some(&self.label_font), 15, 1.0);
                draw_text_ex(
                    hint,
                    (b.x - d.width - 12.0).round(),
                    (b.y + b.h / 2.0 + d.offset_y / 2.0).round(),
                    TextParams {
                        font: Some(&self.label_font),
                        font_size: 15,
                        color: HINT,
                        ..Default::default()
                    },
                );
            }
            if self.open == Some(slot.menu) {
                self.draw_popup(slot);
            } else {
                let lit = slot.menu == Menu::Options && options_lit;
                self.draw_button(Self::button_rect(slot), slot.label, lit);
            }
        }
    }

    fn draw_button(&self, r: Rect, label: &str, lit: bool) {
        tube_frame(r, if lit { LIT_FILL } else { FILL });
        let d = measure_text(label, Some(&self.label_font), 17, 1.0);
        draw_text_ex(
            label,
            (r.x + (r.w - d.width) / 2.0).round(),
            (r.y + r.h / 2.0 + d.offset_y / 2.0).round(),
            TextParams {
                font: Some(&self.label_font),
                font_size: 14,
                color: LABEL,
                ..Default::default()
            },
        );
    }

    fn draw_popup(&self, slot: &Slot) {
        let r = Self::popup_rect(slot);
        if slot.menu == Menu::Zones {
            draw_texture(&self.zones_art, r.x, r.y, WHITE);
            // Our own lit button below the frame (the mockup's bezel bar is
            // not part of the menu).
            self.draw_button(Self::button_rect(slot), slot.label, true);
            // Blank the list area with scanlines, then the placeholder.
            let (lx, ly, lw, lh) = (r.x + 8.0, r.y + 36.0, 347.0, 308.0);
            for i in 0..lh as i32 {
                let c = if i % 2 == 0 { SCAN_GREEN } else { SCAN_DARK };
                draw_rectangle(lx, ly + i as f32, lw, 1.0, c);
            }
            let lines = [
                "Zone list goes here.",
                "",
                "It fills in from the open",
                "zone directory (Milestone 7).",
            ];
            for (i, line) in lines.iter().enumerate() {
                self.font.draw(
                    line,
                    lx + 8.0,
                    ly + 8.0 + i as f32 * BitmapFont::H,
                    TextColour::Green,
                );
            }
            return;
        }
        let b = Self::button_rect(slot);
        // Panel above the button, sharing its sides; the button's top tube
        // is the divider.
        tube_frame(Rect::new(r.x, r.y, r.w, b.y - r.y + 3.0), FILL);
        self.draw_button(b, slot.label, false);
        let (tx, ty) = (r.x + 7.0, r.y + 6.0);
        match slot.menu {
            Menu::Ships => {
                for (i, kind) in ShipKind::ALL.iter().enumerate() {
                    self.font.draw(
                        &format!("{} = {:?}", i + 1, kind),
                        tx,
                        ty + i as f32 * BitmapFont::H,
                        TextColour::White,
                    );
                }
                self.font.draw(
                    "S = Spectator",
                    tx,
                    ty + 9.0 * BitmapFont::H,
                    TextColour::White,
                );
            }
            Menu::Arenas => {
                self.font
                    .draw("Arena-name     Count", tx, ty, TextColour::Green);
                draw_rectangle(r.x + 3.0, ty + BitmapFont::H + 2.0, r.w - 6.0, 1.0, TUBE[2]);
                self.font
                    .draw("(Arenas appear", tx, ty + 18.0, TextColour::Yellow);
                self.font.draw(
                    " here with the",
                    tx,
                    ty + 18.0 + BitmapFont::H,
                    TextColour::White,
                );
                self.font.draw(
                    " server, M3)",
                    tx,
                    ty + 18.0 + 2.0 * BitmapFont::H,
                    TextColour::White,
                );
            }
            Menu::Hangar => {
                self.font
                    .draw("Return to hangar?", tx, ty, TextColour::Green);
                for (i, (answer, yes)) in [("Yes", true), ("No", false)].into_iter().enumerate() {
                    let y = ty + (2 + i) as f32 * BitmapFont::H;
                    self.font.draw(answer, tx + 14.0, y, TextColour::White);
                    if self.hangar_yes == yes {
                        // The roster's red selection tick (spectate.bm2, frame 0).
                        draw_texture_ex(
                            &self.tick,
                            tx + 2.0,
                            y + 2.0,
                            WHITE,
                            DrawTextureParams {
                                source: Some(Rect::new(0.0, 0.0, 8.0, 8.0)),
                                ..Default::default()
                            },
                        );
                    }
                }
                self.font.draw(
                    "PgUp/PgDn, Enter",
                    tx,
                    ty + 5.0 * BitmapFont::H,
                    TextColour::Green,
                );
            }
            Menu::Zones | Menu::Options => {}
        }
    }
}

/// The mockup's 3-pixel rounded frame with `fill` inside.
pub fn tube_frame(r: Rect, fill: Color) {
    draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, fill);
    for (i, c) in TUBE.iter().enumerate() {
        let i = i as f32;
        // Each ring is a rectangle outline with its corner pixel left out,
        // which gives the rounded look.
        let (x0, y0, x1, y1) = (r.x + i, r.y + i, r.x + r.w - 1.0 - i, r.y + r.h - 1.0 - i);
        draw_rectangle(x0 + 1.0, y0, x1 - x0 - 1.0, 1.0, *c);
        draw_rectangle(x0 + 1.0, y1, x1 - x0 - 1.0, 1.0, *c);
        draw_rectangle(x0, y0 + 1.0, 1.0, y1 - y0 - 1.0, *c);
        draw_rectangle(x1, y0 + 1.0, 1.0, y1 - y0 - 1.0, *c);
    }
}

/// Decode the built-in menu art.
pub fn zones_frame() -> Rgba {
    art::decode(include_bytes!("../../../assets/ui/zones-frame.png")).expect("built-in zone frame")
}

/// Decode the built-in roster ticks (`spectate.bm2`, 11 frames of 8 x 8).
pub fn ticks() -> Rgba {
    let mut img = art::decode(include_bytes!("../../../assets/graphics/spectate.bm2"))
        .expect("built-in ticks");
    img.black_to_transparent();
    img
}

/// Decode the built-in text font.
pub fn tallfont() -> Rgba {
    let mut img = art::decode(include_bytes!("../../../assets/graphics/tallfont.bm2"))
        .expect("built-in font");
    img.black_to_transparent();
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_menu_art_has_expected_sizes() {
        let f = tallfont();
        assert_eq!((f.width, f.height), (384, 192));
        let z = zones_frame();
        assert_eq!((z.width, z.height), (382, 351));
    }

    #[test]
    fn slots_match_mockup_layout() {
        // Mockup x positions minus the screen centre (960).
        // (The bar as a whole moves by BAR_SHIFT to fit Options.)
        let lefts: Vec<f32> = SLOTS.iter().map(|s| s.left).collect();
        assert_eq!(
            lefts,
            [
                490.0 - 960.0,
                710.0 - 960.0,
                985.0 - 960.0,
                1260.0 - 960.0,
                1260.0 + 170.0 + 105.0 - 960.0
            ]
        );
        assert_eq!(ZONES_ART_LEFT, 880.0 - 960.0);
    }
}
