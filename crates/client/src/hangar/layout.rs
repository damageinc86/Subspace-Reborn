//! The hangar's layout file (`layout.txt`): the picture's size, the deck
//! outline the ship flies inside, the parking spots and the stations, all
//! in the picture's own pixels. A `hangar` folder next to the program may
//! hold the owner's own `layout.txt` (with a repainted picture).
//!
//! ```text
//! size 1920 1080
//! deck 512,402 1350,402 1350,1018 512,1018     # the flyable floor
//! spot 0 620 560 10 1        # ship, centre x y, facing 0-39, scale
//! station "Engineering" 450 180 250 340 580 540   # area x y w h, sign x y
//! ```

/// Everything in the layout file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The picture's size in its own pixels.
    pub size: (i32, i32),
    /// The flyable floor's outline (a polygon, picture pixels).
    pub deck: Vec<(i32, i32)>,
    pub spots: Vec<Spot>,
    pub stations: Vec<Station>,
}

/// A parking spot: a ship's centre and facing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// Index in `ShipKind::ALL` (0 Warbird ... 8 Nightwasp).
    pub ship: usize,
    pub x: i32,
    pub y: i32,
    /// Facing, 0-39 (0 = up the picture, clockwise).
    pub frame: u32,
    pub scale: u32,
}

/// A station: its name, the area the mouse finds it in, and where its
/// label sits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub name: String,
    pub area: (i32, i32, i32, i32),
    pub sign: (i32, i32),
}

/// Read a layout file; the first bad line is reported.
pub fn parse(text: &str) -> Result<Layout, String> {
    let mut l = Layout {
        size: (1920, 1080),
        ..Default::default()
    };
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = |what: &str| format!("layout line {}: {what}: {raw}", n + 1);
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
        let point = |w: &str| -> Result<(i32, i32), String> {
            let (x, y) = w.split_once(',').ok_or_else(|| err("expected x,y"))?;
            Ok((
                x.parse().map_err(|_| err("bad x"))?,
                y.parse().map_err(|_| err("bad y"))?,
            ))
        };
        match words.first().copied() {
            Some("size") => l.size = (num(1)?.max(1), num(2)?.max(1)),
            Some("deck") => {
                l.deck = words[1..]
                    .iter()
                    .map(|w| point(w))
                    .collect::<Result<_, _>>()?;
                if l.deck.len() < 3 {
                    return Err(err("the deck needs at least 3 points"));
                }
            }
            Some("spot") => {
                let frame = num(4)?;
                if !(0..40).contains(&frame) {
                    return Err(err("facing must be 0-39"));
                }
                l.spots.push(Spot {
                    ship: num(1)?.clamp(0, 8) as usize,
                    x: num(2)?,
                    y: num(3)?,
                    frame: frame as u32,
                    scale: num(5).unwrap_or(1).clamp(1, 4) as u32,
                })
            }
            Some("station") => l.stations.push(Station {
                name: name.ok_or_else(|| err("station needs a \"name\""))?,
                area: (num(1)?, num(2)?, num(3)?, num(4)?),
                sign: (num(5)?, num(6)?),
            }),
            _ => return Err(err("unknown item")),
        }
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
# comment
size 1920 1080
deck 512,402 1350,402 1350,1018 512,1018
spot 0 620 560 10 1
spot 8 930 945 0 1
station "Engineering" 450 180 250 340 580 540
"#;

    #[test]
    fn parses_each_kind() {
        let l = parse(SAMPLE).unwrap();
        assert_eq!(l.size, (1920, 1080));
        assert_eq!(
            l.deck,
            vec![(512, 402), (1350, 402), (1350, 1018), (512, 1018)]
        );
        assert_eq!(
            l.spots[0],
            Spot {
                ship: 0,
                x: 620,
                y: 560,
                frame: 10,
                scale: 1
            }
        );
        assert_eq!(l.spots[1].ship, 8);
        assert_eq!(l.stations[0].name, "Engineering");
        assert_eq!(l.stations[0].area, (450, 180, 250, 340));
        assert_eq!(l.stations[0].sign, (580, 540));
    }

    #[test]
    fn rejects_unknown_word() {
        assert!(parse("runway 1,2").unwrap_err().contains("line 1"));
        assert!(parse("deck 1,2 3,4").unwrap_err().contains("at least 3"));
        assert!(parse("spot 0 1 2 50 1").unwrap_err().contains("facing"));
    }

    #[test]
    fn built_in_layout_has_every_ship_and_four_stations() {
        let l = parse(include_str!("../../../../assets/hangar/layout.txt")).unwrap();
        let mut ships: Vec<usize> = l.spots.iter().map(|s| s.ship).collect();
        ships.sort();
        assert_eq!(ships, (0..9).collect::<Vec<_>>());
        let names: Vec<&str> = l.stations.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Engineering",
                "Archives & Records",
                "Storage Depot",
                "Deployment"
            ]
        );
        assert!(l.deck.len() >= 3);
    }
}
