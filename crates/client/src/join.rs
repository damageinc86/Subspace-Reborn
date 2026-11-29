//! The join screen, after Continuum's (C nullspace `Game::RenderJoin`,
//! read for facts): black space with moving stars, the ship in the middle,
//! one line of blue text at 80 % of the height: "Connecting to server",
//! "Downloading level: N%" (only when there is a level to download),
//! "Entering arena". Ours (owner, 2026-11-29): the ship that just left the
//! hangar, with its engine trail, and stars streaking past with a faint
//! glowing trail.

use crate::art::{self, Art, Effect};
use crate::ui::{BitmapFont, TextColour};
use macroquad::prelude::*;
use sim::settings::ShipKind;

/// Phase lengths for the local zone (frames).
const CONNECTING: u32 = 60;
const DOWNLOADING: u32 = 80;
const ENTERING: u32 = 60;
/// The join screen fades in over the hangar (hundredths of a second).
pub const FADE_TICKS: u32 = 50;

pub struct Join {
    ship: ShipKind,
    tick: u32,
}

impl Join {
    /// Joining the local test zone: the map and settings "load" from disk
    /// in a blink, so each line is held long enough to be seen.
    pub fn local(ship: ShipKind) -> Self {
        Self { ship, tick: 0 }
    }

    pub fn ship(&self) -> ShipKind {
        self.ship
    }

    /// `ticks` hundredths of a second have passed; true when the zone has
    /// been entered.
    pub fn update(&mut self, ticks: u32) -> bool {
        self.tick += ticks;
        self.tick >= CONNECTING + DOWNLOADING + ENTERING
    }

    /// How far the screen has faded in (0 to 1).
    pub fn fade(&self) -> f32 {
        (self.tick as f32 / FADE_TICKS as f32).min(1.0)
    }

    /// The line of text under the ship.
    pub fn text(&self) -> Option<String> {
        let t = self.tick;
        Some(if t < CONNECTING {
            "Connecting to server".to_owned()
        } else if t < CONNECTING + DOWNLOADING {
            let p = (t - CONNECTING) * 100 / (DOWNLOADING - 1);
            format!("Downloading level: {}%", p.min(100))
        } else {
            "Entering arena".to_owned()
        })
    }

    /// Draw (HUD pixels, after `view::ui_layer()`).
    pub fn draw(
        &self,
        art: &Art,
        ships_tex: &Texture2D,
        nightwasp_tex: &Texture2D,
        effect_tex: &[Texture2D],
        font: &BitmapFont,
    ) {
        let (w, h) = (crate::view::ui_w(), crate::view::ui_h());
        let fade = self.fade();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, fade));
        // Stars streaking down past the ship, each with a fading trail and
        // a faint glow.
        for i in 0..140u32 {
            let hash = i.wrapping_mul(2_654_435_761);
            let speed = 1.0 + (hash % 7) as f32 * 0.9;
            let x = (hash % 10_007) as f32 / 10_007.0 * w;
            let y0 = ((hash >> 8) % 10_007) as f32 / 10_007.0 * h;
            let y = (y0 + speed * self.tick as f32 * 1.6) % (h + 40.0) - 20.0;
            let b = 0.35 + (hash % 5) as f32 * 0.12;
            let trail = 6.0 + speed * 2.4;
            for k in 0..trail as u32 {
                let a = b * (1.0 - k as f32 / trail) * 0.5;
                draw_rectangle(
                    x.round(),
                    (y - k as f32).round(),
                    1.0,
                    1.0,
                    Color::new(0.6, 0.7, 1.0, a),
                );
            }
            draw_rectangle(
                x.round() - 1.0,
                y.round() - 1.0,
                3.0,
                3.0,
                Color::new(0.5, 0.6, 1.0, b * 0.18 * fade),
            );
            draw_rectangle(
                x.round(),
                y.round(),
                1.0,
                1.0,
                Color::new(b, b, b + 0.1, fade),
            );
        }
        // The ship in the middle, facing up, with exhaust puffs behind.
        let (cx, cy) = ((w / 2.0).round(), (h / 2.0).round());
        let ex = art.effect(Effect::Exhaust);
        let ei = Effect::ALL
            .iter()
            .position(|e| *e == Effect::Exhaust)
            .unwrap();
        for age in (0..38u32).step_by(4) {
            let a = age + self.tick % 4;
            let (sx, sy, sw, sh) = ex.frame_rect(a / 2);
            draw_texture_ex(
                &effect_tex[ei],
                (cx - sw as f32 / 2.0).round(),
                (cy + 14.0 + a as f32 * 1.5).round(),
                Color::new(1.0, 1.0, 1.0, fade),
                DrawTextureParams {
                    source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
                    ..Default::default()
                },
            );
        }
        let index = ShipKind::ALL
            .iter()
            .position(|k| *k == self.ship)
            .unwrap_or(0) as u32;
        let (tex, (sx, sy, sw, sh)) = if self.ship == ShipKind::Nightwasp {
            let f = (art.nightwasp.width / 10).max(1);
            (nightwasp_tex, (0, 0, f, f))
        } else {
            (ships_tex, art::ship_rect(art.ship_frame().max(1), index, 0))
        };
        draw_texture_ex(
            tex,
            cx - 18.0,
            cy - 18.0,
            Color::new(1.0, 1.0, 1.0, fade),
            DrawTextureParams {
                source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
                dest_size: Some(vec2(36.0, 36.0)),
                ..Default::default()
            },
        );
        if let Some(t) = self.text() {
            let x = (w / 2.0 - t.len() as f32 * BitmapFont::W / 2.0).round();
            font.draw_faded(&t, x, (h * 0.8).round(), TextColour::Blue, fade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_phases_in_order() {
        let mut j = Join::local(ShipKind::Warbird);
        let mut texts: Vec<String> = Vec::new();
        let mut last_percent = 0;
        let mut ticks = 0;
        loop {
            let t = j.text().unwrap();
            if let Some(p) = t
                .strip_prefix("Downloading level: ")
                .and_then(|r| r.trim_end_matches('%').parse::<u32>().ok())
            {
                assert!(p >= last_percent, "percent went down");
                last_percent = p;
            }
            if texts.last() != Some(&t) {
                texts.push(t);
            }
            ticks += 1;
            if j.update(1) {
                break;
            }
            assert!(ticks < 1000);
        }
        assert_eq!(ticks, 200);
        assert_eq!(texts.first().unwrap(), "Connecting to server");
        assert_eq!(texts[1], "Downloading level: 0%");
        assert!(texts.contains(&"Downloading level: 100%".to_owned()));
        assert_eq!(texts.last().unwrap(), "Entering arena");
        assert_eq!(j.ship(), ShipKind::Warbird);
    }

    #[test]
    fn fades_in() {
        let mut j = Join::local(ShipKind::Warbird);
        assert_eq!(j.fade(), 0.0);
        j.update(FADE_TICKS / 2);
        assert_eq!(j.fade(), 0.5);
        j.update(FADE_TICKS);
        assert_eq!(j.fade(), 1.0);
    }

    #[test]
    fn counts_time_not_frames() {
        let mut j = Join::local(ShipKind::Warbird);
        assert!(!j.update(0));
        assert!(!j.update(199));
        assert!(j.update(1));
    }
}
