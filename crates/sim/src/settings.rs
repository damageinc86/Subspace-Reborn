//! Ship and arena settings, named after the classic `.cfg` keys.
//!
//! Only the settings needed for movement are here so far; the rest arrive
//! with the milestones that use them.

/// Per-ship settings (`[Warbird]`, `[Javelin]`, ... sections).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipSettings {
    /// `InitialRotation`: 400 = one full turn per second.
    pub initial_rotation: u16,
    /// `MaximumRotation`: upper limit reachable with prizes.
    pub maximum_rotation: u16,
    /// `InitialThrust`: velocity added per tick, in pixels per 10 s.
    pub initial_thrust: u16,
    /// `MaximumThrust`: upper limit reachable with prizes (also afterburner thrust).
    pub maximum_thrust: u16,
    /// `InitialSpeed`: top speed, in pixels per 10 s.
    pub initial_speed: u16,
    /// `MaximumSpeed`: upper limit reachable with prizes (also afterburner speed).
    pub maximum_speed: u16,
    /// `Radius`: ship radius in pixels. 0 means the original default of 14.
    pub radius: u16,
}

impl ShipSettings {
    /// Collision radius in pixels, applying the "0 means 14" rule.
    pub fn radius_pixels(&self) -> i64 {
        if self.radius == 0 {
            14
        } else {
            self.radius as i64
        }
    }

    /// Standard SubSpace (SVS) movement values for one ship, from a real
    /// SVS zone's `svs.cfg` (supplied by the owner, kept in
    /// `testdata/svs/svs.cfg`; a test checks this table against it).
    /// Zones load their own `.cfg` values instead of these.
    pub fn svs(kind: ShipKind) -> Self {
        // (InitialRotation, MaximumRotation, InitialThrust, MaximumThrust,
        //  InitialSpeed, MaximumSpeed)
        let (ir, mr, it, mt, is, ms) = match kind {
            ShipKind::Warbird => (210, 300, 16, 19, 2010, 3250),
            ShipKind::Javelin => (200, 230, 15, 17, 2200, 3750),
            ShipKind::Spider => (200, 230, 15, 17, 2010, 3250),
            ShipKind::Leviathan => (200, 230, 15, 17, 2010, 3250),
            ShipKind::Terrier => (200, 230, 15, 17, 2010, 3250),
            ShipKind::Weasel => (200, 230, 15, 17, 2010, 3250),
            ShipKind::Lancaster => (200, 230, 15, 17, 2010, 3250),
            ShipKind::Shark => (200, 280, 15, 19, 2010, 3250),
            // No original Nightwasp settings survive; it held the Spider's
            // slot in 1997, so it uses the Spider's values until the owner
            // sets its own.
            ShipKind::Nightwasp => (200, 230, 15, 17, 2010, 3250),
        };
        Self {
            initial_rotation: ir,
            maximum_rotation: mr,
            initial_thrust: it,
            maximum_thrust: mt,
            initial_speed: is,
            maximum_speed: ms,
            radius: 0,
        }
    }
}

/// The ships: the classic eight in the original order, then the Nightwasp,
/// a ship removed from early SubSpace that the owner is bringing back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipKind {
    Warbird,
    Javelin,
    Spider,
    Leviathan,
    Terrier,
    Weasel,
    Lancaster,
    Shark,
    Nightwasp,
}

impl ShipKind {
    /// All ships, in order (keys 1-9).
    pub const ALL: [ShipKind; 9] = [
        ShipKind::Warbird,
        ShipKind::Javelin,
        ShipKind::Spider,
        ShipKind::Leviathan,
        ShipKind::Terrier,
        ShipKind::Weasel,
        ShipKind::Lancaster,
        ShipKind::Shark,
        ShipKind::Nightwasp,
    ];

    /// The eight ships of classic SubSpace/Continuum settings files.
    pub const CLASSIC: [ShipKind; 8] = [
        ShipKind::Warbird,
        ShipKind::Javelin,
        ShipKind::Spider,
        ShipKind::Leviathan,
        ShipKind::Terrier,
        ShipKind::Weasel,
        ShipKind::Lancaster,
        ShipKind::Shark,
    ];

    /// The `.cfg` section name, e.g. `Warbird`.
    pub fn section_name(self) -> &'static str {
        match self {
            ShipKind::Warbird => "Warbird",
            ShipKind::Javelin => "Javelin",
            ShipKind::Spider => "Spider",
            ShipKind::Leviathan => "Leviathan",
            ShipKind::Terrier => "Terrier",
            ShipKind::Weasel => "Weasel",
            ShipKind::Lancaster => "Lancaster",
            ShipKind::Shark => "Shark",
            ShipKind::Nightwasp => "Nightwasp",
        }
    }
}

