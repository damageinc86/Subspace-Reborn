//! How good a bot is: it changes how a bot reacts, never what the physics
//! allows.

/// A bot's skill level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skill {
    Easy,
    #[default]
    Normal,
    Hard,
}
