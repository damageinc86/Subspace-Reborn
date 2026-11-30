//! Built-in bots: they fly ships through the same keys a player has
//! ([`sim::ship::Input`]), so physics stays identical.
//!
//! Rules for this crate (as for `sim`): no dependencies but `sim`, no
//! floating point, deterministic (the same world and seeds give the same
//! fight, tick for tick).
pub mod maths;
pub mod path;
pub mod reach;
pub mod perceive;
pub mod brain;
pub mod skill;
pub mod steer;
pub mod tree;
pub mod behaviours;
pub mod nodes;
pub mod set;
pub mod lineup;
pub mod admin;
pub mod command;
pub mod runner;
