//! The Workshop's Bot Editor (hangar > Workshop > Bot editor): the library
//! of bot sets. Sets aren't tied to any zone or arena; Zone Admin loads
//! them into an arena in game.
//!
//! Keys: Tab switches between the set list and the set's bots; Up/Down
//! choose; on a bot, Enter moves to the next column and Left/Right change
//! it (on the name, type to change it); Del removes a bot; Ctrl+S saves;
//! Esc goes back to the hangar.

use crate::ui::{self, BitmapFont, TextColour};
use bots::behaviours::Behaviour;
use bots::set::{BotSet, BotSpec, Freq, MAX_NAME, SHIPS};
use bots::skill::Skill;
use macroquad::prelude::*;

/// A key for the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Tab,
    Delete,
    Save,
    Back,
}

/// What the game must do after a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorResult {
    None,
    /// Save set number `n` to the `bots` folder (then call `saved`).
    Save(usize),
    /// Back to the hangar.
    Close,
}

/// A row of the right side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Name,
    Bot(usize),
    Buttons,
}

const BUTTONS: [&str; 3] = ["Add bot", "Copy", "Remove"];
/// Bot columns: Name, Ship, Freq, Skill, Behaviour.
const COLUMNS: usize = 5;
const MAX_SET_NAME: usize = 30;

/// The editor's state.
#[derive(Clone, Debug)]
pub struct BotEditor {
    pub sets: Vec<BotSet>,
    /// Chosen entry of the left list (`sets.len()` = "+ New set").
    pub set: usize,
    /// Working on the chosen set's bots (right side) rather than the list.
    pub in_bots: bool,
    pub row: usize,
    pub column: usize,
    pub dirty: bool,
    last_bot: Option<usize>,
    warned: bool,
    status: Option<String>,
}

fn cycle<T: Copy + PartialEq>(all: &[T], now: T, up: bool) -> T {
    let i = all.iter().position(|x| *x == now).unwrap_or(0);
    let n = all.len();
    all[if up { (i + 1) % n } else { (i + n - 1) % n }]
}

/// The first free "<Ship> n" name in a set.
fn ship_name(set: &BotSet, ship: sim::settings::ShipKind) -> String {
    (1..)
        .map(|k| format!("{} {k}", ship.section_name()))
        .find(|n| !set.bots.iter().any(|b| b.name.eq_ignore_ascii_case(n)))
        .expect("a free name")
}

impl BotEditor {
    pub fn new(library: Vec<BotSet>) -> Self {
        Self {
            sets: library,
            set: 0,
            in_bots: false,
            row: 0,
            column: 0,
            dirty: false,
            last_bot: None,
            warned: false,
            status: None,
        }
    }

    /// Rows of the chosen set's side.
    pub fn rows(&self) -> Vec<Row> {
        let n = self.sets.get(self.set).map_or(0, |s| s.bots.len());
        std::iter::once(Row::Name)
            .chain((0..n).map(Row::Bot))
            .chain([Row::Buttons])
            .collect()
    }

    fn current(&self) -> Row {
        let r = self.rows();
        r[self.row.min(r.len() - 1)]
    }

    fn changed(&mut self) {
        self.dirty = true;
        self.warned = false;
    }

    /// The set was saved.
    pub fn saved(&mut self) {
        self.dirty = false;
        self.warned = false;
        self.status = Some("Saved to the bots folder.".into());
    }

    /// Show a message on the help line (until the next key).
    pub fn set_status(&mut self, m: String) {
        self.status = Some(m);
    }

