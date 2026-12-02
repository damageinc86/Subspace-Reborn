//! The Zone Admin section of the Settings window: the arena's bots, the
//! bot set to load, how bots are dispersed, and buttons to deploy, recall,
//! add, remove and save. Only zone admins see it.
//!
//! Keys: Up/Down choose a row; Left/Right change a value or choose a
//! button; on a bot row Enter moves to the next column (Ship, Freq, Skill,
//! Behaviour) and Del recalls (or brings back) the bot; Enter presses a
//! button; Ctrl+S saves the lineup with the zone.

use crate::ui::{BitmapFont, TextColour};
use bots::behaviours::Behaviour;
use bots::command::{apply, BotCommand};
use bots::lineup::{BringIn, Lineup, State, Teams};
use bots::set::{BotSet, Freq, SHIPS};
use bots::skill::Skill;
use macroquad::prelude::*;

/// A row of the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Arena,
    Set,
    SetButtons,
    Bot(usize),
    Teams,
    Keep,
    BringIn,
    EnterAt,
    Buttons,
}

/// A key for the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Delete,
    Save,
}

/// What the game must do after a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdminResult {
    None,
    Changed,
    SaveZone,
    SaveSet(String),
}

const SET_BUTTONS: [&str; 3] = ["Load", "Add to current", "Save as set"];
const BUTTONS: [&str; 4] = ["Deploy all", "Recall all", "Add bot", "Remove"];
/// Bot columns: Ship, Freq, Skill, Behaviour.
const BOT_COLUMNS: usize = 4;

/// The section's state.
#[derive(Clone, Debug, Default)]
pub struct ZoneAdmin {
    pub row: usize,
    pub column: usize,
    pub set_index: usize,
    /// The bot row last chosen (for the Remove button).
    last_bot: Option<usize>,
    /// First bot shown when there are more than fit.
    bot_scroll: usize,
    status: Option<String>,
    /// The zone shown at the top (the current zone's name).
    pub zone_name: String,
}

/// The section's rows for this lineup.
pub fn rows(lineup: &Lineup) -> Vec<Row> {
    let mut r = vec![Row::Arena, Row::Set, Row::SetButtons];
    r.extend((0..lineup.bots.len()).map(Row::Bot));
    r.extend([
        Row::Teams,
        Row::Keep,
        Row::BringIn,
        Row::EnterAt,
        Row::Buttons,
    ]);
    r
}

/// "You + 6 bots in play, 2 waiting".
pub fn players_line(lineup: &Lineup) -> String {
    format!(
        "You + {} bots in play, {} waiting",
        lineup.in_play(),
        lineup.waiting()
    )
}

fn cycle<T: Copy + PartialEq>(all: &[T], now: T, up: bool) -> T {
    let i = all.iter().position(|x| *x == now).unwrap_or(0);
    let n = all.len();
    all[if up { (i + 1) % n } else { (i + n - 1) % n }]
}

/// Frequencies offered: auto, then 0-9.
fn freq_choices() -> Vec<Freq> {
    std::iter::once(Freq::Auto)
        .chain((0..10).map(Freq::Fixed))
        .collect()
}

impl ZoneAdmin {
    fn current(&self, lineup: &Lineup) -> Row {
        let r = rows(lineup);
        r[self.row.min(r.len() - 1)]
    }

