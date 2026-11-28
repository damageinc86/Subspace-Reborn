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

    /// Standard SubSpace (SVS) Warbird movement values, taken from the
    /// `conf/svs` files of gigamon-dev/subspaceserver (an ASSS port).
    /// The original ASSS `dist/conf/svs` gives all eight ships one identical
    /// template instead (rotation 200/230, thrust 15/17, speed 2010/3250);
    /// see `docs/DESIGN.md`. Real zone `.cfg` files replace these defaults.
    pub fn svs_warbird() -> Self {
        Self {
            initial_rotation: 210,
            maximum_rotation: 300,
            initial_thrust: 16,
            maximum_thrust: 19,
            initial_speed: 2010,
            maximum_speed: 3250,
            radius: 0,
        }
    }

    /// Standard SubSpace (SVS) Javelin; same source and caveat as [`Self::svs_warbird`].
    pub fn svs_javelin() -> Self {
        Self {
            initial_rotation: 200,
            maximum_rotation: 230,
            initial_thrust: 15,
            maximum_thrust: 17,
            initial_speed: 2200,
            maximum_speed: 3750,
            radius: 0,
        }
    }
}

impl Default for ShipSettings {
    fn default() -> Self {
        Self::svs_warbird()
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
    /// Standard SubSpace (SVS) arena settings (`Misc:BounceFactor=22` in both
    /// ASSS and its C# port).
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