impl Default for ShipSettings {
    fn default() -> Self {
        Self::svs(ShipKind::Warbird)
    }
}

/// Arena-wide settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaSettings {
    /// `Misc:BounceFactor`: on hitting a wall, velocity is multiplied by
    /// `16 / BounceFactor` (16 = no speed lost; higher = less bouncy).
    /// 0 is treated as 16.
    pub bounce_factor: u16,
}

impl ArenaSettings {
    /// Standard SubSpace (SVS) arena settings (`Misc:BounceFactor=22`).
    pub fn svs() -> Self {
        Self { bounce_factor: 22 }
    }

    /// Bounce factor with the "0 means 16" rule applied.
    pub fn effective_bounce_factor(&self) -> i64 {
        if self.bounce_factor == 0 {
            16
        } else {
            self.bounce_factor as i64
        }
    }
}

impl Default for ArenaSettings {
    fn default() -> Self {
        Self::svs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal `.cfg` lookup for tests (the real importer comes later).
    fn cfg_lookup(cfg: &str, section: &str, key: &str) -> Option<u16> {
        let mut in_section = false;
        for line in cfg.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_section = line == format!("[{section}]");
            } else if in_section {
                if let Some((k, v)) = line.split_once('=') {
                    if k.trim() == key {
                        return Some(v.trim().parse().expect("number"));
                    }
                }
            }
        }
        None
    }

    fn cfg_value(cfg: &str, section: &str, key: &str) -> u16 {
        cfg_lookup(cfg, section, key).unwrap_or_else(|| panic!("{section}:{key} not found"))
    }

    const ORIGINAL_CD: [(&str, &str); 5] = [
        (
            "hello-dolly",
            include_str!("../../../testdata/original-cd/hello-dolly.cfg"),
        ),
        (
            "alpha-zone",
            include_str!("../../../testdata/original-cd/alpha-zone.cfg"),
        ),
        (
            "jolly-roger",
            include_str!("../../../testdata/original-cd/jolly-roger.cfg"),
        ),
        (
            "mafia",
            include_str!("../../../testdata/original-cd/mafia.cfg"),
        ),
        (
            "castle",
            include_str!("../../../testdata/original-cd/castle.cfg"),
        ),
    ];

    /// The 1990s CD-ROM server settings have the same ship movement as the
    /// later SVS file, for the 7 ships they define (no Shark, no Radius key;
    /// a missing Radius means 0, i.e. the default 14 pixels).
    #[test]
    fn original_cd_settings_have_svs_movement() {
        for (name, cfg) in ORIGINAL_CD {
            for kind in &ShipKind::CLASSIC[..7] {
                let sec = kind.section_name();
                let svs = ShipSettings::svs(*kind);
                let got = ShipSettings {
                    initial_rotation: cfg_value(cfg, sec, "InitialRotation"),
                    maximum_rotation: cfg_value(cfg, sec, "MaximumRotation"),
                    initial_thrust: cfg_value(cfg, sec, "InitialThrust"),
                    maximum_thrust: cfg_value(cfg, sec, "MaximumThrust"),
                    initial_speed: cfg_value(cfg, sec, "InitialSpeed"),
                    maximum_speed: cfg_value(cfg, sec, "MaximumSpeed"),
                    radius: cfg_lookup(cfg, sec, "Radius").unwrap_or(0),
                };
                assert_eq!(got, svs, "{name} [{sec}]");
            }
            assert!(cfg_lookup(cfg, "Shark", "InitialSpeed").is_none(), "{name}");
            assert_eq!(cfg_value(cfg, "Misc", "BounceFactor"), 22, "{name}");
        }
    }

    #[test]
    fn svs_defaults_match_real_svs_cfg() {
        let cfg = include_str!("../../../testdata/svs/svs.cfg");
        for kind in ShipKind::CLASSIC {
            let sec = kind.section_name();
            let expected = ShipSettings {
                initial_rotation: cfg_value(cfg, sec, "InitialRotation"),
                maximum_rotation: cfg_value(cfg, sec, "MaximumRotation"),
                initial_thrust: cfg_value(cfg, sec, "InitialThrust"),
                maximum_thrust: cfg_value(cfg, sec, "MaximumThrust"),
                initial_speed: cfg_value(cfg, sec, "InitialSpeed"),
                maximum_speed: cfg_value(cfg, sec, "MaximumSpeed"),
                radius: cfg_value(cfg, sec, "Radius"),
            };
            assert_eq!(ShipSettings::svs(kind), expected, "{sec}");
        }
        let bounce = cfg_value(cfg, "Misc", "BounceFactor");
        assert_eq!(ArenaSettings::svs().bounce_factor, bounce);
    }
}