    /// Handle one key. `library` is the Workshop's sets.
    pub fn handle(
        &mut self,
        key: AdminKey,
        lineup: &mut Lineup,
        library: &[BotSet],
    ) -> AdminResult {
        let count = rows(lineup).len();
        self.row = self.row.min(count - 1);
        self.status = None;
        if !library.is_empty() {
            self.set_index %= library.len();
        }
        match key {
            AdminKey::Save => return AdminResult::SaveZone,
            AdminKey::Up | AdminKey::Down => {
                self.row = if key == AdminKey::Up {
                    self.row.saturating_sub(1)
                } else {
                    (self.row + 1).min(count - 1)
                };
                self.column = 0;
                return AdminResult::None;
            }
            _ => {}
        }
        let row = self.current(lineup);
        if let Row::Bot(i) = row {
            self.last_bot = Some(i);
        }
        let up = key == AdminKey::Right;
        let side = matches!(key, AdminKey::Left | AdminKey::Right);
        match (row, key) {
            (Row::Arena, _) | (Row::EnterAt, _) => AdminResult::None,
            (Row::Set, _) if side && !library.is_empty() => {
                let n = library.len();
                self.set_index = if up {
                    (self.set_index + 1) % n
                } else {
                    (self.set_index + n - 1) % n
                };
                AdminResult::None
            }
            (Row::SetButtons, _) if side => {
                self.column = if up {
                    (self.column + 1).min(SET_BUTTONS.len() - 1)
                } else {
                    self.column.saturating_sub(1)
                };
                AdminResult::None
            }
            (Row::SetButtons, AdminKey::Enter) if self.column == 2 => self.save_as_set(library),
            (Row::SetButtons, AdminKey::Enter) => {
                let Some(set) = library.get(self.set_index) else {
                    return AdminResult::None;
                };
                let cmd = if self.column == 0 {
                    BotCommand::Load(set.name.clone())
                } else {
                    BotCommand::AddSet(set.name.clone())
                };
                self.status = apply(&cmd, lineup, library).0.into_iter().next();
                AdminResult::Changed
            }
            (Row::Bot(i), _) if side => {
                let spec = &mut lineup.bots[i].spec;
                match self.column {
                    0 => spec.ship = cycle(&SHIPS, spec.ship, up),
                    1 => spec.freq = cycle(&freq_choices(), spec.freq, up),
                    2 => spec.skill = cycle(&Skill::ALL, spec.skill, up),
                    _ => spec.behaviour = cycle(&Behaviour::ALL, spec.behaviour, up),
                }
                AdminResult::Changed
            }
            (Row::Bot(_), AdminKey::Enter) => {
                self.column = (self.column + 1) % BOT_COLUMNS;
                AdminResult::None
            }
            (Row::Bot(i), AdminKey::Delete) => {
                let b = &mut lineup.bots[i];
                b.held = !b.held;
                self.status = Some(if b.held {
                    format!("{} recalled. Del again brings it back.", b.spec.name)
                } else {
                    format!("{} can come back in.", b.spec.name)
                });
                AdminResult::Changed
            }
            (Row::Teams, _) if side => {
                lineup.dispersal.teams = cycle(&Teams::ALL, lineup.dispersal.teams, up);
                AdminResult::Changed
            }
            (Row::Keep, _) if side => {
                let all: Vec<Option<u8>> =
                    std::iter::once(None).chain((1..=32).map(Some)).collect();
                lineup.dispersal.keep = cycle(&all, lineup.dispersal.keep, up);
                AdminResult::Changed
            }
            (Row::BringIn, _) if side => {
                let all: Vec<BringIn> = std::iter::once(BringIn::AllAtOnce)
                    .chain((1..=10).map(BringIn::Every))
                    .collect();
                lineup.dispersal.bring_in = cycle(&all, lineup.dispersal.bring_in, up);
                AdminResult::Changed
            }
            (Row::Buttons, _) if side => {
                self.column = if up {
                    (self.column + 1).min(BUTTONS.len() - 1)
                } else {
                    self.column.saturating_sub(1)
                };
                AdminResult::None
            }
            (Row::Buttons, AdminKey::Enter) => self.press(lineup, library),
            _ => AdminResult::None,
        }
    }

    /// "Save as set": a free name "My set N" (renamed in the Workshop).
    fn save_as_set(&mut self, library: &[BotSet]) -> AdminResult {
        let name = (1..)
            .map(|k| format!("My set {k}"))
            .find(|n| !library.iter().any(|s| s.name.eq_ignore_ascii_case(n)))
            .expect("a free name");
        self.status = Some(format!(
            "Saved as set \"{name}\" (rename it in the Workshop)."
        ));
        AdminResult::SaveSet(name)
    }

    /// Problems found in the bot files, shown on the help line.
    pub fn show_problems(&mut self, problems: &[String]) {
        if let Some(first) = problems.first() {
            let n = problems.len();
            let s = if n == 1 { "" } else { "s" };
            self.status = Some(format!("{n} problem{s} in bot files: {first}"));
        }
    }

    /// Show a message on the help line (until the next key).
    pub fn set_status(&mut self, message: String) {
        self.status = Some(message);
    }

