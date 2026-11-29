//! Ship and arena settings, named after the classic `.cfg` keys.
//!
//! Only the settings the simulation uses so far are here; the rest arrive
//! with the milestones that need them. Each field has the same 16-bit type
//! (signed or not) as in the original settings packet, as recorded by the
//! integer reference client `nullspace-rs` (`arena_settings.rs`).

use crate::cfg::Cfg;

/// The real SVS zone settings supplied by the owner. The built-in defaults
/// are read from this file.
pub const SVS_CFG: &str = include_str!("../../../testdata/svs/svs.cfg");

/// `SVS_CFG`, read once.
fn svs_cfg() -> &'static Cfg {
    static CFG: std::sync::OnceLock<Cfg> = std::sync::OnceLock::new();
    CFG.get_or_init(|| Cfg::parse(SVS_CFG))
}

/// Per-ship settings (`[Warbird]`, `[Javelin]`, ... sections).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipSettings {
    /// `InitialRotation`: 400 = one full turn per second.
    pub initial_rotation: u16,
    /// `MaximumRotation`: upper limit reachable with prizes.
    pub maximum_rotation: u16,
    /// `UpgradeRotation`: added per Rotation prize.
    pub upgrade_rotation: u16,
    /// `InitialThrust`: velocity added per tick, in pixels per 10 s.
    pub initial_thrust: u16,
    /// `MaximumThrust`: upper limit reachable with prizes, and the thrust
    /// used while the afterburner is on.
    pub maximum_thrust: u16,
    /// `UpgradeThrust`: added per Thruster prize.
    pub upgrade_thrust: u16,
    /// `InitialSpeed`: top speed, in pixels per 10 s.
    pub initial_speed: u16,
    /// `MaximumSpeed`: upper limit reachable with prizes, and the top speed
    /// while the afterburner is on.
    pub maximum_speed: u16,
    /// `UpgradeSpeed`: added per Top Speed prize.
    pub upgrade_speed: u16,
    /// `InitialEnergy`: energy at spawn (whole energy points).
    pub initial_energy: u16,
    /// `MaximumEnergy`: upper limit reachable with prizes.
    pub maximum_energy: u16,
    /// `UpgradeEnergy`: added per Energy prize.
    pub upgrade_energy: u16,
    /// `InitialRecharge`: energy regained per 10 s (= 1/1000 energy point
    /// per tick).
    pub initial_recharge: u16,
    /// `MaximumRecharge`: upper limit reachable with prizes.
    pub maximum_recharge: u16,
    /// `UpgradeRecharge`: added per Recharge prize.
    pub upgrade_recharge: u16,
    /// `AfterburnerEnergy`: energy used per 10 s while the afterburner is on
    /// (same unit as recharge).
    pub afterburner_energy: u16,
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

    /// Read one ship's section from a settings file. Missing keys are 0, as
    /// in the original. Returns `None` if the file has no section for the
    /// ship (e.g. 1990s files have no `[Shark]`).
    pub fn from_cfg(cfg: &Cfg, kind: ShipKind) -> Option<Self> {
        let s = kind.section_name();
        if !cfg.has_section(s) {
            return None;
        }
        let v = |key| cfg.u16(s, key);
        Some(Self {
            initial_rotation: v("InitialRotation"),
            maximum_rotation: v("MaximumRotation"),
            upgrade_rotation: v("UpgradeRotation"),
            initial_thrust: v("InitialThrust"),
            maximum_thrust: v("MaximumThrust"),
            upgrade_thrust: v("UpgradeThrust"),
            initial_speed: v("InitialSpeed"),
            maximum_speed: v("MaximumSpeed"),
            upgrade_speed: v("UpgradeSpeed"),
            initial_energy: v("InitialEnergy"),
            maximum_energy: v("MaximumEnergy"),
            upgrade_energy: v("UpgradeEnergy"),
            initial_recharge: v("InitialRecharge"),
            maximum_recharge: v("MaximumRecharge"),
            upgrade_recharge: v("UpgradeRecharge"),
            afterburner_energy: v("AfterburnerEnergy"),
            radius: v("Radius"),
        })
    }

    /// Standard SubSpace (SVS) values for one ship, read from the real SVS
    /// zone's `svs.cfg` (supplied by the owner, `testdata/svs/svs.cfg`).
    /// Zones load their own `.cfg` values instead of these.
    ///
    /// No original Nightwasp settings survive; it held the Spider's slot in
    /// 1997, so it uses the Spider's values until the owner sets its own.
    pub fn svs(kind: ShipKind) -> Self {
        let section = match kind {
            ShipKind::Nightwasp => ShipKind::Spider,
            k => k,
        };
        Self::from_cfg(svs_cfg(), section).expect("svs.cfg has all 8 ships")
    }

    /// Settings for every ship from one file; ships without a section (and
    /// the Nightwasp, unless the file has `[Nightwasp]`) use the Spider's
    /// section, then the SVS values.
    pub fn all_from_cfg(cfg: &Cfg) -> [ShipSettings; 9] {
        ShipKind::ALL.map(|kind| {
            ShipSettings::from_cfg(cfg, kind)
                .or_else(|| {
                    (kind == ShipKind::Nightwasp)
                        .then(|| ShipSettings::from_cfg(cfg, ShipKind::Spider))
                        .flatten()
                })
                .unwrap_or_else(|| ShipSettings::svs(kind))
        })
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

    /// Position in [`ShipKind::ALL`] (0 = Warbird).
    pub fn index(self) -> usize {
        ShipKind::ALL.iter().position(|&k| k == self).unwrap()
    }
}

