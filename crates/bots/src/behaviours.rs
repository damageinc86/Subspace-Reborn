//! The built-in behaviours (filled in by the behaviours task).

use crate::tree::{seq, Node};

/// A built-in behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behaviour {
    PubFighter,
    Duelist,
    Turret,
}

impl Behaviour {
    /// The behaviour's tree.
    pub fn tree(self) -> Node {
        seq(vec![])
    }
}