    fn press(&mut self, lineup: &mut Lineup, library: &[BotSet]) -> AdminResult {
        let run = |cmd: BotCommand, lineup: &mut Lineup| {
            apply(&cmd, lineup, library).0.into_iter().next()
        };
        match self.column {
            0 => self.status = run(BotCommand::DeployAll, lineup),
            1 => self.status = run(BotCommand::RecallAll, lineup),
            2 => {
                let cmd = BotCommand::Add {
                    count: 1,
                    ship: SHIPS[0],
                    freq: Freq::Auto,
                    skill: Skill::Normal,
                    behaviour: Behaviour::PubFighter,
                };
                self.status = run(cmd, lineup);
            }
            3 => match self.last_bot.filter(|&i| i < lineup.bots.len()) {
                Some(i) => {
                    let b = lineup.bots.remove(i);
                    self.status = Some(format!("{} removed from the lineup.", b.spec.name));
                    self.last_bot = None;
                }
                None => self.status = Some("First press Enter on a bot's row, then Remove.".into()),
            },
            _ => {}
        }
        AdminResult::Changed
    }

    /// The help line: the selected bot's summary, a hint, or the last
    /// action's message.
    pub fn help_line(&self, lineup: &Lineup, library: &[BotSet]) -> String {
        const TAIL: &str = " Only zone admins see this section.";
        if let Some(s) = &self.status {
            return s.clone();
        }
        let text = match self.current(lineup) {
            Row::Bot(i) => {
                let b = &lineup.bots[i];
                let (freq, state) = match b.state {
                    State::InPlay { freq, .. } => (freq.to_string(), "in play"),
                    State::Waiting if b.held => (b.spec.freq.text(), "recalled"),
                    State::Waiting => (b.spec.freq.text(), "waiting"),
                };
                format!(
                    "{}: {}, freq {freq}, {} {}, {state}.",
                    b.spec.name,
                    b.spec.ship.section_name(),
                    b.spec.skill.name().to_lowercase(),
                    b.spec.behaviour.name().to_lowercase()
                )
            }
            Row::Set => library
                .get(self.set_index)
                .map_or("No bot sets.".into(), |s| {
                    format!(
                        "{}: {} bots. Left/Right choose a set.",
                        s.name,
                        s.bots.len()
                    )
                }),
            Row::SetButtons => "Load replaces the arena's bots; Add to current adds them.".into(),
            Row::Teams => "How bots with an auto freq pick a team.".into(),
            Row::Keep => "Keep this many pilots (you + bots) in the arena.".into(),
            Row::BringIn => "How fast bots come in.".into(),
            Row::EnterAt => "Where bots appear (more places come with map sectors).".into(),
            Row::Buttons if self.column == 3 => {
                match self.last_bot.and_then(|i| lineup.bots.get(i)) {
                    Some(b) => format!(
                        "Remove takes {} (the bot you last worked on) out of the lineup.",
                        b.spec.name
                    ),
                    None => "Remove: first press Enter on a bot's row, then come back here.".into(),
                }
            }
            Row::Buttons => {
                "Enter presses the button. Ctrl+S saves the lineup with the zone.".into()
            }
            Row::Arena => "This zone has one arena.".into(),
        };
        text + TAIL
    }

