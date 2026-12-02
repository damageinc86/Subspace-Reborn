//! The library of building blocks zones are made of (owner, 2026-12-02):
//! maps, ship settings, game modes and zone crates. Built-in pieces are
//! compiled in; files next to the program add to them or replace them by
//! name:
//! - `library/maps/NAME.lvl`
//! - `library/ships/NAME.conf`
//! - `library/modes/NAME.mode`
//! - `crates/NAME.crate` (the zone crates, including saved lineups)
//!
//! Bot sets stay in `bots/` (see `bot_files`).

use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub maps: BTreeMap<String, Vec<u8>>,
    pub ships: BTreeMap<String, String>,
    pub modes: BTreeMap<String, String>,
    /// File name (without `.crate`) -> crate text.
    pub crates: BTreeMap<String, String>,
}

impl Library {
    /// The pieces that come with the game.
    pub fn builtin() -> Library {
        let mut l = Library::default();
        l.maps.insert(
            "svs".into(),
            include_bytes!("../../../assets/maps/svs.lvl").to_vec(),
        );
        l.maps.insert(
            "trench".into(),
            include_bytes!("../../../assets/maps/trench.lvl").to_vec(),
        );
        l.ships.insert(
            "svs".into(),
            include_str!("../../../assets/ships/svs.conf").into(),
        );
        l.ships.insert(
            "trench".into(),
            include_str!("../../../assets/ships/trench.conf").into(),
        );
        l.modes.insert(
            "none".into(),
            include_str!("../../../assets/modes/none.mode").into(),
        );
        l.modes.insert(
            "trench-turf".into(),
            include_str!("../../../assets/modes/trench-turf.mode").into(),
        );
        l.crates.insert(
            "svs".into(),
            include_str!("../../../assets/crates/svs.crate").into(),
        );
        l.crates.insert(
            "trench".into(),
            include_str!("../../../assets/crates/trench.crate").into(),
        );
        l
    }

    /// Built-ins plus the files next to the program (messages for files
    /// that can't be read).
    pub fn load() -> (Library, Vec<String>) {
        Library::load_from(&crate::bot_files::program_dir())
    }

    /// Built-ins plus the files under `dir`. The first time, a saved
    /// lineup in the old `zones/local-svs.txt` moves into the SVS crate.
    pub fn load_from(dir: &Path) -> (Library, Vec<String>) {
        let mut l = Library::builtin();
        let mut msgs = Vec::new();
        let mut each = |sub: &str, ext: &str, f: &mut dyn FnMut(String, Vec<u8>)| {
            let Ok(rd) = std::fs::read_dir(dir.join(sub)) else {
                return;
            };
            let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            files.sort();
            for p in files {
                if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext)) {
                    continue;
                }
                let name = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                match std::fs::read(&p) {
                    Ok(bytes) => f(name, bytes),
                    Err(e) => msgs.push(format!("{}: can't be read ({e})", p.display())),
                }
            }
        };
        let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
        each("library/maps", "lvl", &mut |n, b| {
            l.maps.insert(n, b);
        });
        each("library/ships", "conf", &mut |n, b| {
            l.ships.insert(n, text(b));
        });
        each("library/modes", "mode", &mut |n, b| {
            l.modes.insert(n, text(b));
        });
        each("crates", "crate", &mut |n, b| {
            l.crates.insert(n, text(b));
        });
        // The old zone file (before crates): its lineup goes into the SVS
        // crate once, saved as crates/svs.crate.
        let old = dir.join("zones").join("local-svs.txt");
        let new = dir.join("crates").join("svs.crate");
        if !new.exists() {
            if let Ok(lineup) = std::fs::read_to_string(&old) {
                if let Ok(mut c) = crate::zonecrate::parse(&l.crates["svs"]) {
                    c.lineup = Some(lineup.trim_start_matches('\u{feff}').to_owned());
                    let text = crate::zonecrate::write(&c);
                    let _ = std::fs::create_dir_all(dir.join("crates"));
                    match std::fs::write(&new, &text) {
                        Ok(()) => {
                            msgs.push("Your SVS zone's bots moved into crates/svs.crate.".into())
                        }
                        Err(e) => msgs.push(format!("Can't save crates/svs.crate: {e}")),
                    }
                    l.crates.insert("svs".into(), text);
                }
            }
        }
        (l, msgs)
    }

    /// A game mode by name.
    pub fn mode(&self, name: &str) -> Result<modes::Mode, String> {
        let text = self
            .modes
            .get(name)
            .ok_or_else(|| format!("game mode \"{name}\" is missing"))?;
        modes::parse(text).map_err(|e| format!("game mode \"{name}\": {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ssr-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn builtin_library_has_svs_and_trench() {
        let l = Library::builtin();
        for k in ["svs", "trench"] {
            assert!(
                l.maps.contains_key(k) && l.ships.contains_key(k) && l.crates.contains_key(k),
                "{k}"
            );
        }
        assert!(l.mode("none").is_ok() && l.mode("trench-turf").is_ok());
    }

    #[test]
    fn files_next_to_the_program_add_and_replace() {
        let d = temp_dir("add");
        std::fs::create_dir_all(d.join("library/modes")).unwrap();
        std::fs::write(
            d.join("library/modes/Quick.mode"),
            "kind = turf\nhold time = 20\n",
        )
        .unwrap();
        std::fs::create_dir_all(d.join("crates")).unwrap();
        std::fs::write(
            d.join("crates/mine.crate"),
            "name = Mine\nmap = trench\nships = svs\nmode = quick\n",
        )
        .unwrap();
        let (l, msgs) = Library::load_from(&d);
        assert!(msgs.is_empty(), "{msgs:?}");
        assert!(l.mode("quick").is_ok(), "names are lower-cased");
        assert!(l.crates.contains_key("mine") && l.crates.contains_key("trench"));
    }

    #[test]
    fn old_svs_zone_file_is_migrated() {
        let d = temp_dir("migrate");
        std::fs::create_dir_all(d.join("zones")).unwrap();
        let old = "Teams=own\nDeploy=on\nBot=Ghost, Warbird, 0, Normal, Duelist\nAdmin=Pal\n";
        std::fs::write(d.join("zones/local-svs.txt"), old).unwrap();
        let (l, msgs) = Library::load_from(&d);
        assert!(msgs.iter().any(|m| m.contains("svs.crate")), "{msgs:?}");
        let c = crate::zonecrate::parse(&l.crates["svs"]).unwrap();
        assert_eq!(c.name, "Local test zone (SVS)");
        assert_eq!(c.lineup.as_deref(), Some(old));
        assert!(d.join("crates/svs.crate").exists());
        // Only once: a second start leaves the crate alone.
        std::fs::write(d.join("zones/local-svs.txt"), "Teams=one\n").unwrap();
        let (l, _) = Library::load_from(&d);
        let c = crate::zonecrate::parse(&l.crates["svs"]).unwrap();
        assert_eq!(c.lineup.as_deref(), Some(old));
    }
}