    pub fn handle(&mut self, key: EditorKey) -> EditorResult {
        self.status = None;
        match key {
            EditorKey::Back => {
                if self.dirty && !self.warned {
                    self.warned = true;
                    self.status = Some("Unsaved changes: Ctrl+S saves, Esc again leaves.".into());
                    return EditorResult::None;
                }
                return EditorResult::Close;
            }
            EditorKey::Save => {
                return if self.set < self.sets.len() {
                    EditorResult::Save(self.set)
                } else {
                    EditorResult::None
                };
            }
            EditorKey::Tab => {
                self.in_bots = !self.in_bots && self.set < self.sets.len();
                self.row = 0;
                self.column = 0;
                return EditorResult::None;
            }
            _ => {}
        }
        if !self.in_bots {
            match key {
                EditorKey::Up => self.set = self.set.saturating_sub(1),
                EditorKey::Down => self.set = (self.set + 1).min(self.sets.len()),
                EditorKey::Enter | EditorKey::Right => {
                    if self.set == self.sets.len() {
                        let name = (1..)
                            .map(|k| format!("New set {k}"))
                            .find(|n| !self.sets.iter().any(|s| s.name.eq_ignore_ascii_case(n)))
                            .expect("a free name");
                        let mut set = BotSet {
                            name,
                            bots: Vec::new(),
                        };
                        set.bots.push(BotSpec {
                            name: ship_name(&set, SHIPS[0]),
                            ship: SHIPS[0],
                            freq: Freq::Auto,
                            skill: Skill::Normal,
                            behaviour: Behaviour::PubFighter,
                        });
                        self.sets.push(set);
                        self.changed();
                    }
                    self.in_bots = true;
                    self.row = 0;
                    self.column = 0;
                }
                _ => {}
            }
            return EditorResult::None;
        }
        let count = self.rows().len();
        match key {
            EditorKey::Up | EditorKey::Down => {
                self.row = if key == EditorKey::Up {
                    self.row.saturating_sub(1)
                } else {
                    (self.row + 1).min(count - 1)
                };
                if let Row::Bot(i) = self.current() {
                    self.last_bot = Some(i);
                } else {
                    self.column = 0;
                }
                return EditorResult::None;
            }
            _ => {}
        }
        let up = key == EditorKey::Right;
        let side = matches!(key, EditorKey::Left | EditorKey::Right);
        let set = self.set;
        match (self.current(), key) {
            (Row::Bot(i), _) if side => {
                self.last_bot = Some(i);
                let b = &mut self.sets[set].bots[i];
                match self.column {
                    0 => return EditorResult::None,
                    1 => b.ship = cycle(&SHIPS, b.ship, up),
                    2 => {
                        let all: Vec<Freq> = std::iter::once(Freq::Auto)
                            .chain((0..10).map(Freq::Fixed))
                            .collect();
                        b.freq = cycle(&all, b.freq, up);
                    }
                    3 => b.skill = cycle(&Skill::ALL, b.skill, up),
                    _ => b.behaviour = cycle(&Behaviour::ALL, b.behaviour, up),
                }
                self.changed();
            }
            (Row::Bot(i), EditorKey::Enter) => {
                self.last_bot = Some(i);
                self.column = (self.column + 1) % COLUMNS;
            }
            (Row::Bot(i), EditorKey::Delete) => {
                self.remove(i);
            }
            (Row::Buttons, _) if side => {
                self.column = if up {
                    (self.column + 1).min(BUTTONS.len() - 1)
                } else {
                    self.column.saturating_sub(1)
                };
            }
            (Row::Buttons, EditorKey::Enter) => self.press(),
            _ => {}
        }
        EditorResult::None
    }

    fn remove(&mut self, i: usize) {
        let set = &mut self.sets[self.set];
        if i < set.bots.len() {
            let b = set.bots.remove(i);
            self.status = Some(format!("{} removed.", b.name));
            self.last_bot = None;
            self.row = self.row.min(self.rows().len() - 1);
            self.changed();
        }
    }

    fn press(&mut self) {
        let set = self.set;
        match self.column {
            0 => {
                let s = &mut self.sets[set];
                let spec = BotSpec {
                    name: ship_name(s, SHIPS[0]),
                    ship: SHIPS[0],
                    freq: Freq::Auto,
                    skill: Skill::Normal,
                    behaviour: Behaviour::PubFighter,
                };
                self.status = Some(format!("{} added.", spec.name));
                s.bots.push(spec);
                self.changed();
            }
            1 => match self.last_bot.filter(|&i| i < self.sets[set].bots.len()) {
                Some(i) => {
                    let s = &mut self.sets[set];
                    let mut copy = s.bots[i].clone();
                    copy.name = ship_name(s, copy.ship);
                    self.status = Some(format!("Copied as {}.", copy.name));
                    s.bots.push(copy);
                    self.changed();
                }
                None => self.status = Some("Choose a bot first (Up/Down), then Copy.".into()),
            },
            _ => match self.last_bot {
                Some(i) => self.remove(i),
                None => self.status = Some("Choose a bot first (Up/Down), then Remove.".into()),
            },
        }
    }

