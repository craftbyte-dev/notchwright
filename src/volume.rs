//! The volume of a log from diameters measured along it. A climber can measure a piece
//! only at its ends, or with a tape round its middle, so each of the usual formulas is
//! here for the measurements there are.
//!
//! Huber's takes the middle and is a little low for a log that swells to its butt;
//! Smalian's takes the ends and is high for the same log; Newton's takes both and is
//! exact for any piece whose cross section grows evenly or as the square of the length,
//! a cylinder, a cone or a paraboloid.

use std::f64::consts::PI;

/// The area of a round cross section of a diameter, m2.
pub fn area(diameter: f64) -> f64 {
    PI * diameter * diameter / 4.0
}

/// The diameter of a stem from its girth, the tape measure's way round it.
pub fn diameter_from_girth(girth: f64) -> f64 {
    girth / PI
}

/// Huber's volume: the area half way along times the length.
pub fn huber(middle: f64, length: f64) -> f64 {
    area(middle) * length
}

/// Smalian's volume: the mean of the two end areas times the length.
pub fn smalian(small: f64, large: f64, length: f64) -> f64 {
    (area(small) + area(large)) / 2.0 * length
}

/// Newton's volume: a sixth of the length times the end areas and four times the middle.
pub fn newton(small: f64, middle: f64, large: f64, length: f64) -> f64 {
    (area(small) + 4.0 * area(middle) + area(large)) / 6.0 * length
}

/// The volume of a piece tapering straight from one diameter to the other, a frustum.
pub fn frustum(small: f64, large: f64, length: f64) -> f64 {
    PI * length / 12.0 * (small * small + small * large + large * large)
}

/// A log is measured one of these ways.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Measured {
    /// both ends
    Ends { small: f64, large: f64 },
    /// round the middle only
    Middle { diameter: f64 },
    /// both ends and the middle
    EndsAndMiddle { small: f64, middle: f64, large: f64 },
}

/// The volume of a log of a length measured one of those ways, taking the best formula
/// the measurements allow.
pub fn log(measured: Measured, length: f64) -> f64 {
    match measured {
        Measured::Ends { small, large } => frustum(small, large, length),
        Measured::Middle { diameter } => huber(diameter, length),
        Measured::EndsAndMiddle {
            small,
            middle,
            large,
        } => newton(small, middle, large, length),
    }
}

/// A log less the rot or cavity down its middle, taken as a cylinder of the given
/// diameter the length of the log. A cavity as wide as the log or wider leaves nothing.
pub fn hollow(volume: f64, cavity: f64, length: f64) -> f64 {
    (volume - area(cavity) * length).max(0.0)
}