    /// Draw the section in the Settings window's right pane. `origin` is
    /// the window's top-left; `note` is the runner's message, if any.
    pub fn draw(
        &mut self,
        origin: (f32, f32),
        font: &BitmapFont,
        lineup: &Lineup,
        library: &[BotSet],
        note: Option<&str>,
    ) {
        const X: f32 = 138.0;
        const TOP: f32 = 28.0;
        const ROW_H: f32 = 14.0;
        const PANE_W: f32 = 592.0 - 133.0 - 9.0;
        const COLS: [f32; 6] = [138.0, 238.0, 326.0, 366.0, 422.0, 526.0];
        let (ox, oy) = origin;
        let text = |s: &str, x: f32, y: f32, c: TextColour| font.draw(s, ox + x, oy + y, c);
        let rows = rows(lineup);
        self.row = self.row.min(rows.len() - 1);
        let selected = rows[self.row];
        // Keep the chosen bot in view (8 bot lines fit).
        const BOT_LINES: usize = 8;
        if let Row::Bot(i) = selected {
            if i < self.bot_scroll {
                self.bot_scroll = i;
            } else if i >= self.bot_scroll + BOT_LINES {
                self.bot_scroll = i + 1 - BOT_LINES;
            }
        }
        self.bot_scroll = self
            .bot_scroll
            .min(lineup.bots.len().saturating_sub(BOT_LINES));
        let mut y = TOP;
        let line = |row: Option<Row>, y: &mut f32| {
            let here = *y;
            if row.is_some() && row == Some(selected) {
                draw_rectangle(
                    ox + 136.0,
                    oy + here - 1.0,
                    PANE_W,
                    ROW_H,
                    Color::from_rgba(24, 57, 16, 255),
                );
            }
            *y += ROW_H;
            here
        };
        let hl = |r: Row| {
            if r == selected {
                TextColour::Yellow
            } else {
                TextColour::Green
            }
        };
        let arrows = |v: &str, x: f32, y: f32| {
            text("<", x, y, TextColour::Yellow);
            text(v, x + 16.0, y, TextColour::White);
            text(
                ">",
                x + 16.0 + v.len() as f32 * 8.0 + 8.0,
                y,
                TextColour::Yellow,
            );
        };
        let button = |label: &str, x: f32, y: f32, on: bool| {
            let c = if on {
                TextColour::Yellow
            } else {
                TextColour::Green
            };
            text(&format!("[ {label} ]"), x, y, c);
        };

        let ly = line(Some(Row::Arena), &mut y);
        text("Arena", X, ly, TextColour::Crimson);
        let zone = if self.zone_name.is_empty() {
            "Local test zone (SVS)"
        } else {
            self.zone_name.as_str()
        };
        arrows(zone, 218.0, ly);
        text("1 of 1", 530.0, ly, TextColour::Green);

        let ly = line(Some(Row::Set), &mut y);
        text("Bot set", X, ly, hl(Row::Set));
        let set_name = library
            .get(self.set_index)
            .map_or("(none)", |s| s.name.as_str());
        arrows(set_name, 218.0, ly);

        let ly = line(Some(Row::SetButtons), &mut y);
        let on = selected == Row::SetButtons;
        let mut bx = 218.0;
        for (c, label) in SET_BUTTONS.iter().enumerate() {
            button(label, bx, ly, on && self.column == c);
            bx += (label.len() as f32 + 5.0) * 8.0;
        }

        let ly = line(None, &mut y);
        text("Players", X, ly, TextColour::Crimson);
        text(&players_line(lineup), 218.0, ly, TextColour::White);

        let ly = line(None, &mut y);
        for (h, x) in ["Bot", "Ship", "Freq", "Skill", "Behaviour", "State"]
            .iter()
            .zip(COLS)
        {
            text(h, x, ly, TextColour::Crimson);
        }
        for (i, b) in lineup
            .bots
            .iter()
            .enumerate()
            .skip(self.bot_scroll)
            .take(BOT_LINES)
        {
            let ly = line(Some(Row::Bot(i)), &mut y);
            let is_sel = selected == Row::Bot(i);
            let (freq, state) = match b.state {
                State::InPlay { freq, .. } => (freq.to_string(), "In play"),
                State::Waiting if b.held => (b.spec.freq.text(), "Out"),
                State::Waiting => (b.spec.freq.text(), "Waiting"),
            };
            let fields = [
                b.spec.ship.section_name().to_string(),
                freq,
                b.spec.skill.name().to_string(),
                b.spec.behaviour.name().to_string(),
            ];
            let base = if matches!(b.state, State::InPlay { .. }) {
                TextColour::Green
            } else {
                TextColour::White
            };
            text(
                &b.spec.name,
                COLS[0],
                ly,
                if is_sel { TextColour::Yellow } else { base },
            );
            for (c, f) in fields.iter().enumerate() {
                let colour = if is_sel && c == self.column {
                    TextColour::Yellow
                } else {
                    base
                };
                text(f, COLS[c + 1], ly, colour);
            }
            text(state, COLS[5], ly, base);
        }
        // Fill the gap below a short bot list.
        for _ in lineup.bots.len().min(BOT_LINES)..BOT_LINES {
            line(None, &mut y);
        }

        let ly = line(Some(Row::Teams), &mut y);
        text("Teams", X, ly, hl(Row::Teams));
        arrows(lineup.dispersal.teams.name(), 258.0, ly);
        let ly = line(Some(Row::Keep), &mut y);
        text("Keep arena at", X, ly, hl(Row::Keep));
        let keep = lineup
            .dispersal
            .keep
            .map_or("Off".to_string(), |k| format!("{k} pilots"));
        arrows(&keep, 258.0, ly);
        let ly = line(Some(Row::BringIn), &mut y);
        text("Bring in", X, ly, hl(Row::BringIn));
        arrows(&lineup.dispersal.bring_in.name(), 258.0, ly);
        let ly = line(Some(Row::EnterAt), &mut y);
        text("Enter at", X, ly, hl(Row::EnterAt));
        arrows("Normal spawn", 258.0, ly);
        let ly = line(Some(Row::Buttons), &mut y);
        let on = selected == Row::Buttons;
        let mut bx = X;
        for (c, label) in BUTTONS.iter().enumerate() {
            button(label, bx, ly, on && self.column == c);
            bx += (label.len() as f32 + 5.0) * 8.0;
        }

        // Help line (the runner's note wins: it explains a problem).
        let help = note.map_or_else(|| self.help_line(lineup, library), str::to_owned);
        text(&fit(&help, 72), 8.0, 305.0, TextColour::Green);
    }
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
    use bots::lineup::{BringIn, State};
    use bots::set::builtin_sets;
    use sim::settings::ShipKind;

