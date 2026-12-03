//! The Zone Admin section of the Settings window: the arena's bots, the
//! bot set to load, how bots are dispersed, and buttons to deploy, recall,
//! add, remove and save. Only zone admins see it.
//!
//! Three pages (owner, 2026-12-03), all views of the one lineup:
//! - **Bots**: every bot, the bot sets and how bots are dispersed;
//! - **Zero bot solo**: zero's solo bots, each with its own ship and freq;
//! - **Zero bot turret**: zero's turret team (a Terrier and its riders),
//!   one frequency for the whole team, deployed all at once.
//!
//! Keys: Up/Down choose a row; Left/Right change a value, a page or choose
//! a button; on a bot row Enter moves to the next column and Del recalls
//! (or brings back) the bot; Enter presses a button; Ctrl+S saves the
//! lineup with the zone.
//!
//! Mouse: click a page, a row, a value (or its `<` `>`), a bot's column
//! (click it again to change it), a bot's State (recall / bring back) or
//! a button; the wheel scrolls the bot list. Clicks and drawing share one
//! layout ([`ZoneAdmin::lines`]).

use crate::ui::{BitmapFont, TextColour};
use bots::behaviours::Behaviour;
use bots::command::{apply, BotCommand};
use bots::lineup::{BringIn, Lineup, State, Teams};
use bots::set::{BotSet, BotSpec, Freq, SHIPS};
use bots::skill::Skill;
use macroquad::prelude::*;
use sim::settings::ShipKind;

/// A page of the section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Bots,
    Solo,
    Turret,
}

impl Page {
    pub const ALL: [Page; 3] = [Page::Bots, Page::Solo, Page::Turret];

    pub fn name(self) -> &'static str {
        match self {
            Page::Bots => "Bots",
            Page::Solo => "Zero bot solo",
            Page::Turret => "Zero bot turret",
        }
    }

    /// The behaviour of the bots this page shows (`None`: every bot).
    pub fn behaviour(self) -> Option<Behaviour> {
        match self {
            Page::Bots => None,
            Page::Solo => Some(Behaviour::ZeroSolo),
            Page::Turret => Some(Behaviour::ZeroTurret),
        }
    }

    fn buttons(self) -> [&'static str; 4] {
        match self {
            Page::Bots => ["Deploy all", "Recall all", "Add bot", "Remove"],
            Page::Solo => ["Deploy solo", "Recall solo", "Add bot", "Remove"],
            Page::Turret => ["Deploy team", "Recall team", "Add bot", "Remove"],
        }
    }

    /// The bot columns this page edits.
    fn fields(self) -> &'static [Field] {
        match self {
            Page::Bots => &[Field::Ship, Field::Freq, Field::Skill, Field::Behaviour],
            Page::Solo => &[Field::Ship, Field::Freq, Field::Skill],
            Page::Turret => &[Field::Ship, Field::Skill],
        }
    }

    /// x of bot column `c`.
    fn field_x(self, c: usize) -> f32 {
        match self {
            Page::Turret => [238.0, 326.0][c],
            _ => [238.0, 326.0, 366.0, 422.0][c],
        }
    }
}

/// A bot column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Ship,
    Freq,
    Skill,
    Behaviour,
}

impl Field {
    fn header(self) -> &'static str {
        match self {
            Field::Ship => "Ship",
            Field::Freq => "Freq",
            Field::Skill => "Skill",
            Field::Behaviour => "Behaviour",
        }
    }
}

/// A row of the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Page,
    Arena,
    Set,
    SetButtons,
    /// The turret team's frequency.
    TeamFreq,
    /// A bot, by its place in the lineup.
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
    /// A digit typed (on a frequency).
    Digit(u8),
    /// Backspace (on a frequency).
    Backspace,
}

/// What the game must do after a key or click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdminResult {
    None,
    Changed,
    SaveZone,
    SaveSet(String),
}

/// Where a click landed on a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The row, nowhere in particular.
    Select,
    /// A value's `<`.
    Left,
    /// A value's `>`.
    Right,
    /// A value itself (next value).
    Value,
    /// A bot's column.
    Column(usize),
    /// A bot's State (recall / bring back).
    State,
    Button(usize),
}

/// A line of the pane, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Row(Row),
    Players,
    Header,
    /// An empty bot line (the first says how to add bots).
    Blank(bool),
}

const SET_BUTTONS: [&str; 3] = ["Load", "Add to current", "Save as set"];
/// The pane's left edge and line height.
const X: f32 = 138.0;
const TOP: f32 = 28.0;
const ROW_H: f32 = 14.0;
const PANE_W: f32 = 592.0 - 133.0 - 9.0;
/// Where bots' State is written.
const STATE_X: f32 = 526.0;
/// Bot lines shown at once.
const BOT_LINES: usize = 8;
/// The zero turret team the turret page's first "Add bot" makes.
const DEFAULT_TEAM: [ShipKind; 4] = [
    ShipKind::Terrier,
    ShipKind::Warbird,
    ShipKind::Spider,
    ShipKind::Javelin,
];

