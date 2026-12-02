//! Built-in bots: they fly ships through the same keys a player has
//! ([`sim::ship::Input`]), so physics stays identical.
//!
//! Rules for this crate (as for `sim`): no dependencies but `sim`, no
//! floating point, deterministic (the same world and seeds give the same
//! fight, tick for tick).
pub mod admin;
pub mod basing;
pub mod behaviours;
pub mod brain;
pub mod command;
pub mod lineup;
pub mod maths;
pub mod nodes;
pub mod path;
pub mod perceive;
pub mod reach;
pub mod runner;
pub mod sector;
pub mod set;
pub mod skill;
pub mod steer;
pub mod tree;
