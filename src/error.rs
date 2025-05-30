//! The one error type every part of the crate returns, so a job that goes wrong anywhere
//! comes back to the command line the same way.

use crate::units::Kind;

/// Something that could not be worked out, and why.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    /// a quantity that could not be read
    #[error("{text:?} is not a {kind}")]
    Unit { text: String, kind: Kind },
    /// a clinometer sighting that gives no height
    #[error("sighting: {0}")]
    Sighting(String),
    /// a stem that cannot be drawn
    #[error("stem: {0}")]
    Stem(String),
    /// cuts that cannot be made
    #[error("cutting: {0}")]
    Cut(String),
    /// a felling notch that cannot be cut
    #[error("notch: {0}")]
    Notch(String),
    /// a tree whose balance cannot be worked out
    #[error("tree: {0}")]
    Tree(String),
    /// wedges or a pull line that cannot tip the tree
    #[error("tipping: {0}")]
    Wedge(String),
    /// a felling zone that cannot be drawn
    #[error("zone: {0}")]
    Zone(String),
    /// a rope unknown or loaded past what it can take
    #[error("rope: {0}")]
    Rope(String),
    /// a knot unknown or a bend too tight
    #[error("knot: {0}")]
    Knot(String),
    /// friction that cannot be worked out
    #[error("friction: {0}")]
    Friction(String),
    /// a catch that cannot be worked out
    #[error("shock: {0}")]
    Shock(String),
    /// legs on a rigging point that cannot be added
    #[error("rigging point: {0}")]
    Anchor(String),
    /// a lowering rig that cannot be checked
    #[error("rig: {0}")]
    Rig(String),
    /// a pulley system that cannot be read
    #[error("pulleys: {0}")]
    Pulleys(String),
    /// a sling unknown or hitched beyond its use
    #[error("sling: {0}")]
    Sling(String),
    /// a crane chart or pick that cannot be read
    #[error("crane: {0}")]
    Crane(String),
    /// a job file that cannot be read
    #[error("{0}")]
    Job(String),
    /// a spar that cannot be checked
    #[error("spar: {0}")]
    Spar(String),
    /// a decayed section that cannot be measured
    #[error("decay: {0}")]
    Decay(String),
    /// a limb that cannot be cut
    #[error("limb: {0}")]
    Limb(String),
    /// a speedline that cannot be strung
    #[error("speedline: {0}")]
    Speedline(String),
    /// output that could not be written
    #[error("writing: {0}")]
    Io(String),
}

/// The crate's result.
pub type Result<T> = std::result::Result<T, Error>;