impl Default for ShipSettings {
    fn default() -> Self {
        Self::svs(ShipKind::Warbird)
    }
}

/// One team's start area (`[Spawn]` `Team0-X`, `Team0-Y`, `Team0-Radius`;
/// teams 0-3). Coordinates are tiles; 0 means the map centre (512) and a
/// negative value counts from the right/bottom edge (`x + 1024`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnArea {
    pub x: i16,
    pub y: i16,
    pub radius: u16,
}

impl SpawnArea {
    /// Whether this entry is set at all (all three 0 = unused).
    pub fn is_set(&self) -> bool {
        self.x != 0 || self.y != 0 || self.radius != 0
    }
}

/// Arena-wide settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaSettings {
    /// `Misc:BounceFactor`: on hitting a wall, velocity is multiplied by
    /// `16 / BounceFactor` (16 = no speed lost; higher = less bouncy).
    /// 0 is treated as 16. Signed, as in the original: a negative value
    /// flips the direction on every bounce.
    pub bounce_factor: i16,
    /// `Kill:EnterDelay`: ticks after the death explosion before the ship
    /// comes back.
    pub enter_delay: i16,
    /// `Prize:EngineShutdownTime`: ticks the engines stay off after an
    /// Engine Shutdown prize (three times as long for the negative prize).
    pub engine_shutdown_time: i16,
    /// `Misc:WarpRadiusLimit`: largest random start area, in tiles.
    pub warp_radius_limit: i16,
    /// `Radar:RadarMode`: 0 normal, 1/3 half and half, 2/4 quarters. Teams
    /// start in their own half/quarter in modes 1-4.
    pub radar_mode: u8,
    /// `[Spawn]` start areas for up to four teams.
    pub spawns: [SpawnArea; 4],
}

impl ArenaSettings {
    /// Read the arena settings from a settings file (missing keys are 0).
    pub fn from_cfg(cfg: &Cfg) -> Self {
        let spawn = |t: u8| SpawnArea {
            x: cfg.i16("Spawn", &format!("Team{t}-X")),
            y: cfg.i16("Spawn", &format!("Team{t}-Y")),
            radius: cfg.u16("Spawn", &format!("Team{t}-Radius")),
        };
        Self {
            bounce_factor: cfg.i16("Misc", "BounceFactor"),
            enter_delay: cfg.i16("Kill", "EnterDelay"),
            engine_shutdown_time: cfg.i16("Prize", "EngineShutdownTime"),
            warp_radius_limit: cfg.i16("Misc", "WarpRadiusLimit"),
            radar_mode: cfg.u16("Radar", "RadarMode") as u8,
            spawns: [spawn(0), spawn(1), spawn(2), spawn(3)],
        }
    }

