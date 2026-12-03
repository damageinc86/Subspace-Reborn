//! Picture packs: the pictures a game mode shows on the screen (the round
//! timer, chevrons, VICTORY/DEFEAT, ...), like the screen objects of a
//! Continuum `.lvz` file, in a readable list (`pack.txt`) next to the
//! picture files.

/// What a picture's position is measured from (the `.lvz` screen
/// references, in the `.lvz` letter order: none, C, B, S, G, F, E, T, R,
/// O, W, V).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The top-left corner of the screen.
    TopLeft,
    /// The centre of the screen.
    Centre,
    /// The bottom-right corner.
    BottomRight,
    /// The stats box.
    Stats,
    /// The top of the specials (item counts).
    SpecialsTop,
    /// The bottom of the specials.
    SpecialsBottom,
    /// Just below the energy bar.
    Energy,
    /// The top-left of the chat.
    Chat,
    /// The top-left of the radar.
    Radar,
    /// The top-left of the radar text.
    RadarText,
    /// The top of the weapon indicators.
    Weapons,
    /// The bottom of the weapon indicators.
    WeaponsBottom,
}

impl Anchor {
    /// In `.lvz` order (index = the `.lvz` reference number).
    pub const ALL: [Anchor; 12] = [
        Anchor::TopLeft,
        Anchor::Centre,
        Anchor::BottomRight,
        Anchor::Stats,
        Anchor::SpecialsTop,
        Anchor::SpecialsBottom,
        Anchor::Energy,
        Anchor::Chat,
        Anchor::Radar,
        Anchor::RadarText,
        Anchor::Weapons,
        Anchor::WeaponsBottom,
    ];

    /// The word used in `pack.txt`.
    pub fn name(self) -> &'static str {
        match self {
            Anchor::TopLeft => "topleft",
            Anchor::Centre => "centre",
            Anchor::BottomRight => "bottomright",
            Anchor::Stats => "stats",
            Anchor::SpecialsTop => "specials",
            Anchor::SpecialsBottom => "specialsbottom",
            Anchor::Energy => "energy",
            Anchor::Chat => "chat",
            Anchor::Radar => "radar",
            Anchor::RadarText => "radartext",
            Anchor::Weapons => "weapons",
            Anchor::WeaponsBottom => "weaponsbottom",
        }
    }

    fn from_name(s: &str) -> Option<Anchor> {
        let s = s.to_ascii_lowercase();
        let s = if s == "center" {
            "centre".to_owned()
        } else {
            s
        };
        Anchor::ALL.into_iter().find(|a| a.name() == s)
    }
}

/// One picture on the screen, switched on and off by its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenObject {
    /// The number the game mode switches (as in the `.lvz`).
    pub id: u16,
    /// The picture file in the pack.
    pub picture: String,
    pub x_anchor: Anchor,
    /// Pixels from the anchor.
    pub x: i16,
    pub y_anchor: Anchor,
    pub y: i16,
    /// The picture is an animation of `frames_x` by `frames_y` frames.
    pub frames_x: u16,
    pub frames_y: u16,
    /// One run through all frames, in 1/100 s.
    pub frame_time: u16,
    /// Drawing layer (the `.lvz` layer number).
    pub layer: u8,
    /// Turns itself off after this many 1/10 s; 0 = stays until switched off.
    pub show_time: u16,
}

/// A picture pack: its screen pictures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pack {
    pub objects: Vec<ScreenObject>,
}

impl Pack {
    /// The picture files used, each once, in order.
    pub fn pictures(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for o in &self.objects {
            if !out.contains(&o.picture.as_str()) {
                out.push(&o.picture);
            }
        }
        out
    }
}

const HEADER: &str = "; Picture pack: one screen picture per line.
; id picture x_from x y_from y frames_across frames_down frame_time layer show_time
; (from: topleft centre bottomright stats specials specialsbottom energy chat
; radar radartext weapons weaponsbottom; times: frame_time 1/100 s for all
; frames, show_time 1/10 s, 0 = until switched off)
";