    /// A typed letter: changes the set's name or the chosen bot's name.
    pub fn type_char(&mut self, c: char) {
        if !self.in_bots || c.is_control() || c == ',' || c == '=' {
            return;
        }
        let set = self.set;
        match self.current() {
            Row::Name if self.sets[set].name.chars().count() < MAX_SET_NAME => {
                self.sets[set].name.push(c)
            }
            Row::Bot(i)
                if self.column == 0 && self.sets[set].bots[i].name.chars().count() < MAX_NAME =>
            {
                self.sets[set].bots[i].name.push(c)
            }
            _ => return,
        }
        self.changed();
    }

    pub fn backspace(&mut self) {
        if !self.in_bots {
            return;
        }
        let set = self.set;
        match self.current() {
            Row::Name => {
                self.sets[set].name.pop();
            }
            Row::Bot(i) if self.column == 0 => {
                self.sets[set].bots[i].name.pop();
            }
            _ => return,
        }
        self.changed();
    }

    /// The help line: a message, or what the chosen bot's behaviour does.
    pub fn help_line(&self) -> String {
        if let Some(s) = &self.status {
            return s.clone();
        }
        if !self.in_bots {
            return if self.set == self.sets.len() {
                "Enter makes a new set.".into()
            } else {
                "Enter (or Tab) opens the set. Sets go to any arena from Zone Admin in game.".into()
            };
        }
        match self.current() {
            Row::Bot(i) => self.sets[self.set].bots[i].behaviour.help().to_string(),
            Row::Name => "Type to rename the set.".into(),
            Row::Buttons => "Enter presses the button. Del on a bot removes it.".into(),
        }
    }

