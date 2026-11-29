//! F1 help (Continuum's tradition: F1 cycles through help pages in the box
//! at the top left, summing up the controls and chat commands, then hides
//! them again). Our own wording; the keys shown are the player's own
//! bindings. Only while in a zone (owner, 2026-11-29).

use crate::options::{display_binds, Action, Options};
use crate::ui::{tube_frame, BitmapFont, TextColour};
use macroquad::prelude::*;

/// One help page: a title and (what, keys) lines.
pub struct Page {
    pub title: String,
    pub lines: Vec<(String, String)>,
}

/// Which page shows (None: hidden).
#[derive(Default)]
pub struct Help {
    pub page: Option<usize>,
}

impl Help {
    /// F1: the next page, and after the last one, hidden again.
    pub fn next(&mut self, pages: usize) {
        self.page = match self.page {
            None if pages > 0 => Some(0),
            Some(i) if i + 1 < pages => Some(i + 1),
            _ => None,
        };
    }

    /// Draw the page in the top-left box (HUD pixels).
    pub fn draw(&self, o: &Options, font: &BitmapFont) {
        let Some(i) = self.page else { return };
        let all = pages(o);
        let Some(p) = all.get(i) else { return };
        let left = p.lines.iter().map(|l| l.0.len()).max().unwrap_or(0).max(10);
        let right = p.lines.iter().map(|l| l.1.len()).max().unwrap_or(0);
        let w = ((left + 2 + right).max(p.title.len()) as f32 + 2.0) * BitmapFont::W + 8.0;
        let h = (p.lines.len() as f32 + 3.0) * BitmapFont::H + 10.0;
        let (x, y) = (4.0, 4.0);
        tube_frame(Rect::new(x, y, w, h), Color::new(0.02, 0.06, 0.03, 0.95));
        font.draw(&p.title, x + 8.0, y + 6.0, TextColour::Yellow);
        for (n, (what, keys)) in p.lines.iter().enumerate() {
            let ly = y + 6.0 + (n as f32 + 1.5) * BitmapFont::H;
            font.draw(what, x + 8.0, ly, TextColour::Green);
            font.draw(
                keys,
                x + 8.0 + (left + 2) as f32 * BitmapFont::W,
                ly,
                TextColour::White,
            );
        }
        font.draw_faded(
            "F1: next page",
            x + 8.0,
            y + h - BitmapFont::H - 4.0,
            TextColour::Green,
            0.6,
        );
    }
}

/// The help pages, with the player's own keys.
pub fn pages(o: &Options) -> Vec<Page> {
    // Keys as the Settings window shows them, without its "(no Shift)"
    // detail.
    let key = |a: Action| display_binds(o.binds(a)).replace("(no Shift) ", "");
    let keys = |list: &[(&str, Action)]| {
        list.iter()
            .map(|(what, a)| ((*what).to_owned(), key(*a)))
            .collect::<Vec<_>>()
    };
    let text = |list: &[(&str, &str)]| {
        list.iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect::<Vec<_>>()
    };
    let mut all = vec![
        (
            "Flying",
            keys(&[
                ("Thrust", Action::Forward),
                ("Reverse", Action::Backward),
                ("Turn left", Action::Left),
                ("Turn right", Action::Right),
                ("Afterburner", Action::Afterburner),
                ("Gun", Action::Gun),
                ("Bomb", Action::Bomb),
                ("Mine", Action::Mine),
                ("Multifire", Action::Multifire),
            ]),
        ),
        (
            "Items",
            keys(&[
                ("Repel", Action::Repel),
                ("Burst", Action::Burst),
                ("Thor", Action::Thor),
                ("Decoy", Action::Decoy),
                ("Rocket", Action::Rocket),
                ("Brick", Action::Brick),
                ("Portal", Action::Portal),
                ("Warp", Action::Warp),
            ]),
        ),
        (
            "Toggles and screens",
            keys(&[
                ("Stealth", Action::Stealth),
                ("Cloak", Action::Cloak),
                ("X-radar", Action::Xradar),
                ("Antiwarp", Action::Antiwarp),
                ("Menus", Action::Menu),
                ("Big radar", Action::BigRadar),
                ("Zoom in", Action::ZoomIn),
                ("Zoom out", Action::ZoomOut),
                ("Screenshot", Action::Screenshot),
                ("Show fps", Action::ShowFps),
            ]),
        ),
        (
            "Chat",
            text(&[
                ("text", "everyone in the arena"),
                ("//text or 'text", "your team"),
                (":name:text", "one player"),
                ("\"text", "another team"),
                (";text", "your chat channel"),
                ("?flags", "flag game state (test)"),
                ("?prize all", "every prize (test)"),
            ]),
        ),
    ];
    let n = all.len();
    all.drain(..)
        .enumerate()
        .map(|(i, (title, lines))| Page {
            title: format!("Help {} of {n}: {title}", i + 1),
            lines,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f1_cycles_the_pages_then_hides() {
        let n = pages(&Options::default()).len();
        assert!(n >= 4);
        let mut h = Help::default();
        assert_eq!(h.page, None);
        for i in 0..n {
            h.next(n);
            assert_eq!(h.page, Some(i));
        }
        h.next(n);
        assert_eq!(h.page, None);
    }

    #[test]
    fn pages_show_the_players_own_keys() {
        let mut o = Options::default();
        let p = pages(&o);
        assert_eq!(p[0].title, "Help 1 of 4: Flying");
        assert!(p[0].lines.contains(&("Gun".to_owned(), "Ctrl".to_owned())));
        // Rebinding shows up.
        o.keys[Action::Gun.index()] = vec![crate::options::KeyBind::plain(
            crate::options::Key::Code(macroquad::prelude::KeyCode::Space),
        )];
        assert!(pages(&o)[0]
            .lines
            .contains(&("Gun".to_owned(), "Space".to_owned())));
        // The chat page explains the prefixes the chat line knows.
        let chat = p.iter().find(|p| p.title.contains("Chat")).unwrap();
        assert!(chat.lines.iter().any(|(k, _)| k.starts_with("//")));
    }

    #[test]
    fn f1_is_the_help_key() {
        assert_eq!(Options::default().binds(Action::Help)[0].display(), "F1");
    }
}
