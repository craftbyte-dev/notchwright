//! The load on the rigging point: the two legs of the lowering line, the one to the
//! piece and the one down to the device, pull on it together. With both legs hanging
//! straight down it carries their sum, nearly twice the piece's pull; spread apart it
//! carries less, and the direction it is pulled in turns from straight down.
//!
//! Directions are angles from straight down in the plane the legs hang in, positive one
//! way and negative the other, in degrees.

use crate::error::{Error, Result};

/// A pull on the rigging point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    /// kN
    pub tension: f64,
    /// degrees from straight down
    pub angle: f64,
}

/// The pull on the rigging point of all its legs together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resultant {
    /// kN
    pub force: f64,
    /// degrees from straight down
    pub angle: f64,
    /// the part of it pulling sideways, which bends the stem below, kN
    pub side: f64,
    /// the part pulling straight down the stem, kN
    pub down: f64,
}

/// The pull of legs together.
pub fn resultant(legs: &[Leg]) -> Result<Resultant> {
    if legs.is_empty() {
        return Err(Error::Anchor("no legs on the rigging point".into()));
    }
    let (mut side, mut down) = (0.0, 0.0);
    for l in legs {
        if l.tension.is_nan() || l.tension < 0.0 {
            return Err(Error::Anchor(format!("a leg pulling {} kN", l.tension)));
        }
        if l.angle.is_nan() || l.angle.abs() > 180.0 {
            return Err(Error::Anchor(format!("a leg at {} degrees", l.angle)));
        }
        let (s, c) = l.angle.to_radians().sin_cos();
        side += l.tension * s;
        down += l.tension * c;
    }
    Ok(Resultant {
        force: side.hypot(down),
        angle: side.atan2(down).to_degrees(),
        side,
        down,
    })
}

/// The load on a block with equal tensions on its two legs `between` degrees apart: the
/// multiplier a rigger reads off a chart, two at nought and one at 120 degrees.
pub fn multiplier(between: f64) -> Result<f64> {
    if between.is_nan() || !(0.0..=180.0).contains(&between) {
        return Err(Error::Anchor(format!("legs {between} degrees apart")));
    }
    Ok(2.0 * (between / 2.0).to_radians().cos())
}