    /// Draw the editor in the middle of the screen (UI coordinates).
    pub fn draw(&self, font: &BitmapFont) {
        const W: f32 = 592.0;
        const H: f32 = 358.0;
        const DIVIDER: f32 = 165.0;
        const ROW_H: f32 = 14.0;
        const COLS: [f32; 5] = [172.0, 276.0, 364.0, 404.0, 460.0];
        let ox = ((crate::view::ui_w() - W) / 2.0).floor();
        let oy = ((crate::view::ui_h() - H) / 2.0).floor().max(0.0);
        let text = |s: &str, x: f32, y: f32, c: TextColour| font.draw(s, ox + x, oy + y, c);
        let fill =
            |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(ox + x, oy + y, w, h, c);
        let line_c = Color::from_rgba(132, 132, 132, 255);
        let hl = Color::from_rgba(24, 57, 16, 255);
        fill(3.0, 3.0, W, H, BLACK);
        ui::tube_frame(Rect::new(ox, oy, W, H), Color::from_rgba(10, 25, 10, 255));
        let title = "-= Workshop: Bot Editor =-";
        text(
            title,
            ((W - title.len() as f32 * 8.0) / 2.0).floor(),
            7.0,
            TextColour::Green,
        );
        fill(3.0, 21.0, W - 6.0, 1.0, line_c);
        fill(DIVIDER, 24.0, 1.0, 298.0 - 26.0, line_c);
        fill(3.0, 298.0, W - 6.0, 1.0, line_c);

        // Left: the library.
        text("Saved bot sets", 10.0, 28.0, TextColour::Crimson);
        for i in 0..=self.sets.len() {
            let y = 42.0 + i as f32 * ROW_H;
            if y > 284.0 {
                break;
            }
            let chosen = i == self.set;
            if chosen {
                fill(8.0, y - 1.0, DIVIDER - 11.0, ROW_H, hl);
            }
            let label = match self.sets.get(i) {
                Some(s) => fit(&s.name, 18),
                None => "+ New set".into(),
            };
            let c = match (chosen, self.in_bots, i == self.sets.len()) {
                (true, false, _) => TextColour::Yellow,
                (true, true, _) => TextColour::White,
                (_, _, true) => TextColour::Green,
                _ => TextColour::Green,
            };
            text(&label, 10.0, y, c);
        }

        // Right: the chosen set.
        if let Some(set) = self.sets.get(self.set) {
            let selected = self.in_bots.then(|| self.current());
            let mut y = 28.0;
            let row_bg = |r: Row, y: f32| {
                if selected == Some(r) {
                    fill(DIVIDER + 3.0, y - 1.0, W - DIVIDER - 9.0, ROW_H, hl);
                }
            };
            row_bg(Row::Name, y);
            text("Set", COLS[0], y, TextColour::Crimson);
            let cursor = if selected == Some(Row::Name) && (get_time() * 2.0) as i64 % 2 == 0 {
                "_"
            } else {
                ""
            };
            text(
                &format!("{}{cursor}", set.name),
                210.0,
                y,
                TextColour::Yellow,
            );
            y += ROW_H * 1.5;
            for (h, x) in ["Bot", "Ship", "Freq", "Skill", "Behaviour"]
                .iter()
                .zip(COLS)
            {
                text(h, x, y, TextColour::Crimson);
            }
            y += ROW_H;
            // Up to 14 bot lines; scroll to keep the chosen one in view.
            const LINES: usize = 14;
            let first = match selected {
                Some(Row::Bot(i)) if i >= LINES => i + 1 - LINES,
                _ => 0,
            };
            for (i, b) in set.bots.iter().enumerate().skip(first).take(LINES) {
                row_bg(Row::Bot(i), y);
                let is_sel = selected == Some(Row::Bot(i));
                let cursor = if is_sel && self.column == 0 && (get_time() * 2.0) as i64 % 2 == 0 {
                    "_"
                } else {
                    ""
                };
                let fields = [
                    format!("{}{cursor}", b.name),
                    b.ship.section_name().to_string(),
                    b.freq.text(),
                    b.skill.name().to_string(),
                    b.behaviour.name().to_string(),
                ];
                for (c, f) in fields.iter().enumerate() {
                    let colour = if is_sel && c == self.column {
                        TextColour::Yellow
                    } else {
                        TextColour::Green
                    };
                    text(f, COLS[c], y, colour);
                }
                y += ROW_H;
            }
            let by = 280.0;
            row_bg(Row::Buttons, by);
            let mut bx = COLS[0];
            for (c, label) in BUTTONS.iter().enumerate() {
                let on = selected == Some(Row::Buttons) && self.column == c;
                text(
                    &format!("[ {label} ]"),
                    bx,
                    by,
                    if on {
                        TextColour::Yellow
                    } else {
                        TextColour::Green
                    },
                );
                bx += (label.len() as f32 + 5.0) * 8.0;
            }
        }

        for (i, l) in wrap(&self.help_line(), 71).iter().take(2).enumerate() {
            text(l, 8.0, 305.0 + i as f32 * ROW_H, TextColour::Green);
        }
        let footer = "Tab = Sets/Bots   Enter = Next   Ctrl+S = Save   Esc = Back to hangar";
        text(
            footer,
            ((W - footer.len() as f32 * 8.0) / 2.0).floor(),
            336.0,
            TextColour::Yellow,
        );
    }
}

