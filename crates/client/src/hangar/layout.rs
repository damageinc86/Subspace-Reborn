//! `assets/hangar/layout.txt`: where everything in the hangar picture sits,
//! in picture pixels (640 x 360), so it can be moved without code changes.
//!
//! One item per line, `#` starts a comment:
//! - `spot <ship> <x> <y> <frame> <scale>`: ship index in `ShipKind::ALL`,
//!   the ship's centre, its roll frame, scale 1 or 2
//! - `station "<name>" <x> <y> <w> <h> <sign_x> <sign_y>`
//! - `anim <sheet.png> <fw> <fh> <frames> <ticks> <x,y> [<x,y> ...]`
//! - `pad <x> <y> <scale>`: where the picked ship stands
//! - `door <x> <y>`
//! - `runway <x,y> <x,y> ...`: from the doors to the parking row

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub spots: Vec<Spot>,
    pub stations: Vec<Station>,
    pub anims: Vec<Anim>,
    pub door: (i32, i32),
    pub runway: Vec<(i32, i32)>,
    /// Where the picked ship stands, and its scale.
    pub pad: Option<(i32, i32, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub ship: usize,
    pub x: i32,
    pub y: i32,
    pub frame: u32,
    pub scale: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub name: String,
    pub area: (i32, i32, i32, i32),
    pub sign: (i32, i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anim {
    pub sheet: String,
    pub frame_w: u32,
    pub frame_h: u32,
    pub frames: u32,
    pub ticks_per_frame: u32,
    pub path: Vec<(i32, i32)>,
}

/// Read a layout file.
pub fn parse(text: &str) -> Result<Layout, String> {
    let mut l = Layout::default();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = |what: &str| format!("layout line {}: {what}: {raw}", n + 1);
        // A quoted name may hold spaces: take it out first.
        let (name, rest) = match (line.find('"'), line.rfind('"')) {
            (Some(a), Some(b)) if b > a => (
                Some(line[a + 1..b].to_owned()),
                format!("{} {}", &line[..a], &line[b + 1..]),
            ),
            _ => (None, line.to_owned()),
        };
        let words: Vec<&str> = rest.split_whitespace().collect();
        let num = |i: usize| -> Result<i32, String> {
            words
                .get(i)
                .and_then(|w| w.parse().ok())
                .ok_or_else(|| err("expected a number"))
        };
        let size = |i: usize| -> Result<u32, String> {
            let n = num(i)?;
            if n > 0 {
                Ok(n as u32)
            } else {
                Err(err("sizes and counts must be 1 or more"))
            }
        };
        let point = |w: &str| -> Result<(i32, i32), String> {
            let (x, y) = w.split_once(',').ok_or_else(|| err("expected x,y"))?;
            Ok((
                x.parse().map_err(|_| err("bad x"))?,
                y.parse().map_err(|_| err("bad y"))?,
            ))
        };
        match words.first().copied() {
            Some("spot") => l.spots.push(Spot {
                ship: num(1)? as usize,
                x: num(2)?,
                y: num(3)?,
                frame: num(4)? as u32,
                scale: size(5)?.min(4),
            }),
            Some("station") => l.stations.push(Station {
                name: name.ok_or_else(|| err("station needs a \"name\""))?,
                area: (num(1)?, num(2)?, num(3)?, num(4)?),
                sign: (num(5)?, num(6)?),
            }),
            Some("anim") => l.anims.push(Anim {
                sheet: words
                    .get(1)
                    .ok_or_else(|| err("anim needs a sheet"))?
                    .to_string(),
                frame_w: size(2)?,
                frame_h: size(3)?,
                frames: size(4)?,
                ticks_per_frame: size(5)?,
                path: words[6..]
                    .iter()
                    .map(|w| point(w))
                    .collect::<Result<_, _>>()?,
            }),
            Some("door") => l.door = (num(1)?, num(2)?),
            Some("pad") => l.pad = Some((num(1)?, num(2)?, size(3)?.min(4))),
            Some("runway") => {
                l.runway = words[1..]
                    .iter()
                    .map(|w| point(w))
                    .collect::<Result<_, _>>()?
            }
            _ => return Err(err("unknown item")),
        }
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
# a comment
spot 3 100 200 57 2
station "Map Making" 10 20 30 40 15 18
anim sparks.png 8 8 4 5 100,100 120,100
door 320 90
runway 320,90 320,300
pad 365 238 2
"#;

    #[test]
    fn parses_each_kind() {
        let l = parse(SAMPLE).unwrap();
        assert_eq!(
            l.spots,
            vec![Spot {
                ship: 3,
                x: 100,
                y: 200,
                frame: 57,
                scale: 2
            }]
        );
        assert_eq!(l.stations[0].name, "Map Making");
        assert_eq!(l.stations[0].area, (10, 20, 30, 40));
        assert_eq!(l.stations[0].sign, (15, 18));
        let a = &l.anims[0];
        assert_eq!(
            (
                a.sheet.as_str(),
                a.frame_w,
                a.frame_h,
                a.frames,
                a.ticks_per_frame
            ),
            ("sparks.png", 8, 8, 4, 5)
        );
        assert_eq!(a.path, vec![(100, 100), (120, 100)]);
        assert_eq!(l.door, (320, 90));
        assert_eq!(l.runway, vec![(320, 90), (320, 300)]);
        assert_eq!(l.pad, Some((365, 238, 2)));
    }

    #[test]
    fn rejects_unknown_word() {
        let e = parse("door 1 2\nbanana 3\n").unwrap_err();
        assert!(e.contains("line 2"), "{e}");
    }

    #[test]
    fn rejects_sizes_that_are_not_positive() {
        assert!(parse("anim a.png 0 8 2 5 1,1").is_err());
        assert!(parse("anim a.png 8 -3 2 5 1,1").is_err());
        assert!(parse("anim a.png 8 8 0 5 1,1").is_err());
        assert!(parse("spot 0 1 1 0 0").is_err());
    }

    #[test]
    fn built_in_stations_do_not_cover_ships() {
        let l = parse(include_str!("../../../../assets/hangar/layout.txt")).unwrap();
        for st in &l.stations {
            let (x, y, w, h) = st.area;
            for sp in &l.spots {
                let half = 18 * sp.scale as i32;
                let apart = x + w <= sp.x - half
                    || x >= sp.x + half
                    || y + h <= sp.y - half
                    || y >= sp.y + half;
                assert!(apart, "{} covers ship {}", st.name, sp.ship);
            }
        }
    }

    #[test]
    fn built_in_layout_is_complete() {
        let l = parse(include_str!("../../../../assets/hangar/layout.txt")).unwrap();
        let mut ships: Vec<usize> = l.spots.iter().map(|s| s.ship).collect();
        ships.sort();
        assert_eq!(ships, (0..9).collect::<Vec<_>>());
        let names: Vec<&str> = l.stations.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Workshop",
                "Map Making",
                "Engineering",
                "Archive & Records",
                "Storage Depot",
                "Deployment"
            ]
        );
        assert!(l.runway.len() >= 2);
        assert!(l.pad.is_some(), "the built-in hangar has a pad");
    }
}