/// The pack as `pack.txt` text.
pub fn write_pack(p: &Pack) -> String {
    let mut s = HEADER.to_owned();
    for o in &p.objects {
        s.push_str(&format!(
            "{} {} {} {} {} {} {} {} {} {} {}\n",
            o.id,
            o.picture,
            o.x_anchor.name(),
            o.x,
            o.y_anchor.name(),
            o.y,
            o.frames_x,
            o.frames_y,
            o.frame_time,
            o.layer,
            o.show_time
        ));
    }
    s
}

/// Read `pack.txt` text; `;` starts a comment. Errors name the line.
pub fn parse_pack(text: &str) -> Result<Pack, String> {
    let mut objects = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let err = |m: String| format!("line {}: {m}", n + 1);
        let v: Vec<&str> = line.split_whitespace().collect();
        if v.len() != 11 {
            return Err(err("expected 11 values".into()));
        }
        let anchor =
            |s: &str| Anchor::from_name(s).ok_or_else(|| err(format!("unknown anchor \"{s}\"")));
        fn num<T: std::str::FromStr>(s: &str, what: &str) -> Result<T, String> {
            s.parse()
                .map_err(|_| format!("{what} \"{s}\" is not a valid number"))
        }
        let obj = (|| -> Result<ScreenObject, String> {
            Ok(ScreenObject {
                id: num(v[0], "id")?,
                picture: v[1].to_owned(),
                x_anchor: anchor(v[2])?,
                x: num(v[3], "x").map_err(err)?,
                y_anchor: anchor(v[4])?,
                y: num(v[5], "y").map_err(err)?,
                frames_x: num::<u16>(v[6], "frames_across").map_err(err)?.max(1),
                frames_y: num::<u16>(v[7], "frames_down").map_err(err)?.max(1),
                frame_time: num(v[8], "frame_time").map_err(err)?,
                layer: num(v[9], "layer").map_err(err)?,
                show_time: num(v[10], "show_time").map_err(err)?,
            })
        })();
        let obj = obj.map_err(|e| if e.starts_with("line ") { e } else { err(e) })?;
        objects.push(obj);
    }
    Ok(Pack { objects })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> Pack {
        Pack {
            objects: vec![
                ScreenObject {
                    id: 10000,
                    picture: "0w.png".into(),
                    x_anchor: Anchor::Centre,
                    x: -68,
                    y_anchor: Anchor::Energy,
                    y: 4,
                    frames_x: 1,
                    frames_y: 1,
                    frame_time: 100,
                    layer: 5,
                    show_time: 0,
                },
                ScreenObject {
                    id: 10500,
                    picture: "victory_new.png".into(),
                    x_anchor: Anchor::Centre,
                    x: -96,
                    y_anchor: Anchor::Energy,
                    y: 4,
                    frames_x: 1,
                    frames_y: 1,
                    frame_time: 100,
                    layer: 5,
                    show_time: 50,
                },
            ],
        }
    }

    #[test]
    fn pack_round_trips() {
        let p = two();
        let text = write_pack(&p);
        assert!(
            text.contains("10000 0w.png centre -68 energy 4 1 1 100 5 0"),
            "{text}"
        );
        assert_eq!(parse_pack(&text), Ok(p.clone()));
        assert_eq!(p.pictures(), ["0w.png", "victory_new.png"]);
    }

    #[test]
    fn pack_errors_name_the_line() {
        assert_eq!(
            parse_pack("10000 0w.png middle 0 energy 4 1 1 100 5 0"),
            Err("line 1: unknown anchor \"middle\"".into())
        );
        assert_eq!(
            parse_pack("; c\n10000 0w.png centre 0 energy 4 1 1 100 5"),
            Err("line 2: expected 11 values".into())
        );
    }
}
