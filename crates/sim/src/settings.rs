//! Ship and arena settings, named after the classic `.cfg` keys.
//!
//! Only the settings needed for movement are here so far; the rest arrive
//! with the milestones that use them.

/// Per-ship settings (`[Warbird]`, `[Javelin]`, ... sections).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipSettings {
    /// `InitialRotation`: 400 = one full turn per second.
    pub initial_rotation: u32,
    /// `MaximumRotation`: upper limit reachable with prizes.
    pub maximum_rotation: u32,
    /// `InitialThrust`: velocity added per tick, in pixels per 10 s.
    pub initial_thrust: u32,
    /// `MaximumThrust`: upper limit reachable with prizes (also afterburner thrust).
    pub maximum_thrust: u32,
    /// `InitialSpeed`: top speed, in pixels per 10 s.
    pub initial_speed: u32,
    /// `MaximumSpeed`: upper limit reachable with prizes (also afterburner speed).
    pub maximum_speed: u32,
    /// `Radius`: ship radius in pixels. 0 means the original default of 14.
    pub radius: u32,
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
}

impl Default for ShipSettings {
    /// Placeholder values for testing only. Real zones load their own
    /// settings; replace these once the owner supplies reference `.cfg`s.
    fn default() -> Self {
        Self {
            initial_rotation: 200,
            maximum_rotation: 300,
            initial_thrust: 16,
            maximum_thrust: 20,
            initial_speed: 2000,
            maximum_speed: 4000,
            radius: 0,
        }
    }
}

/// Arena-wide settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaSettings {
    /// `Misc:BounceFactor`: on hitting a wall, velocity is multiplied by
    /// `16 / BounceFactor` (16 = no speed lost; higher = less bouncy).
    pub bounce_factor: u32,
}

impl Default for ArenaSettings {
    fn default() -> Self {
        Self { bounce_factor: 16 }
    }
}
