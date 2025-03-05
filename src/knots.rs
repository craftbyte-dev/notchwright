//! What a knot or a bend costs a rope. Every knot bends the rope sharply where it loads
//! first, and the rope breaks there at a fraction of its strength in a straight pull;
//! a spliced eye keeps most of it. The figures are typical of pull tests; a knot badly
//! dressed, or in a stiff rope, can come out much weaker.
//!
//! A rope bent over a pin, a karabiner or a block also loses strength, the more the
//! smaller the pin is against the rope: the Cordage Institute's figure is used, one less
//! a half over the square root of the ratio of the pin's diameter to the rope's.

use crate::error::{Error, Result};
use crate::rope::Rope;

/// A knot or termination.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knot {
    pub name: &'static str,
    /// the fraction of a straight rope's strength it keeps
    pub efficiency: f64,
}

/// The knots and terminations known, strongest first.
pub const ALL: &[Knot] = &[
    Knot {
        name: "eye splice",
        efficiency: 0.90,
    },
    Knot {
        name: "sewn eye",
        efficiency: 0.85,
    },
    Knot {
        name: "figure eight on a bight",
        efficiency: 0.80,
    },
    Knot {
        name: "timber hitch",
        efficiency: 0.70,
    },
    Knot {
        name: "cow hitch",
        efficiency: 0.70,
    },
    Knot {
        name: "double fisherman",
        efficiency: 0.65,
    },
    Knot {
        name: "bowline",
        efficiency: 0.60,
    },
    Knot {
        name: "running bowline",
        efficiency: 0.60,
    },
    Knot {
        name: "clove hitch",
        efficiency: 0.60,
    },
    Knot {
        name: "half hitch",
        efficiency: 0.55,
    },
];

/// Finds a knot by name, ignoring case and taking hyphens as spaces.
pub fn lookup(name: &str) -> Result<Knot> {
    let n = name.trim().to_lowercase().replace('-', " ");
    ALL.iter().copied().find(|k| k.name == n).ok_or_else(|| {
        Error::Knot(format!(
            "no knot {name:?}; known: {}",
            ALL.iter().map(|k| k.name).collect::<Vec<_>>().join(", ")
        ))
    })
}

/// The fraction of its strength a rope keeps bent over a pin of `ratio` times its own
/// diameter. A ratio of one, a rope round a rope, keeps half.
pub fn bend(ratio: f64) -> Result<f64> {
    if ratio.is_nan() || ratio < 1.0 {
        return Err(Error::Knot(format!(
            "a pin {ratio} times the rope's diameter"
        )));
    }
    Ok(1.0 - 0.5 / ratio.sqrt())
}

/// A rope as rigged: the rope, the knots or terminations at its ends, and the smallest
/// pin it bends over on the way, as a ratio to its diameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Rigged {
    pub rope: &'static Rope,
    pub ends: Vec<Knot>,
    pub pin_ratio: Option<f64>,
}

impl Rigged {
    /// The strength of the rope as rigged, kN: its breaking strength at its weakest point.
    pub fn strength(&self) -> Result<f64> {
        let knot = self.ends.iter().map(|k| k.efficiency).fold(1.0, f64::min);
        let pin = match self.pin_ratio {
            Some(r) => bend(r)?,
            None => 1.0,
        };
        Ok(self.rope.mbs * knot.min(pin))
    }

    /// The weakest point of the rope as rigged, named.
    pub fn weakest(&self) -> Result<String> {
        let knot = self
            .ends
            .iter()
            .min_by(|a, b| a.efficiency.total_cmp(&b.efficiency));
        let pin = self.pin_ratio.map(bend).transpose()?;
        Ok(match (knot, pin) {
            (Some(k), Some(p)) if p < k.efficiency => {
                format!("the bend over a pin, keeping {:.0}%", p * 100.0)
            }
            (Some(k), _) => format!("the {}, keeping {:.0}%", k.name, k.efficiency * 100.0),
            (None, Some(p)) => format!("the bend over a pin, keeping {:.0}%", p * 100.0),
            (None, None) => "the rope itself".into(),
        })
    }
}
