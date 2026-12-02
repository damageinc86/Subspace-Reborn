//! Reader for classic `.cfg` / `.conf` settings files.
//!
//! The format is plain INI: `[Section]` lines, then `Key=Value` lines.
//! Section and key names are matched without regard to case (as the
//! original server and ASSS do). Lines starting with `;` or `#` are
//! comments. When a key appears twice, the first one wins.
//!
//! Numbers follow the original rules: a missing key means 0, and every
//! value is stored as a 16-bit number, so out-of-range values wrap
//! (`BombThrust=64536` and `BombThrust=-1000` are the same setting).

use std::collections::HashMap;

/// A parsed settings file.
#[derive(Clone, Debug, Default)]
pub struct Cfg {
    /// Lower-cased "section:key" -> raw value text.
    values: HashMap<String, String>,
    /// Lower-cased section names present in the file.
    sections: Vec<String>,
}

impl Cfg {
    /// Parse settings text. Never fails: lines that are not understood are
    /// skipped.
    pub fn parse(text: &str) -> Self {
        let mut cfg = Cfg::default();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[') {
                section = rest.trim_end_matches(']').trim().to_ascii_lowercase();
                if !cfg.sections.contains(&section) {
                    cfg.sections.push(section.clone());
                }
            } else if let Some((k, v)) = line.split_once('=') {
                let key = format!("{section}:{}", k.trim().to_ascii_lowercase());
                cfg.values
                    .entry(key)
                    .or_insert_with(|| v.trim().to_string());
            }
        }
        cfg
    }

    /// Whether the file has a `[section]`.
    pub fn has_section(&self, section: &str) -> bool {
        self.sections.contains(&section.to_ascii_lowercase())
    }

    /// Change (or add) a value, as `?set Section:Key:Value` does.
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let section = section.trim().to_ascii_lowercase();
        if !self.sections.contains(&section) {
            self.sections.push(section.clone());
        }
        let key = format!("{section}:{}", key.trim().to_ascii_lowercase());
        self.values.insert(key, value.trim().to_string());
    }

    /// The raw text of a value.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.values
            .get(&format!("{section}:{key}").to_ascii_lowercase())
            .map(String::as_str)
    }

    /// A whole number, if the key exists and starts with one (anything after
    /// the number, such as a trailing comment, is ignored).
    pub fn number(&self, section: &str, key: &str) -> Option<i64> {
        let v = self.get(section, key)?;
        let end = v
            .char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+'))))
            .map_or(v.len(), |(i, _)| i);
        v[..end].parse().ok()
    }

    /// A setting read as an unsigned 16-bit number (missing = 0).
    pub fn u16(&self, section: &str, key: &str) -> u16 {
        self.number(section, key).unwrap_or(0) as u16
    }

    /// A setting read as a signed 16-bit number (missing = 0).
    pub fn i16(&self, section: &str, key: &str) -> i16 {
        self.number(section, key).unwrap_or(0) as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_changes_or_adds_a_value() {
        let mut c = Cfg::parse("[Misc]\nBounceFactor=22\n");
        c.set("misc", "BOUNCEFACTOR", "20");
        assert_eq!(c.number("Misc", "BounceFactor"), Some(20));
        c.set("New", "Thing", " 5 ");
        assert_eq!(c.get("new", "thing"), Some("5"));
        assert!(c.has_section("New"));
    }

    #[test]
    fn parses_sections_keys_and_16_bit_values() {
        let c = Cfg::parse(
            "; comment\n[Warbird]\nInitialSpeed = 2010\nBombThrust=64536\n\
             [bomb]\nBombThrust=-1000\nSpeed=12 ; trailing\nInitialSpeed=1\n",
        );
        assert!(c.has_section("WARBIRD") && c.has_section("Bomb"));
        assert!(!c.has_section("Javelin"));
        assert_eq!(c.u16("warbird", "initialspeed"), 2010);
        assert_eq!(c.i16("Warbird", "BombThrust"), -1000);
        assert_eq!(c.i16("Bomb", "BombThrust"), -1000);
        assert_eq!(c.u16("Bomb", "BombThrust"), 64536);
        assert_eq!(c.u16("Bomb", "Speed"), 12);
        assert_eq!(c.u16("Javelin", "InitialSpeed"), 0); // missing = 0
        assert_eq!(c.number("Javelin", "InitialSpeed"), None);
    }

    #[test]
    fn first_value_wins() {
        let c = Cfg::parse("[A]\nX=1\nX=2\n[A]\nX=3\n");
        assert_eq!(c.u16("A", "X"), 1);
    }
}