    fn admin_on(row: Row, z: &mut ZoneAdmin, l: &Lineup) {
        z.row = rows(l).iter().position(|r| *r == row).expect("row exists");
        z.column = 0;
    }

    fn loaded() -> (ZoneAdmin, Lineup, Vec<BotSet>) {
        let lib = builtin_sets();
        let mut l = Lineup::default();
        l.load(&lib[0]);
        (ZoneAdmin::default(), l, lib)
    }

    #[test]
    fn rows_follow_lineup() {
        let (_, l, _) = loaded();
        let r = rows(&l);
        assert_eq!(r[..3], [Row::Arena, Row::Set, Row::SetButtons]);
        assert_eq!(r[3], Row::Bot(0));
        assert_eq!(r[10], Row::Bot(7));
        assert_eq!(
            r[11..],
            [
                Row::Teams,
                Row::Keep,
                Row::BringIn,
                Row::EnterAt,
                Row::Buttons
            ]
        );
        assert_eq!(rows(&Lineup::default()).len(), 8);
    }

    #[test]
    fn enter_on_load_replaces_lineup() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Set, &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib); // 1v1 duelist
        admin_on(Row::SetButtons, &mut z, &l);
        assert_eq!(
            z.handle(AdminKey::Enter, &mut l, &lib),
            AdminResult::Changed
        );
        assert_eq!(l.bots.len(), 1);
        assert_eq!(l.bots[0].spec.name, "Duelist");
        // "Add to current" adds instead.
        admin_on(Row::SetButtons, &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib);
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(l.bots.len(), 2);
    }

    #[test]
    fn left_right_cycles_ship_skill_behaviour_freq() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Bot(0), &mut z, &l); // Raptor: Warbird, 1, Hard, Pub fighter
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.bots[0].spec.ship, ShipKind::Javelin);
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.bots[0].spec.ship, ShipKind::Shark, "wraps");
        z.handle(AdminKey::Enter, &mut l, &lib); // to Freq
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.bots[0].spec.freq, Freq::Fixed(2));
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.bots[0].spec.freq, Freq::Auto, "auto comes before 0");
        z.handle(AdminKey::Enter, &mut l, &lib); // to Skill
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.bots[0].spec.skill, Skill::Easy, "Hard wraps to Easy");
        z.handle(AdminKey::Enter, &mut l, &lib); // to Behaviour
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.bots[0].spec.behaviour, Behaviour::Duelist);
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(z.column, 0, "Enter wraps back to Ship");
    }

    #[test]
    fn delete_recalls_bot() {
        let (mut z, mut l, lib) = loaded();
        l.entered(0, 3, 1, 10);
        admin_on(Row::Bot(0), &mut z, &l);
        z.handle(AdminKey::Delete, &mut l, &lib);
        assert!(l.bots[0].held);
        z.handle(AdminKey::Delete, &mut l, &lib);
        assert!(!l.bots[0].held, "Del again brings it back");
    }

    #[test]
    fn keep_cycles_off_1_to_32() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Keep, &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.dispersal.keep, Some(1));
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.dispersal.keep, Some(32));
    }

    #[test]
    fn bring_in_cycles_all_then_1_to_10() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::BringIn, &mut z, &l); // default: every 3 s
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.dispersal.bring_in, BringIn::AllAtOnce);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.dispersal.bring_in, BringIn::Every(10));
    }

    #[test]
    fn teams_cycle() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Teams, &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.dispersal.teams, bots::lineup::Teams::One);
    }

    #[test]
    fn buttons_deploy_recall_add_remove() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Buttons, &mut z, &l);
        z.handle(AdminKey::Enter, &mut l, &lib); // Deploy all
        assert!(l.deploy_all);
        z.column = 1;
        z.handle(AdminKey::Enter, &mut l, &lib); // Recall all
        assert!(!l.deploy_all && l.bots.iter().all(|b| b.held));
        z.column = 2;
        z.handle(AdminKey::Enter, &mut l, &lib); // Add bot
        assert_eq!(l.bots.len(), 9);
        assert_eq!(l.bots[8].spec.name, "Warbird 1");
        // Remove takes the bot last worked on.
        admin_on(Row::Bot(1), &mut z, &l);
        z.handle(AdminKey::Enter, &mut l, &lib); // working on Viper
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 3;
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(l.bots.len(), 8);
        assert!(l.bots.iter().all(|b| b.spec.name != "Viper"));
    }

    #[test]
    fn remove_takes_the_bot_worked_on_not_the_last_passed() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Bot(0), &mut z, &l);
        z.handle(AdminKey::Enter, &mut l, &lib); // working on Raptor
                                                 // Walk down past every other bot to the buttons, as a player would.
        while rows(&l)[z.row] != Row::Buttons {
            z.handle(AdminKey::Down, &mut l, &lib);
        }
        for _ in 0..3 {
            z.handle(AdminKey::Right, &mut l, &lib);
        }
        assert!(
            z.help_line(&l, &lib).contains("Raptor"),
            "{}",
            z.help_line(&l, &lib)
        );
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert!(l.bots.iter().all(|b| b.spec.name != "Raptor"));
        assert_eq!(l.bots.len(), 7);
    }

    #[test]
    fn save_key_returns_save_zone() {
        let (mut z, mut l, lib) = loaded();
        assert_eq!(
            z.handle(AdminKey::Save, &mut l, &lib),
            AdminResult::SaveZone
        );
    }

    #[test]
    fn save_as_set_uses_name() {
        let (mut z, mut l, mut lib) = loaded();
        admin_on(Row::SetButtons, &mut z, &l);
        z.column = 2;
        assert_eq!(
            z.handle(AdminKey::Enter, &mut l, &lib),
            AdminResult::SaveSet("My set 1".into())
        );
        lib.push(BotSet {
            name: "My set 1".into(),
            bots: vec![],
        });
        assert_eq!(
            z.handle(AdminKey::Enter, &mut l, &lib),
            AdminResult::SaveSet("My set 2".into())
        );
    }

    #[test]
    fn library_problems_show_until_a_key() {
        let (mut z, l, lib) = loaded();
        z.show_problems(&["foo.txt: Line 2: unknown ship \"Warbrd\"".to_string()]);
        assert_eq!(
            z.help_line(&l, &lib),
            "1 problem in bot files: foo.txt: Line 2: unknown ship \"Warbrd\""
        );
    }

    #[test]
    fn players_and_help_lines() {
        let (mut z, mut l, lib) = loaded();
        l.entered(0, 3, 1, 10);
        assert_eq!(players_line(&l), "You + 1 bots in play, 7 waiting");
        admin_on(Row::Bot(0), &mut z, &l);
        assert_eq!(
            z.help_line(&l, &lib),
            "Raptor: Warbird, freq 1, hard pub fighter, in play. Only zone admins see this section."
        );
        assert!(matches!(l.bots[0].state, State::InPlay { .. }));
    }
}
