//! The stat box: Continuum's player roster in the top-left corner. F2
//! cycles its views (Names, Points, Point Sort, Team Sort, Full,
//! Frequency, hidden), PgUp/PgDn move the selection tick. Layout and
//! rules after the nullspace-rs client's `statbox.rs` (read for facts):
//! names cut to 12 letters, your own team in yellow, others white; Team
//! Sort heads each team with its frequency, a dashed line and its count.

use crate::ui::{BitmapFont, TextColour};
use macroquad::prelude::*;

const NAME_LEN: usize = 12;
const SQUAD_LEN: usize = 10;
/// Rows shown at once (nullspace-rs: a sliding view of 20).
const ROWS: usize = 20;

/// The stat box views, in F2 order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Names,
    Points,
    PointSort,
    TeamSort,
    Full,
    Frequency,
    Hidden,
}

/// What the roster knows about a player.
#[derive(Clone, Debug, Default)]
pub struct RosterPlayer {
    pub name: String,
    pub squad: String,
    pub freq: u16,
    pub points: i64,
    pub wins: u32,
    pub losses: u32,
    pub flags: u32,
    pub me: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    /// Your own team (yellow).
    Own,
    Other,
    /// Team headings (red).
    Heading,
}

/// One row of the box: its text (the font is fixed width, so columns are
/// spaces) and the player it is about, if any.
#[derive(Clone, Debug)]
pub struct Line {
    text: String,
    pub colour: Colour,
    pub player: Option<usize>,
}

#[cfg(test)]
impl Line {
    pub fn text(&self) -> String {
        self.text.clone()
    }
}

#[derive(Default)]
pub struct Statbox {
    pub view: View,
    /// The ticked (selected) row's player, as an index into the list.
    pub selected: usize,
}

impl Statbox {
    /// F2: the next view.
    pub fn next_view(&mut self) {
        self.view = match self.view {
            View::Names => View::Points,
            View::Points => View::PointSort,
            View::PointSort => View::TeamSort,
            View::TeamSort => View::Full,
            View::Full => View::Frequency,
            View::Frequency => View::Hidden,
            View::Hidden => View::Names,
        };
    }

    /// PgUp / PgDn: move the tick (and bring a hidden box back).
    pub fn move_selected(&mut self, down: bool, players: usize) {
        if self.view == View::Hidden {
            self.view = View::Names;
            return;
        }
        if down {
            self.selected = (self.selected + 1).min(players.saturating_sub(1));
        } else {
            self.selected = self.selected.saturating_sub(1);
        }
    }

    /// Draw in the top-left corner (HUD pixels).
    pub fn draw(&self, players: &[RosterPlayer], font: &BitmapFont, tick: &Texture2D) {
        if self.view == View::Hidden || players.is_empty() {
            return;
        }
        let my_freq = players.iter().find(|p| p.me).map_or(0, |p| p.freq);
        let rows = lines(self.view, players, my_freq);
        let (left, right) = heading(self.view, players.len());
        let width_chars = rows
            .iter()
            .map(|l| l.text.len())
            .chain([left.len() + 1 + right.len()])
            .max()
            .unwrap_or(10);
        let (x0, y0) = (2.0, 2.0);
        let text_x = x0 + 13.0;
        let w = 13.0 + width_chars as f32 * BitmapFont::W + 4.0;
        let shown = rows.len().min(ROWS);
        let h = 4.0 + (shown as f32 + 1.0) * BitmapFont::H + 6.0;
        draw_rectangle(x0, y0, w, h, Color::new(0.0, 0.0, 0.0, 0.85));
        let border = Color::new(0.52, 0.52, 0.56, 1.0);
        draw_rectangle_lines(x0, y0, w, h, 1.0, border);
        font.draw(&left, text_x, y0 + 3.0, TextColour::Green);
        let rx = x0 + w - 4.0 - right.len() as f32 * BitmapFont::W;
        font.draw(&right, rx, y0 + 3.0, TextColour::Green);
        let line_y = y0 + 3.0 + BitmapFont::H + 2.0;
        draw_rectangle(x0 + 1.0, line_y, w - 2.0, 1.0, border);
        // Keep the ticked row in view.
        let sel_row = rows
            .iter()
            .position(|l| l.player == Some(self.selected))
            .unwrap_or(0);
        let top = sel_row
            .saturating_sub(ROWS - 1)
            .min(rows.len().saturating_sub(ROWS));
        for (n, l) in rows.iter().skip(top).take(ROWS).enumerate() {
            let y = line_y + 3.0 + n as f32 * BitmapFont::H;
            let c = match l.colour {
                Colour::Own => TextColour::Yellow,
                Colour::Other => TextColour::White,
                Colour::Heading => TextColour::Crimson,
            };
            font.draw(&l.text, text_x, y, c);
            if l.player == Some(self.selected) {
                // The roster's red tick (spectate.bm2, frame 0).
                draw_texture_ex(
                    tick,
                    x0 + 3.0,
                    y + 2.0,
                    WHITE,
                    DrawTextureParams {
                        source: Some(Rect::new(0.0, 0.0, 8.0, 8.0)),
                        ..Default::default()
                    },
                );
            }
        }
    }
}

