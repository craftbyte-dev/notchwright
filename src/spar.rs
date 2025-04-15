//! Whether the stem left standing below a rigging point can take what is put on it.
//!
//! The pull on the rigging point leans the spar over as a cantilever from the ground: the
//! sideways part of the pull bends every section below it, by the pull times the height
//! above that section, and the downward part squeezes it. The stem is weakest where its
//! taper has thinned it faster than the lever has shortened, and the stress there is set
//! against the green wood's bending strength over a factor of safety. A rotten core takes
//! the middle of each section away.

use crate::error::{Error, Result};
use crate::species::Species;
use crate::stem::Profile;
use std::f64::consts::PI;

/// The factor on the green wood's strength for a sound stem.
pub const FACTOR: f64 = 3.0;

/// A spar checked under a pull at a height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spar {
    /// the height of the most stressed section, m
    pub height: f64,
    /// the stress there, MPa
    pub stress: f64,
    /// the stress allowed, MPa: the green strength over the factor
    pub allowed: f64,
}

impl Spar {
    /// The stress over what is allowed; above one the spar is overloaded.
    pub fn ratio(&self) -> f64 {
        self.stress / self.allowed
    }
}

/// The bending stress in a round section, hollow to a fraction of its diameter, under a
/// moment, with a squeeze on it; MPa for kN m, kN and m.
pub fn stress(diameter: f64, hollow: f64, moment: f64, squeeze: f64) -> f64 {
    let h4 = hollow.powi(4);
    let modulus = PI * diameter.powi(3) / 32.0 * (1.0 - h4);
    let area = PI * diameter * diameter / 4.0 * (1.0 - hollow * hollow);
    if modulus <= 0.0 || area <= 0.0 {
        return f64::INFINITY;
    }
    (moment / modulus + squeeze / area) / 1000.0
}

/// Checks the spar of a stem under a pull at height `point`: `side` kN across and `down` kN
/// down it, with a core rotted to `hollow` of each diameter, at a factor of safety.
pub fn check(
    stem: &Profile,
    species: &Species,
    point: f64,
    side: f64,
    down: f64,
    hollow: f64,
    factor: f64,
) -> Result<Spar> {
    if point.is_nan() || point <= 0.0 || point >= stem.height {
        return Err(Error::Spar(format!(
            "a rigging point at {point} m on a stem {} m tall",
            stem.height
        )));
    }
    if hollow.is_nan() || !(0.0..1.0).contains(&hollow) {
        return Err(Error::Spar(format!(
            "a core rotted to {hollow} of the diameter"
        )));
    }
    if factor.is_nan() || factor < 1.0 {
        return Err(Error::Spar(format!("a factor of safety of {factor}")));
    }
    let allowed = species.strength / factor;
    let mut worst = Spar {
        height: 0.0,
        stress: 0.0,
        allowed,
    };
    const STEPS: usize = 200;
    for i in 0..=STEPS {
        let z = point * i as f64 / STEPS as f64;
        let s = stress(
            stem.diameter(z),
            hollow,
            side.abs() * (point - z),
            down.max(0.0),
        );
        if s > worst.stress {
            worst.height = z;
            worst.stress = s;
        }
    }
    Ok(worst)
}
