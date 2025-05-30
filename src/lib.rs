//! notchwright plans tree work: how tall a tree is and what it weighs, where to put the
//! notch and how thick to leave the hinge, and what a rigging system sees when a piece
//! is cut and lowered.
//!
//! Lengths are in metres, masses in kilograms, forces in kilonewtons and angles in
//! degrees throughout; [`units`] reads quantities written in other units.

pub mod anchor;
pub mod cli;
pub mod crane;
pub mod decay;
pub mod error;
pub mod friction;
pub mod height;
pub mod job;
pub mod knots;
pub mod limbs;
pub mod notch;
pub mod pieces;
pub mod pulleys;
pub mod report;
pub mod rig;
pub mod rope;
pub mod shock;
pub mod slings;
pub mod spar;
pub mod species;
pub mod speedline;
pub mod stem;
pub mod svg;
pub mod takedown;
pub mod tree;
pub mod units;
pub mod volume;
pub mod wedge;
pub mod zone;

pub use error::{Error, Result};
pub use units::Kind;
