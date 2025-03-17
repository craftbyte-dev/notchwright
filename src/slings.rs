//! Lifting slings for a crane pick or a heavy piece on a rope: what a sling may carry in
//! each way it is hitched round the piece.
//!
//! Textile slings are made to a working load limit in a straight vertical lift, marked
//! by colour (EN 1492): violet one tonne, green two, yellow three, grey four, red five,
//! brown six, blue eight and orange ten. Hitched any other way the limit changes by a
//! mode factor: a choke round the piece takes four fifths, a basket twice the limit, less
//! as its legs spread from upright.

use crate::error::{Error, Result};

/// A sling by its colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sling {
    pub colour: &'static str,
    /// working load limit in a vertical lift, tonnes
    pub tonnes: f64,
}

pub const COLOURS: &[Sling] = &[
    Sling {
        colour: "violet",
        tonnes: 1.0,
    },
    Sling {
        colour: "green",
        tonnes: 2.0,
    },
    Sling {
        colour: "yellow",
        tonnes: 3.0,
    },
    Sling {
        colour: "grey",
        tonnes: 4.0,
    },
    Sling {
        colour: "red",
        tonnes: 5.0,
    },
    Sling {
        colour: "brown",
        tonnes: 6.0,
    },
    Sling {
        colour: "blue",
        tonnes: 8.0,
    },
    Sling {
        colour: "orange",
        tonnes: 10.0,
    },
];

/// Finds a sling by its colour, ignoring case.
pub fn lookup(colour: &str) -> Result<Sling> {
    let c = colour.trim().to_lowercase();
    let c = if c == "gray" { "grey".to_string() } else { c };
    COLOURS
        .iter()
        .copied()
        .find(|s| s.colour == c)
        .ok_or_else(|| {
            Error::Sling(format!(
                "no sling coloured {colour:?}; known: {}",
                COLOURS
                    .iter()
                    .map(|s| s.colour)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })
}

/// How a sling is put round the piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hitch {
    /// one leg straight up from the piece to the hook
    Vertical,
    /// round the piece and through its own eye, the choke drawn to an angle in degrees
    Choker { angle: f64 },
    /// under the piece with both eyes on the hook, each leg at an angle from upright
    Basket { angle: f64 },
}

impl Hitch {
    /// The mode factor the vertical limit is multiplied by.
    pub fn factor(&self) -> Result<f64> {
        match *self {
            Hitch::Vertical => Ok(1.0),
            Hitch::Choker { angle } => {
                if angle.is_nan() || !(0.0..=180.0).contains(&angle) {
                    return Err(Error::Sling(format!("a choke drawn to {angle} degrees")));
                }
                // a choke drawn tight bends the sling hard round its own eye
                Ok(if angle >= 120.0 {
                    0.8
                } else if angle >= 90.0 {
                    0.7
                } else if angle >= 60.0 {
                    0.6
                } else {
                    0.5
                })
            }
            Hitch::Basket { angle } => {
                if angle.is_nan() || !(0.0..60.0).contains(&angle) {
                    return Err(Error::Sling(format!(
                        "basket legs {angle} degrees from upright; past 60 is not to be lifted"
                    )));
                }
                Ok(2.0 * angle.to_radians().cos())
            }
        }
    }
}

impl Sling {
    /// The working load limit hitched one way, tonnes.
    pub fn limit(&self, hitch: Hitch) -> Result<f64> {
        Ok(self.tonnes * hitch.factor()?)
    }
}

/// The tension in each leg of a two leg bridle lifting a load, the legs each at an angle
/// from upright: they share the load and pull inwards too.
pub fn bridle_leg(load: f64, angle: f64) -> Result<f64> {
    if angle.is_nan() || !(0.0..90.0).contains(&angle) {
        return Err(Error::Sling(format!("bridle legs at {angle} degrees")));
    }
    Ok(load / (2.0 * angle.to_radians().cos()))
}

/// The lightest sling that takes a load of `tonnes` hitched one way.
pub fn lightest(tonnes: f64, hitch: Hitch) -> Result<Option<Sling>> {
    let f = hitch.factor()?;
    Ok(COLOURS.iter().copied().find(|s| s.tonnes * f >= tonnes))
}