/// Split text into lines of at most `n` letters, at spaces.
fn wrap(s: &str, n: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split_whitespace() {
        let last = lines.last_mut().expect("one line");
        if !last.is_empty() && last.len() + 1 + word.len() > n {
            lines.push(word.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

fn fit(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n - 3).collect::<String>() + "..."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bots::set::builtin_sets;
    use sim::settings::ShipKind;

    fn editor() -> BotEditor {
        BotEditor::new(builtin_sets())
    }

    /// Choose list entry `i` and go to the set's bots.
    fn open_set(e: &mut BotEditor, i: usize) {
        e.set = i;
        e.handle(EditorKey::Enter);
        assert!(e.in_bots);
    }

    #[test]
    fn new_set_has_one_bot() {
        let mut e = editor();
        e.set = e.sets.len(); // "+ New set"
        e.handle(EditorKey::Enter);
        assert_eq!(e.sets.len(), 4);
        assert_eq!(e.sets[3].name, "New set 1");
        assert_eq!(e.sets[3].bots.len(), 1);
        let b = &e.sets[3].bots[0];
        assert_eq!(
            (b.ship, b.skill, b.behaviour),
            (ShipKind::Warbird, Skill::Normal, Behaviour::PubFighter)
        );
        assert!(e.dirty && e.in_bots);
    }

    #[test]
    fn add_copy_remove() {
        let mut e = editor();
        open_set(&mut e, 1); // 1v1 duelist
        e.row = e.rows().len() - 1; // buttons
        e.column = 0;
        e.handle(EditorKey::Enter); // Add bot
        assert_eq!(e.sets[1].bots.len(), 2);
        assert_eq!(e.sets[1].bots[1].name, "Warbird 1");
        e.row = 1; // first bot
        e.handle(EditorKey::Down); // second bot: last chosen
        e.row = e.rows().len() - 1;
        e.column = 1;
        e.handle(EditorKey::Enter); // Copy
        assert_eq!(e.sets[1].bots.len(), 3);
        assert_eq!(e.sets[1].bots[2].name, "Warbird 2");
        e.row = 1;
        e.handle(EditorKey::Delete);
        assert_eq!(e.sets[1].bots.len(), 2);
        assert_eq!(e.sets[1].bots[0].name, "Warbird 1");
    }

    #[test]
    fn editing_cycles_values() {
        let mut e = editor();
        open_set(&mut e, 0);
        e.row = 1; // Raptor
        e.column = 1; // Ship
        e.handle(EditorKey::Right);
        assert_eq!(e.sets[0].bots[0].ship, ShipKind::Javelin);
        e.handle(EditorKey::Enter); // to Freq
        e.handle(EditorKey::Left);
        e.handle(EditorKey::Left);
        assert_eq!(e.sets[0].bots[0].freq, Freq::Auto);
        e.handle(EditorKey::Enter); // Skill
        e.handle(EditorKey::Left);
        assert_eq!(e.sets[0].bots[0].skill, Skill::Normal);
        e.handle(EditorKey::Enter); // Behaviour
        e.handle(EditorKey::Left);
        assert_eq!(e.sets[0].bots[0].behaviour, Behaviour::Turret);
        e.handle(EditorKey::Enter);
        assert_eq!(e.column, 0, "back to the name");
    }

    #[test]
    fn typing_a_name_max_12() {
        let mut e = editor();
        open_set(&mut e, 0);
        e.row = 1;
        e.column = 0;
        for _ in 0..6 {
            e.backspace();
        }
        assert_eq!(e.sets[0].bots[0].name, "");
        for c in "Supercalifragilistic".chars() {
            e.type_char(c);
        }
        assert_eq!(e.sets[0].bots[0].name, "Supercalifra");
        // Typing on another column does nothing.
        e.column = 1;
        e.type_char('x');
        assert_eq!(e.sets[0].bots[0].name, "Supercalifra");
        // The set's name row takes typing too.
        e.row = 0;
        e.backspace();
        assert_eq!(e.sets[0].name, "SVS pub (8");
    }

    #[test]
    fn save_returns_index_and_clears_dirty() {
        let mut e = editor();
        open_set(&mut e, 2);
        e.row = 1;
        e.column = 3;
        e.handle(EditorKey::Right);
        assert!(e.dirty);
        assert_eq!(e.handle(EditorKey::Save), EditorResult::Save(2));
        e.saved();
        assert!(!e.dirty);
    }

    #[test]
    fn esc_with_unsaved_warns_once() {
        let mut e = editor();
        assert_eq!(e.handle(EditorKey::Back), EditorResult::Close);
        let mut e = editor();
        open_set(&mut e, 0);
        e.row = 1;
        e.column = 2;
        e.handle(EditorKey::Right);
        assert_eq!(e.handle(EditorKey::Back), EditorResult::None);
        assert_eq!(
            e.help_line(),
            "Unsaved changes: Ctrl+S saves, Esc again leaves."
        );
        assert_eq!(e.handle(EditorKey::Back), EditorResult::Close);
    }

    #[test]
    fn tab_switches_list_and_bots() {
        let mut e = editor();
        e.handle(EditorKey::Down);
        assert_eq!(e.set, 1);
        e.handle(EditorKey::Tab);
        assert!(e.in_bots);
        e.handle(EditorKey::Tab);
        assert!(!e.in_bots);
    }

    #[test]
    fn help_shows_behaviour() {
        let mut e = editor();
        open_set(&mut e, 2);
        e.row = 1;
        assert_eq!(e.help_line(), Behaviour::Turret.help());
    }
}
