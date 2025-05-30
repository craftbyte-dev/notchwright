//! A stem hollowed by decay: how much of its strength is left, and whether it is safe to
//! fell in the ordinary way.
//!
//! A round section with a central cavity keeps its bending strength as one less the cube
//! of the cavity's share of the diameter, the strength loss of Wagener's formula. Mattheck
//! put the line at a sound shell of three tenths of the radius: thinner than that a stem
//! is likely to fail, and a hinge cut through it into the rot cannot be trusted to steer
//! the tree.

use crate::error::{Error, Result};

/// The shell under which a stem is likely to fail, as a fraction of its radius.
pub const MATTHECK: f64 = 0.3;

/// A section of stem with a cavity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    /// the stem's diameter and the cavity's, m
    pub diameter: f64,
    pub cavity: f64,
}

impl Section {
    pub fn new(diameter: f64, cavity: f64) -> Result<Section> {
        if diameter.is_nan()
            || diameter <= 0.0
            || cavity.is_nan()
            || cavity < 0.0
            || cavity >= diameter
        {
            return Err(Error::Decay(format!(
                "a cavity {cavity} m across in a stem {diameter} m through"
            )));
        }
        Ok(Section { diameter, cavity })
    }

    /// The thickness of sound wood round the cavity, m.
    pub fn shell(&self) -> f64 {
        (self.diameter - self.cavity) / 2.0
    }

    /// The shell as a fraction of the radius, t over R.
    pub fn t_over_r(&self) -> f64 {
        self.shell() / (self.diameter / 2.0)
    }

    /// The fraction of its bending strength the section has lost.
    pub fn loss(&self) -> f64 {
        (self.cavity / self.diameter).powi(3)
    }

    /// Whether the shell is thinner than Mattheck's line.
    pub fn likely_to_fail(&self) -> bool {
        self.t_over_r() < MATTHECK
    }

    /// Whether the hinge, cut a tenth of the diameter thick at a quarter of it in from the
    /// face, runs into the cavity, so that the tree cannot be steered on it.
    pub fn hinge_in_rot(&self, depth: f64, hinge: f64) -> bool {
        let r = self.diameter / 2.0;
        // the hinge's back lies this far from the centre
        let back = r - depth - hinge;
        back < self.cavity / 2.0
    }
}

/// The cavity that leaves a shell of Mattheck's line in a stem of a diameter.
pub fn limit_cavity(diameter: f64) -> f64 {
    diameter * (1.0 - MATTHECK)
}