    /// Standard SubSpace (SVS) arena settings, read from `svs.cfg`
    /// (`BounceFactor=22`, `EnterDelay=200`, ...).
    pub fn svs() -> Self {
        Self::from_cfg(svs_cfg())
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
        for (name, text) in ORIGINAL_CD {
            let cfg = Cfg::parse(text);
            for kind in &ShipKind::CLASSIC[..7] {
                let got = ShipSettings::from_cfg(&cfg, *kind).unwrap();
                let svs = ShipSettings::svs(*kind);
                let movement = |s: &ShipSettings| {
                    (
                        s.initial_rotation,
                        s.maximum_rotation,
                        s.initial_thrust,
                        s.maximum_thrust,
                        s.initial_speed,
                        s.maximum_speed,
                    )
                };
                assert_eq!(movement(&got), movement(&svs), "{name} {kind:?}");
                assert_eq!(got.radius, 0, "{name} {kind:?}");
            }
            assert!(ShipSettings::from_cfg(&cfg, ShipKind::Shark).is_none());
            assert_eq!(ArenaSettings::from_cfg(&cfg).bounce_factor, 22, "{name}");
        }
    }

    /// The values used throughout the tests, checked against the file.
    #[test]
    fn svs_values() {
        let w = ShipSettings::svs(ShipKind::Warbird);
        assert_eq!(
            (w.initial_rotation, w.maximum_rotation, w.initial_thrust),
            (210, 300, 16)
        );
        assert_eq!(
            (w.maximum_thrust, w.initial_speed, w.maximum_speed),
            (19, 2010, 3250)
        );
        assert_eq!(
            (w.initial_energy, w.maximum_energy, w.upgrade_energy),
            (1000, 1700, 100)
        );
        assert_eq!((w.initial_recharge, w.maximum_recharge), (400, 1150));
        assert_eq!((w.upgrade_recharge, w.afterburner_energy), (166, 1200));
        assert_eq!(ShipSettings::svs(ShipKind::Spider).initial_recharge, 500);
        assert_eq!(ShipSettings::svs(ShipKind::Shark).maximum_energy, 1750);
        assert_eq!(
            ShipSettings::svs(ShipKind::Nightwasp),
            ShipSettings::svs(ShipKind::Spider)
        );
        let j = ShipSettings::svs(ShipKind::Javelin);
        assert_eq!((j.initial_speed, j.maximum_speed), (2200, 3750));

        let a = ArenaSettings::svs();
        assert_eq!((a.bounce_factor, a.enter_delay), (22, 200));
        assert_eq!((a.engine_shutdown_time, a.warp_radius_limit), (700, 1024));
        assert_eq!((a.radar_mode, a.spawns), (0, [SpawnArea::default(); 4]));
    }

    #[test]
    fn nightwasp_uses_spider_section_unless_it_has_its_own() {
        let cfg = Cfg::parse("[Spider]\nInitialSpeed=111\n");
        let all = ShipSettings::all_from_cfg(&cfg);
        assert_eq!(all[ShipKind::Nightwasp.index()].initial_speed, 111);
        assert_eq!(
            all[ShipKind::Warbird.index()],
            ShipSettings::svs(ShipKind::Warbird)
        );
        let cfg = Cfg::parse("[Spider]\nInitialSpeed=111\n[Nightwasp]\nInitialSpeed=222\n");
        assert_eq!(ShipSettings::all_from_cfg(&cfg)[8].initial_speed, 222);
    }
}