/// The heading: the number of players on the left, the view's name (or
/// column names) on the right.
fn heading(view: View, count: usize) -> (String, String) {
    let right = match view {
        View::Points => "Points".into(),
        View::PointSort => "Point Sort".into(),
        View::TeamSort => "Team Sort".into(),
        View::Full => format!(
            "{:<w$} {:>4} {:>4} {:>4} {:>4}",
            "Squad",
            "W",
            "L",
            "R",
            "Ave",
            w = SQUAD_LEN
        ),
        View::Frequency => "Points  Win Lose Flag".into(),
        _ => String::new(),
    };
    let left = if view == View::Frequency {
        "Freq".into()
    } else {
        count.to_string()
    };
    (left, right)
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Player order for a view (indices into `players`).
pub fn sorted(view: View, players: &[RosterPlayer]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..players.len()).collect();
    let name = |i: &usize| players[*i].name.to_lowercase();
    match view {
        View::PointSort => v.sort_by(|a, b| {
            players[*b]
                .points
                .cmp(&players[*a].points)
                .then(name(a).cmp(&name(b)))
        }),
        View::TeamSort | View::Frequency => v.sort_by(|a, b| {
            players[*a]
                .freq
                .cmp(&players[*b].freq)
                .then(players[*b].points.cmp(&players[*a].points))
                .then(name(a).cmp(&name(b)))
        }),
        _ => v.sort_by_key(name),
    }
    v
}