/// The section's state.
#[derive(Clone, Debug, Default)]
pub struct ZoneAdmin {
    pub page: Page,
    pub row: usize,
    pub column: usize,
    pub set_index: usize,
    /// The bot row last chosen (for the Remove button).
    last_bot: Option<usize>,
    /// First bot shown (of the page's bots) when there are more than fit.
    bot_scroll: usize,
    /// The wheel scrolled the list: don't pull it back to the selection.
    wheeled: bool,
    status: Option<String>,
    /// The zone shown at the top (the current zone's name).
    pub zone_name: String,
    /// The turret team's frequency while it has no bots.
    team_freq: Option<u16>,
    /// Digits are being typed into a frequency (the first one typed
    /// replaces the number; later ones add to it).
    typing: bool,
}

/// The lineup places of `page`'s bots.
pub fn page_bots(lineup: &Lineup, page: Page) -> Vec<usize> {
    (0..lineup.bots.len())
        .filter(|&i| {
            page.behaviour()
                .is_none_or(|b| lineup.bots[i].spec.behaviour == b)
        })
        .collect()
}

/// The section's rows for this lineup and page.
pub fn rows(lineup: &Lineup, page: Page) -> Vec<Row> {
    let mut r = vec![Row::Page];
    match page {
        Page::Bots => r.extend([Row::Arena, Row::Set, Row::SetButtons]),
        Page::Solo => {}
        Page::Turret => r.push(Row::TeamFreq),
    }
    r.extend(page_bots(lineup, page).into_iter().map(Row::Bot));
    match page {
        Page::Bots => r.extend([
            Row::Teams,
            Row::Keep,
            Row::BringIn,
            Row::EnterAt,
            Row::Buttons,
        ]),
        Page::Solo => r.extend([Row::BringIn, Row::Buttons]),
        Page::Turret => r.push(Row::Buttons),
    }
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

/// "3 solo bots: 1 in play, 2 waiting".
fn page_players_line(lineup: &Lineup, page: Page) -> String {
    let bots = page_bots(lineup, page);
    let playing = bots
        .iter()
        .filter(|&&i| matches!(lineup.bots[i].state, State::InPlay { .. }))
        .count();
    let what = if page == Page::Solo {
        "solo bots"
    } else {
        "turret bots"
    };
    format!(
        "{} {what}: {playing} in play, {} waiting",
        bots.len(),
        bots.len() - playing
    )
}

fn cycle<T: Copy + PartialEq>(all: &[T], now: T, up: bool) -> T {
    let i = all.iter().position(|x| *x == now).unwrap_or(0);
    let n = all.len();
    all[if up { (i + 1) % n } else { (i + n - 1) % n }]
}

/// The lowest frequency 2-9 no lineup bot is set to (players are usually
/// on 0 and 1).
fn free_freq(lineup: &Lineup) -> Option<u16> {
    (2..=9).find(|&f| lineup.bots.iter().all(|b| b.spec.freq != Freq::Fixed(f)))
}

/// Bring in `behaviour`'s bots only: they may come in, every other bot
/// still waiting stays out. Returns how many are coming.
pub fn deploy_only(lineup: &mut Lineup, behaviour: Behaviour) -> usize {
    let mut coming = 0;
    for b in lineup.bots.iter_mut() {
        let waiting = b.state == State::Waiting;
        if b.spec.behaviour == behaviour {
            b.held = false;
            coming += waiting as usize;
        } else if waiting {
            b.held = true;
        }
    }
    lineup.deploy_all = true;
    coming
}

/// Send `behaviour`'s bots out (and keep them out).
pub fn recall_only(lineup: &mut Lineup, behaviour: Behaviour) {
    for b in lineup.bots.iter_mut() {
        if b.spec.behaviour == behaviour {
            b.held = true;
        }
    }
}

impl ZoneAdmin {
    fn current(&self, lineup: &Lineup) -> Row {
        let r = rows(lineup, self.page);
        r[self.row.min(r.len() - 1)]
    }

    /// Show page `page`, from its top.
    pub fn set_page(&mut self, page: Page) {
        self.page = page;
        self.row = 0;
        self.column = 0;
        self.bot_scroll = 0;
        self.wheeled = false;
        self.last_bot = None;
        self.typing = false;
    }

    /// The turret team's frequency: its first bot's, else the one chosen,
    /// else a free one.
    pub fn team_freq(&self, lineup: &Lineup) -> u16 {
        page_bots(lineup, Page::Turret)
            .into_iter()
            .find_map(|i| match lineup.bots[i].spec.freq {
                Freq::Fixed(f) => Some(f),
                Freq::Auto => None,
            })
            .or(self.team_freq)
            .or_else(|| free_freq(lineup))
            .unwrap_or(2)
    }

    /// Before a new number is typed: the frequency under the cursor
    /// starts empty (a bot's becomes auto, the team's 0).
    fn clear_freq(&mut self, row: Row, lineup: &mut Lineup) {
        match row {
            Row::TeamFreq => self.set_team_freq(lineup, 0),
            Row::Bot(i) if self.page.fields().get(self.column) == Some(&Field::Freq) => {
                lineup.bots[i].spec.freq = Freq::Auto;
            }
            _ => {}
        }
    }

    fn set_team_freq(&mut self, lineup: &mut Lineup, f: u16) {
        self.team_freq = Some(f);
        for i in page_bots(lineup, Page::Turret) {
            lineup.bots[i].spec.freq = Freq::Fixed(f);
        }
    }

    /// Handle one key. `library` is the Workshop's sets.
    pub fn handle(
        &mut self,
        key: AdminKey,
        lineup: &mut Lineup,
        library: &[BotSet],
    ) -> AdminResult {
        let count = rows(lineup, self.page).len();
        self.row = self.row.min(count - 1);
        self.status = None;
        self.wheeled = false;
        if !library.is_empty() {
            self.set_index %= library.len();
        }
        match key {
            AdminKey::Save => return AdminResult::SaveZone,
            AdminKey::Up | AdminKey::Down => {
                self.typing = false;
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
        // The first digit typed starts a new number.
        let fresh = !self.typing;
        self.typing = matches!(key, AdminKey::Digit(_) | AdminKey::Backspace);
        let key = match key {
            AdminKey::Digit(d) if fresh => {
                self.clear_freq(row, lineup);
                AdminKey::Digit(d)
            }
            k => k,
        };
        let up = key == AdminKey::Right;
        let side = matches!(key, AdminKey::Left | AdminKey::Right);
        let fields = self.page.fields();
        let page = self.page;
        let result = self.act(row, key, side, up, fields, lineup, library);
        // Adding or removing bots moves the rows: stay on the same one.
        if self.page == page {
            let now = rows(lineup, page);
            if let Some(r) = now.iter().position(|x| *x == row) {
                self.row = r;
            }
            self.row = self.row.min(now.len() - 1);
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn act(
        &mut self,
        row: Row,
        key: AdminKey,
        side: bool,
        up: bool,
        fields: &[Field],
        lineup: &mut Lineup,
        library: &[BotSet],
    ) -> AdminResult {
        match (row, key) {
            (Row::Page, _) if side => {
                let page = cycle(&Page::ALL, self.page, up);
                self.set_page(page);
                AdminResult::None
            }
            (Row::Page, _) | (Row::Arena, _) | (Row::EnterAt, _) => AdminResult::None,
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
            (Row::TeamFreq, _) if side => {
                let f = match Freq::Fixed(self.team_freq(lineup)).step(up) {
                    Freq::Fixed(f) => f,
                    // The team always has a number: 9999 wraps to 0.
                    Freq::Auto if up => 0,
                    Freq::Auto => Freq::MAX,
                };
                self.set_team_freq(lineup, f);
                AdminResult::Changed
            }
            (Row::TeamFreq, AdminKey::Digit(d)) => {
                if let Freq::Fixed(f) = Freq::Fixed(self.team_freq(lineup)).type_digit(d) {
                    self.set_team_freq(lineup, f);
                }
                AdminResult::Changed
            }
            (Row::TeamFreq, AdminKey::Backspace) => {
                let f = match Freq::Fixed(self.team_freq(lineup)).erase() {
                    Freq::Fixed(f) => f,
                    Freq::Auto => 0,
                };
                self.set_team_freq(lineup, f);
                AdminResult::Changed
            }
            (Row::Bot(i), _) if side => {
                let spec = &mut lineup.bots[i].spec;
                match fields[self.column.min(fields.len() - 1)] {
                    Field::Ship => spec.ship = cycle(&SHIPS, spec.ship, up),
                    Field::Freq => spec.freq = spec.freq.step(up),
                    Field::Skill => spec.skill = cycle(&Skill::ALL, spec.skill, up),
                    Field::Behaviour => spec.behaviour = cycle(&Behaviour::ALL, spec.behaviour, up),
                }
                AdminResult::Changed
            }
            (Row::Bot(i), AdminKey::Digit(_) | AdminKey::Backspace)
                if fields.get(self.column) == Some(&Field::Freq) =>
            {
                let spec = &mut lineup.bots[i].spec;
                spec.freq = match key {
                    AdminKey::Digit(d) => spec.freq.type_digit(d),
                    _ => spec.freq.erase(),
                };
                AdminResult::Changed
            }
            (Row::Bot(_), AdminKey::Enter) => {
                self.column = (self.column + 1) % fields.len();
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
                    (self.column + 1).min(self.page.buttons().len() - 1)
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
        let page = self.page;
        match (page, self.column) {
            (Page::Bots, 0) => self.status = run(BotCommand::DeployAll, lineup),
            (Page::Bots, 1) => self.status = run(BotCommand::RecallAll, lineup),
            (Page::Bots, 2) => {
                let cmd = BotCommand::Add {
                    count: 1,
                    ship: SHIPS[0],
                    freq: Freq::Auto,
                    skill: Skill::Normal,
                    behaviour: Behaviour::PubFighter,
                };
                self.status = run(cmd, lineup);
            }
            (Page::Solo | Page::Turret, 0) => {
                let b = page.behaviour().expect("a zero page");
                let what = if page == Page::Solo {
                    "solo bots"
                } else {
                    "turret bots"
                };
                self.status = Some(if page_bots(lineup, page).is_empty() {
                    format!("No {what} yet: press {} first.", page.buttons()[2])
                } else {
                    match deploy_only(lineup, b) {
                        0 => format!("All the {what} are in play."),
                        n => format!("Bringing in {n} {what}; other waiting bots stay out."),
                    }
                });
            }
            (Page::Solo | Page::Turret, 1) => {
                recall_only(lineup, page.behaviour().expect("a zero page"));
                self.status = Some(if page == Page::Solo {
                    "Solo bots recalled.".into()
                } else {
                    "Turret team recalled.".into()
                });
            }
            (Page::Solo, 2) => {
                let freq = free_freq(lineup).map_or(Freq::Auto, Freq::Fixed);
                let i = lineup.add(BotSpec {
                    name: "Solo".into(),
                    ship: ShipKind::Warbird,
                    freq,
                    skill: Skill::Normal,
                    behaviour: Behaviour::ZeroSolo,
                });
                self.status = Some(format!(
                    "{} added: a Warbird on freq {}. Set its ship and freq above.",
                    lineup.bots[i].spec.name,
                    freq.text()
                ));
            }
            (Page::Turret, 2) => {
                let f = self.team_freq(lineup);
                let empty = page_bots(lineup, Page::Turret).is_empty();
                let ships: &[ShipKind] = if empty {
                    &DEFAULT_TEAM
                } else {
                    &[ShipKind::Warbird]
                };
                for &ship in ships {
                    lineup.add(BotSpec {
                        name: if ship == ShipKind::Terrier {
                            "Carrier".into()
                        } else {
                            "Turret".into()
                        },
                        ship,
                        freq: Freq::Fixed(f),
                        skill: Skill::Normal,
                        behaviour: Behaviour::ZeroTurret,
                    });
                }
                self.team_freq = Some(f);
                self.status = Some(if empty {
                    format!(
                        "Turret team added on freq {f}: a Terrier, Warbird, Spider and Javelin."
                    )
                } else {
                    "Turret added: a Warbird. Set its ship above.".into()
                });
            }
            (_, 3) => match self.last_bot.filter(|&i| {
                i < lineup.bots.len()
                    && page
                        .behaviour()
                        .is_none_or(|b| lineup.bots[i].spec.behaviour == b)
            }) {
                Some(i) => {
                    let b = lineup.bots.remove(i);
                    self.status = Some(format!("{} removed from the lineup.", b.spec.name));
                    self.last_bot = None;
                }
                None => self.status = Some("First choose a bot's row, then Remove.".into()),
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
            Row::Page => {
                return "Click a page, or Left/Right: Bots, Zero bot solo, Zero bot turret.".into()
            }
            Row::TeamFreq => "Team's freq (0-9999): type it or Left/Right.".into(),
            Row::Bot(_) if self.page.fields().get(self.column) == Some(&Field::Freq) => {
                "Freq 0-9999: type the number (Backspace erases) or Left/Right.".into()
            }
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
                    None => "Remove: first choose a bot's row, then come back here.".into(),
                }
            }
            Row::Buttons if self.page == Page::Turret && self.column == 0 => {
                "Deploy team brings the whole turret team in at once.".into()
            }
            Row::Buttons if self.page == Page::Solo && self.column == 0 => {
                "Deploy solo brings in the solo bots; other waiting bots stay out.".into()
            }
            Row::Buttons => {
                "Enter or click presses a button. Ctrl+S saves the lineup with the zone.".into()
            }
            Row::Arena => "This zone has one arena.".into(),
        };
        text + TAIL
    }

    /// Keep the bot scroll in range, and the chosen bot in view (unless
    /// the wheel moved the list).
    fn settle(&mut self, lineup: &Lineup) {
        let rows = rows(lineup, self.page);
        self.row = self.row.min(rows.len() - 1);
        let bots = page_bots(lineup, self.page);
        if !self.wheeled {
            if let Row::Bot(i) = rows[self.row] {
                let k = bots.iter().position(|&b| b == i).unwrap_or(0);
                if k < self.bot_scroll {
                    self.bot_scroll = k;
                } else if k >= self.bot_scroll + BOT_LINES {
                    self.bot_scroll = k + 1 - BOT_LINES;
                }
            }
        }
        self.bot_scroll = self.bot_scroll.min(bots.len().saturating_sub(BOT_LINES));
    }

    /// The pane's lines and their y (from the window's top), as drawn.
    pub fn lines(&self, lineup: &Lineup) -> Vec<(Line, f32)> {
        let mut v = vec![Line::Row(Row::Page)];
        match self.page {
            Page::Bots => v.extend([Row::Arena, Row::Set, Row::SetButtons].map(Line::Row)),
            Page::Solo => {}
            Page::Turret => v.push(Line::Row(Row::TeamFreq)),
        }
        v.extend([Line::Players, Line::Header]);
        let bots = page_bots(lineup, self.page);
        let shown: Vec<usize> = bots
            .iter()
            .copied()
            .skip(self.bot_scroll)
            .take(BOT_LINES)
            .collect();
        v.extend(shown.iter().map(|&i| Line::Row(Row::Bot(i))));
        v.extend((shown.len()..BOT_LINES).map(|k| Line::Blank(k == 0 && bots.is_empty())));
        match self.page {
            Page::Bots => v.extend(
                [
                    Row::Teams,
                    Row::Keep,
                    Row::BringIn,
                    Row::EnterAt,
                    Row::Buttons,
                ]
                .map(Line::Row),
            ),
            Page::Solo => v.extend([Row::BringIn, Row::Buttons].map(Line::Row)),
            Page::Turret => v.push(Line::Row(Row::Buttons)),
        }
        v.into_iter()
            .enumerate()
            .map(|(k, l)| (l, TOP + k as f32 * ROW_H))
            .collect()
    }

    /// A value row's label, value and the value's x.
    fn value(
        &self,
        row: Row,
        lineup: &Lineup,
        library: &[BotSet],
    ) -> Option<(&'static str, String, f32)> {
        Some(match row {
            Row::Arena => (
                "Arena",
                if self.zone_name.is_empty() {
                    "Local test zone (SVS)".into()
                } else {
                    self.zone_name.clone()
                },
                218.0,
            ),
            Row::Set => (
                "Bot set",
                library
                    .get(self.set_index)
                    .map_or("(none)".into(), |s| s.name.clone()),
                218.0,
            ),
            Row::TeamFreq => ("Team freq", self.team_freq(lineup).to_string(), 258.0),
            Row::Teams => ("Teams", lineup.dispersal.teams.name().into(), 258.0),
            Row::Keep => (
                "Keep arena at",
                lineup
                    .dispersal
                    .keep
                    .map_or("Off".to_string(), |k| format!("{k} pilots")),
                258.0,
            ),
            Row::BringIn => ("Bring in", lineup.dispersal.bring_in.name(), 258.0),
            Row::EnterAt => ("Enter at", "Normal spawn".into(), 258.0),
            _ => return None,
        })
    }

    /// A button row's labels and first x.
    fn button_row(&self, row: Row) -> Option<(Vec<&'static str>, f32)> {
        match row {
            Row::Page => Some((Page::ALL.iter().map(|p| p.name()).collect(), X)),
            Row::SetButtons => Some((SET_BUTTONS.to_vec(), 218.0)),
            Row::Buttons => Some((self.page.buttons().to_vec(), X)),
            _ => None,
        }
    }

    /// Where `(x, y)` (from the window's top-left) is: a row and the spot
    /// on it.
    pub fn hit(&self, lineup: &Lineup, library: &[BotSet], x: f32, y: f32) -> Option<(Row, Hit)> {
        if !(136.0..136.0 + PANE_W).contains(&x) {
            return None;
        }
        let row = self.lines(lineup).into_iter().find_map(|(l, ly)| match l {
            Line::Row(r) if (ly - 1.0..ly - 1.0 + ROW_H).contains(&y) => Some(r),
            _ => None,
        })?;
        if let Some((labels, x0)) = self.button_row(row) {
            let mut bx = x0;
            for (c, label) in labels.iter().enumerate() {
                let w = (label.len() as f32 + 4.0) * 8.0;
                if (bx..bx + w).contains(&x) {
                    return Some((row, Hit::Button(c)));
                }
                bx += w + 8.0;
            }
            return Some((row, Hit::Select));
        }
        if let Some((_, v, vx)) = self.value(row, lineup, library) {
            let rx = vx + 16.0 + v.len() as f32 * 8.0 + 8.0;
            let hit = if (vx - 4.0..vx + 12.0).contains(&x) {
                Hit::Left
            } else if (rx - 4.0..rx + 12.0).contains(&x) {
                Hit::Right
            } else if (vx + 12.0..rx - 4.0).contains(&x) {
                Hit::Value
            } else {
                Hit::Select
            };
            return Some((row, hit));
        }
        if let Row::Bot(_) = row {
            if x >= STATE_X {
                return Some((row, Hit::State));
            }
            let n = self.page.fields().len();
            for c in 0..n {
                let end = if c + 1 < n {
                    self.page.field_x(c + 1)
                } else {
                    STATE_X
                };
                if (self.page.field_x(c)..end).contains(&x) {
                    return Some((row, Hit::Column(c)));
                }
            }
        }
        Some((row, Hit::Select))
    }

    /// A left click at `(x, y)` (from the window's top-left).
    pub fn click(
        &mut self,
        x: f32,
        y: f32,
        lineup: &mut Lineup,
        library: &[BotSet],
    ) -> AdminResult {
        self.settle(lineup);
        let Some((row, hit)) = self.hit(lineup, library, x, y) else {
            return AdminResult::None;
        };
        if row == Row::Page {
            if let Hit::Button(c) = hit {
                self.set_page(Page::ALL[c]);
                self.status = None;
            }
            return AdminResult::None;
        }
        let Some(r) = rows(lineup, self.page).iter().position(|x| *x == row) else {
            return AdminResult::None;
        };
        let same_row = self.row == r;
        self.row = r;
        self.wheeled = false;
        self.typing = false;
        if !same_row {
            self.column = 0;
        }
        if let Row::Bot(i) = row {
            self.last_bot = Some(i);
        }
        match hit {
            Hit::Select => {
                self.status = None;
                AdminResult::None
            }
            Hit::Left => self.handle(AdminKey::Left, lineup, library),
            Hit::Right | Hit::Value => self.handle(AdminKey::Right, lineup, library),
            Hit::Column(c) => {
                let again = same_row && self.column == c;
                self.column = c;
                if again {
                    self.handle(AdminKey::Right, lineup, library)
                } else {
                    self.status = None;
                    AdminResult::None
                }
            }
            Hit::State => self.handle(AdminKey::Delete, lineup, library),
            Hit::Button(c) => {
                self.column = c;
                self.handle(AdminKey::Enter, lineup, library)
            }
        }
    }

    /// The mouse wheel over the pane: `up` scrolls the bot list up.
    pub fn wheel(&mut self, lineup: &Lineup, up: bool) {
        let n = page_bots(lineup, self.page).len();
        self.bot_scroll = if up {
            self.bot_scroll.saturating_sub(1)
        } else {
            (self.bot_scroll + 1).min(n.saturating_sub(BOT_LINES))
        };
        self.wheeled = true;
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
        self.settle(lineup);
        let (ox, oy) = origin;
        let text = |s: &str, x: f32, y: f32, c: TextColour| font.draw(s, ox + x, oy + y, c);
        let rows = rows(lineup, self.page);
        let selected = rows[self.row];
        let colour = |on: bool| {
            if on {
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
        let fields = self.page.fields();
        for (line, ly) in self.lines(lineup) {
            if line == Line::Row(selected) {
                draw_rectangle(
                    ox + 136.0,
                    oy + ly - 1.0,
                    PANE_W,
                    ROW_H,
                    Color::from_rgba(24, 57, 16, 255),
                );
            }
            match line {
                Line::Players => {
                    text("Players", X, ly, TextColour::Crimson);
                    let s = match self.page {
                        Page::Bots => players_line(lineup),
                        page => page_players_line(lineup, page),
                    };
                    text(&s, 218.0, ly, TextColour::White);
                }
                Line::Header => {
                    text("Bot", X, ly, TextColour::Crimson);
                    for (c, f) in fields.iter().enumerate() {
                        text(f.header(), self.page.field_x(c), ly, TextColour::Crimson);
                    }
                    text("State", STATE_X, ly, TextColour::Crimson);
                }
                Line::Blank(true) => {
                    let hint = if self.page == Page::Solo {
                        "No solo bots yet: click Add bot below."
                    } else {
                        "No turret team yet: Add bot below adds a team."
                    };
                    text(hint, X, ly, TextColour::White);
                }
                Line::Blank(false) => {}
                Line::Row(row) => {
                    let on = row == selected;
                    if let Some((labels, x0)) = self.button_row(row) {
                        let mut bx = x0;
                        for (c, label) in labels.iter().enumerate() {
                            let lit = if row == Row::Page {
                                Page::ALL[c] == self.page
                            } else {
                                on && self.column == c
                            };
                            text(&format!("[ {label} ]"), bx, ly, colour(lit));
                            bx += (label.len() as f32 + 5.0) * 8.0;
                        }
                    } else if let Some((label, v, vx)) = self.value(row, lineup, library) {
                        let c = if row == Row::Arena {
                            TextColour::Crimson
                        } else {
                            colour(on)
                        };
                        text(label, X, ly, c);
                        arrows(&v, vx, ly);
                        if row == Row::Arena {
                            text("1 of 1", 530.0, ly, TextColour::Green);
                        }
                    } else if let Row::Bot(i) = row {
                        let b = &lineup.bots[i];
                        let (freq, state) = match b.state {
                            State::InPlay { freq, .. } => (freq.to_string(), "In play"),
                            State::Waiting if b.held => (b.spec.freq.text(), "Out"),
                            State::Waiting => (b.spec.freq.text(), "Waiting"),
                        };
                        let base = if matches!(b.state, State::InPlay { .. }) {
                            TextColour::Green
                        } else {
                            TextColour::White
                        };
                        text(
                            &b.spec.name,
                            X,
                            ly,
                            if on { TextColour::Yellow } else { base },
                        );
                        for (k, f) in fields.iter().enumerate() {
                            let v = match f {
                                Field::Ship => b.spec.ship.section_name().to_string(),
                                Field::Freq => freq.clone(),
                                Field::Skill => b.spec.skill.name().to_string(),
                                Field::Behaviour => b.spec.behaviour.name().to_string(),
                            };
                            let c = if on && k == self.column {
                                TextColour::Yellow
                            } else {
                                base
                            };
                            text(&v, self.page.field_x(k), ly, c);
                        }
                        text(state, STATE_X, ly, base);
                    }
                }
            }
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
        z.row = rows(l, z.page)
            .iter()
            .position(|r| *r == row)
            .expect("row exists");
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
        let r = rows(&l, Page::Bots);
        assert_eq!(r[..4], [Row::Page, Row::Arena, Row::Set, Row::SetButtons]);
        assert_eq!(r[4], Row::Bot(0));
        assert_eq!(r[11], Row::Bot(7));
        assert_eq!(
            r[12..],
            [
                Row::Teams,
                Row::Keep,
                Row::BringIn,
                Row::EnterAt,
                Row::Buttons
            ]
        );
        assert_eq!(rows(&Lineup::default(), Page::Bots).len(), 9);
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
        assert_eq!(l.bots[0].spec.ship, ShipKind::Nightwasp, "wraps to ship 9");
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
        while rows(&l, z.page)[z.row] != Row::Buttons {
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
    /// The y of `row`'s line on the current page.
    fn y_of(z: &ZoneAdmin, l: &Lineup, row: Row) -> f32 {
        z.lines(l)
            .into_iter()
            .find(|(line, _)| *line == Line::Row(row))
            .expect("row shown")
            .1
            + 3.0
    }

    #[test]
    fn every_button_row_fits_the_pane() {
        for page in Page::ALL {
            let mut z = ZoneAdmin::default();
            z.set_page(page);
            for row in [Row::Page, Row::SetButtons, Row::Buttons] {
                let (labels, x0) = z.button_row(row).unwrap();
                let end = x0
                    + labels
                        .iter()
                        .map(|l| (l.len() as f32 + 5.0) * 8.0)
                        .sum::<f32>()
                    - 8.0;
                assert!(end <= 136.0 + PANE_W, "{page:?} {row:?}: ends at {end}");
            }
        }
    }

    #[test]
    fn freqs_go_to_9999_and_can_be_typed() {
        let (mut z, mut l, lib) = loaded();
        admin_on(Row::Bot(0), &mut z, &l); // Raptor, freq 1
        z.handle(AdminKey::Enter, &mut l, &lib); // to Freq
        for d in [8, 0, 2, 5] {
            z.handle(AdminKey::Digit(d), &mut l, &lib);
        }
        assert_eq!(l.bots[0].spec.freq, Freq::Fixed(8025), "typing replaces");
        z.handle(AdminKey::Backspace, &mut l, &lib);
        assert_eq!(l.bots[0].spec.freq, Freq::Fixed(802));
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(l.bots[0].spec.freq, Freq::Fixed(803));
        // After another key, typing starts a new number.
        z.handle(AdminKey::Digit(4), &mut l, &lib);
        assert_eq!(l.bots[0].spec.freq, Freq::Fixed(4));
        // Digits elsewhere do nothing.
        z.column = 0;
        z.handle(AdminKey::Digit(7), &mut l, &lib);
        assert_eq!(l.bots[0].spec.ship, ShipKind::Warbird);
        // The turret team's freq too.
        z.set_page(Page::Turret);
        admin_on(Row::TeamFreq, &mut z, &l);
        for d in [1, 2, 0] {
            z.handle(AdminKey::Digit(d), &mut l, &lib);
        }
        assert_eq!(z.team_freq(&l), 120);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(z.team_freq(&l), 119);
    }

    #[test]
    fn pages_cycle_and_have_their_rows() {
        let (mut z, mut l, lib) = loaded();
        assert_eq!(z.page, Page::Bots);
        z.handle(AdminKey::Right, &mut l, &lib); // on the Page row
        assert_eq!(z.page, Page::Solo);
        assert_eq!(
            rows(&l, Page::Solo),
            [Row::Page, Row::BringIn, Row::Buttons]
        );
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(z.page, Page::Turret);
        assert_eq!(
            rows(&l, Page::Turret),
            [Row::Page, Row::TeamFreq, Row::Buttons]
        );
        z.handle(AdminKey::Right, &mut l, &lib);
        assert_eq!(z.page, Page::Bots, "wraps");
    }

    #[test]
    fn solo_page_adds_and_deploys_only_solo_bots() {
        let (mut z, mut l, lib) = loaded();
        z.set_page(Page::Solo);
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 2; // Add bot
        z.handle(AdminKey::Enter, &mut l, &lib);
        z.handle(AdminKey::Enter, &mut l, &lib);
        let solo = page_bots(&l, Page::Solo);
        assert_eq!(solo.len(), 2);
        let (a, b) = (&l.bots[solo[0]].spec, &l.bots[solo[1]].spec);
        assert_eq!(
            (a.ship, a.behaviour),
            (ShipKind::Warbird, Behaviour::ZeroSolo)
        );
        assert!(matches!(a.freq, Freq::Fixed(f) if f >= 2), "{:?}", a.freq);
        assert_ne!(a.freq, b.freq, "each on its own freq");
        // Its own ship and freq: columns Ship, Freq, Skill.
        admin_on(Row::Bot(solo[0]), &mut z, &l);
        z.handle(AdminKey::Left, &mut l, &lib);
        assert_eq!(l.bots[solo[0]].spec.ship, ShipKind::Nightwasp);
        z.handle(AdminKey::Enter, &mut l, &lib);
        z.handle(AdminKey::Enter, &mut l, &lib);
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(z.column, 0, "three columns");
        // Deploy solo: only the solo bots may come in.
        admin_on(Row::Buttons, &mut z, &l);
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert!(l.deploy_all);
        for (i, b) in l.bots.iter().enumerate() {
            assert_eq!(b.held, !solo.contains(&i), "{}", b.spec.name);
        }
        // Recall solo.
        z.column = 1;
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert!(solo.iter().all(|&i| l.bots[i].held));
    }

    #[test]
    fn turret_page_adds_a_team_on_one_freq() {
        let (mut z, mut l, lib) = loaded();
        z.set_page(Page::Turret);
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 0;
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert!(
            z.help_line(&l, &lib).contains("Add bot"),
            "nothing to deploy yet"
        );
        z.column = 2; // Add bot: the default team
        z.handle(AdminKey::Enter, &mut l, &lib);
        let team = page_bots(&l, Page::Turret);
        let ships: Vec<ShipKind> = team.iter().map(|&i| l.bots[i].spec.ship).collect();
        assert_eq!(ships, DEFAULT_TEAM);
        let f = z.team_freq(&l);
        assert!(team.iter().all(|&i| l.bots[i].spec.freq == Freq::Fixed(f)));
        // Team freq changes every turret bot.
        admin_on(Row::TeamFreq, &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib);
        assert!(team
            .iter()
            .all(|&i| l.bots[i].spec.freq == Freq::Fixed(f + 1)));
        // Another turret: a Warbird on the team's freq.
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 2;
        z.handle(AdminKey::Enter, &mut l, &lib);
        let last = *page_bots(&l, Page::Turret).last().unwrap();
        assert_eq!(l.bots[last].spec.ship, ShipKind::Warbird);
        assert_eq!(l.bots[last].spec.freq, Freq::Fixed(f + 1));
        // Turret bots edit Ship and Skill only.
        admin_on(Row::Bot(last), &mut z, &l);
        z.handle(AdminKey::Enter, &mut l, &lib);
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(z.column, 0);
        // Remove on this page takes only a turret bot.
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 3;
        z.handle(AdminKey::Enter, &mut l, &lib);
        assert_eq!(page_bots(&l, Page::Turret).len(), 4);
        // The Bots page shows them too.
        assert_eq!(page_bots(&l, Page::Bots).len(), l.bots.len());
    }

    #[test]
    fn clicks_pages_values_columns_state_and_buttons() {
        let (mut z, mut l, lib) = loaded();
        // A page button.
        let y = y_of(&z, &l, Row::Page);
        z.click(X + 9.0 * 8.0 + 4.0, y, &mut l, &lib); // "[ Zero bot solo ]"
        assert_eq!(z.page, Page::Solo);
        z.click(X + 2.0, y, &mut l, &lib); // "[ Bots ]"
        assert_eq!(z.page, Page::Bots);
        // A value's arrows and the value itself.
        let y = y_of(&z, &l, Row::Keep);
        z.click(258.0 + 2.0, y, &mut l, &lib); // "<"
        assert_eq!(l.dispersal.keep, Some(32));
        z.click(258.0 + 20.0, y, &mut l, &lib); // "32 pilots": next
        assert_eq!(l.dispersal.keep, None);
        // A bot's Ship column: the first click chooses it, the next
        // changes it.
        let y = y_of(&z, &l, Row::Bot(0));
        z.click(240.0, y, &mut l, &lib);
        assert_eq!(l.bots[0].spec.ship, ShipKind::Warbird);
        z.click(240.0, y, &mut l, &lib);
        assert_eq!(l.bots[0].spec.ship, ShipKind::Javelin);
        // Its Behaviour column.
        z.click(430.0, y, &mut l, &lib);
        assert_eq!(z.column, 3);
        // Its State recalls it.
        z.click(STATE_X + 4.0, y, &mut l, &lib);
        assert!(l.bots[0].held);
        // A button.
        let y = y_of(&z, &l, Row::Buttons);
        z.click(X + 4.0, y, &mut l, &lib); // Deploy all
        assert!(l.deploy_all && !l.bots[0].held);
        // Outside the pane: nothing.
        assert_eq!(z.hit(&l, &lib, 50.0, y), None);
    }

    #[test]
    fn wheel_scrolls_bots_and_keys_bring_the_choice_back() {
        let (mut z, mut l, lib) = loaded();
        for _ in 0..4 {
            z.handle(AdminKey::Enter, &mut l, &lib);
        }
        admin_on(Row::Buttons, &mut z, &l);
        z.column = 2;
        for _ in 0..4 {
            z.handle(AdminKey::Enter, &mut l, &lib); // 12 bots
        }
        z.wheel(&l, false);
        z.wheel(&l, false);
        z.settle(&l);
        assert_eq!(z.bot_scroll, 2);
        let first = z.lines(&l).into_iter().find_map(|(line, _)| match line {
            Line::Row(Row::Bot(i)) => Some(i),
            _ => None,
        });
        assert_eq!(first, Some(2));
        for _ in 0..30 {
            z.wheel(&l, false);
        }
        assert_eq!(z.bot_scroll, 4, "no further than the last bot");
        admin_on(Row::Bot(0), &mut z, &l);
        z.handle(AdminKey::Right, &mut l, &lib);
        z.settle(&l);
        assert_eq!(z.bot_scroll, 0, "a key brings the chosen bot into view");
    }
}
