//! Turning a bot's wishes ("face there", "go there", "fire") into the
//! keys a player would press.

/// One-shot keys and toggles a bot wants pressed this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    pub repel: bool,
    pub burst: bool,
    pub warp: bool,
    pub portal: bool,
    pub multifire: bool,
    pub antiwarp: bool,
}

/// What a bot's tree wants this tick. The default does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    /// Facing to turn to (rotation units).
    pub face: Option<i64>,
    /// Point to fly toward (position units).
    pub move_to: Option<(i64, i64)>,
    /// Fly away from `move_to` instead (backward thrust).
    pub away: bool,
    pub afterburner: bool,
    pub fire_bullet: bool,
    pub fire_bomb: bool,
    pub press: Press,
}