/// The rows of the box for a view.
pub fn lines(view: View, players: &[RosterPlayer], my_freq: u16) -> Vec<Line> {
    let colour = |p: &RosterPlayer| {
        if p.freq == my_freq {
            Colour::Own
        } else {
            Colour::Other
        }
    };
    let order = sorted(view, players);
    let points_w = players
        .iter()
        .map(|p| p.points.to_string().len())
        .max()
        .unwrap_or(1);
    let row = |i: usize, text: String| Line {
        text,
        colour: colour(&players[i]),
        player: Some(i),
    };
    match view {
        View::Hidden => Vec::new(),
        View::Names => order
            .into_iter()
            .map(|i| row(i, format!("{:<NAME_LEN$}", cut(&players[i].name, NAME_LEN))))
            .collect(),
        View::Points | View::PointSort => order
            .into_iter()
            .map(|i| {
                let p = &players[i];
                row(
                    i,
                    format!(
                        "{:<NAME_LEN$}  {:>points_w$}",
                        cut(&p.name, NAME_LEN),
                        p.points
                    ),
                )
            })
            .collect(),
        View::TeamSort => {
            let mut out = Vec::new();
            let mut last = None;
            for i in order {
                let p = &players[i];
                if last != Some(p.freq) {
                    last = Some(p.freq);
                    let count = players.iter().filter(|q| q.freq == p.freq).count();
                    let freq = if p.freq < 100 {
                        format!("{:04}", p.freq)
                    } else {
                        "----".into()
                    };
                    out.push(Line {
                        text: format!("{freq}-------------{count:>3}"),
                        colour: Colour::Heading,
                        player: None,
                    });
                }
                out.push(row(
                    i,
                    format!("{:<NAME_LEN$}{:>8}", cut(&p.name, NAME_LEN), p.points),
                ));
            }
            out
        }
        View::Full => order
            .into_iter()
            .map(|i| {
                let p = &players[i];
                let games = (p.wins + p.losses).max(1) as f32;
                row(
                    i,
                    format!(
                        "{:<NAME_LEN$} {:<SQUAD_LEN$} {:>4} {:>4} {:>4} {:>4.1}",
                        cut(&p.name, NAME_LEN),
                        cut(&p.squad, SQUAD_LEN),
                        p.wins,
                        p.losses,
                        0,
                        p.points as f32 / games
                    ),
                )
            })
            .collect(),
        View::Frequency => {
            let mut out: Vec<Line> = Vec::new();
            let mut freqs: Vec<u16> = order.iter().map(|&i| players[i].freq).collect();
            freqs.dedup();
            for f in freqs {
                let team = players.iter().filter(|p| p.freq == f);
                let (pts, w, l, fl) = team.fold((0i64, 0u32, 0u32, 0u32), |a, p| {
                    (a.0 + p.points, a.1 + p.wins, a.2 + p.losses, a.3 + p.flags)
                });
                let first = players.iter().position(|p| p.freq == f);
                out.push(Line {
                    text: format!("{f:<6}{pts:>8}{w:>5}{l:>5}{fl:>5}"),
                    colour: if f == my_freq {
                        Colour::Own
                    } else {
                        Colour::Other
                    },
                    player: first,
                });
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str, freq: u16, points: i64) -> RosterPlayer {
        RosterPlayer {
            name: name.into(),
            freq,
            points,
            ..Default::default()
        }
    }

    #[test]
    fn f2_cycles_the_views_as_continuum() {
        let mut s = Statbox::default();
        assert_eq!(s.view, View::Names);
        let order = [
            View::Points,
            View::PointSort,
            View::TeamSort,
            View::Full,
            View::Frequency,
            View::Hidden,
            View::Names,
        ];
        for v in order {
            s.next_view();
            assert_eq!(s.view, v);
        }
    }

    #[test]
    fn point_sort_puts_the_highest_first() {
        let players = vec![p("a", 0, 5), p("b", 0, 50), p("c", 1, 20)];
        let order: Vec<&str> = sorted(View::PointSort, &players)
            .iter()
            .map(|&i| players[i].name.as_str())
            .collect();
        assert_eq!(order, ["b", "c", "a"]);
        let names: Vec<&str> = sorted(View::Names, &players)
            .iter()
            .map(|&i| players[i].name.as_str())
            .collect();
        assert_eq!(names, ["a", "b", "c"]);
    }

    #[test]
    fn team_sort_heads_each_team() {
        let players = vec![p("zed", 2, 10), p("amy", 1, 30), p("bob", 1, 5)];
        let lines = lines(View::TeamSort, &players, 1);
        let text: Vec<String> = lines.iter().map(|l| l.text()).collect();
        assert_eq!(text[0], "0001-------------  2");
        assert!(text[1].starts_with("amy") && text[1].ends_with("30"));
        assert!(text[2].starts_with("bob"));
        assert_eq!(text[3], "0002-------------  1");
        // Your own team in yellow, others white; team heads red.
        assert_eq!(lines[1].colour, Colour::Own);
        assert_eq!(lines[4].colour, Colour::Other);
        assert_eq!(lines[0].colour, Colour::Heading);
    }

    #[test]
    fn frequency_view_adds_up_each_team() {
        let players = vec![p("a", 0, 5), p("b", 0, 7), p("c", 3, 20)];
        let text: Vec<String> = lines(View::Frequency, &players, 0)
            .iter()
            .map(|l| l.text())
            .collect();
        assert!(text[0].starts_with('0') && text[0].contains("12"));
        assert!(text[1].starts_with('3') && text[1].contains("20"));
    }

    #[test]
    fn names_are_cut_to_twelve_letters() {
        let players = vec![p("masterofpuppetz", 0, 1)];
        let t = lines(View::Names, &players, 0)[0].text();
        assert_eq!(t.trim_end(), "masterofpupp");
    }
}
