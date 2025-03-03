//! Rigging ropes: how strong each is, how far it stretches, and the load it may carry.
//!
//! The ropes here are generic kinds with figures typical of the makers' sheets, not any
//! one maker's product. A rope's working load limit is its minimum breaking strength
//! divided by a design factor: five for a load that is lifted or held still, more for
//! one that is caught after a fall, as rigging pieces down from a tree is.

use crate::error::{Error, Result};

/// One rope.
#[derive(Debug, Clone, PartialEq)]
pub struct Rope {
    /// a short name to call it by
    pub id: &'static str,
    pub name: &'static str,
    /// mm
    pub diameter: f64,
    /// minimum breaking strength, kN, new
    pub mbs: f64,
    /// the stretch at a tenth of its breaking strength, as a fraction of its length
    pub stretch: f64,
    /// kg per metre
    pub mass: f64,
}

impl Rope {
    /// The force that stretches the rope by its own length, kN: its tension over its
    /// strain, taken as even up to its breaking strength.
    pub fn stiffness(&self) -> f64 {
        0.1 * self.mbs / self.stretch
    }

    /// The working load limit at a design factor, kN, for a rope worn to a fraction of
    /// its strength when new (one for new).
    pub fn wll(&self, factor: f64, condition: f64) -> Result<f64> {
        if factor.is_nan() || factor < 1.0 {
            return Err(Error::Rope(format!("a design factor of {factor}")));
        }
        if condition.is_nan() || condition <= 0.0 || condition > 1.0 {
            return Err(Error::Rope(format!(
                "a rope at {condition} of its new strength"
            )));
        }
        Ok(self.mbs * condition / factor)
    }
}

/// The design factor for a load held still or lifted slowly.
pub const STATIC: f64 = 5.0;
/// The design factor for a load caught after it falls.
pub const DYNAMIC: f64 = 10.0;

macro_rules! rope {
    ($id:expr, $name:expr, $d:expr, $mbs:expr, $stretch:expr, $mass:expr) => {
        Rope {
            id: $id,
            name: $name,
            diameter: $d,
            mbs: $mbs,
            stretch: $stretch,
            mass: $mass,
        }
    };
}

/// The ropes known, lightest of each kind first.
pub const ALL: &[Rope] = &[
    rope!(
        "db12",
        "12 mm double braid polyester",
        12.0,
        32.0,
        0.015,
        0.10
    ),
    rope!(
        "db14",
        "14 mm double braid polyester",
        14.0,
        41.0,
        0.015,
        0.13
    ),
    rope!(
        "db16",
        "16 mm double braid polyester",
        16.0,
        57.0,
        0.015,
        0.18
    ),
    rope!(
        "db19",
        "19 mm double braid polyester",
        19.0,
        80.0,
        0.016,
        0.25
    ),
    rope!(
        "db22",
        "22 mm double braid polyester",
        22.0,
        110.0,
        0.016,
        0.34
    ),
    rope!(
        "s16x12",
        "12 mm sixteen strand polyester",
        12.0,
        27.0,
        0.018,
        0.10
    ),
    rope!("ny13", "13 mm three strand nylon", 13.0, 30.0, 0.06, 0.11),
    rope!("ny16", "16 mm three strand nylon", 16.0, 45.0, 0.06, 0.17),
    rope!(
        "pe16",
        "16 mm three strand polyester",
        16.0,
        45.0,
        0.03,
        0.19
    ),
    rope!("hm12", "12 mm twelve strand hmpe", 12.0, 100.0, 0.004, 0.09),
];

/// Finds a rope by its short name or its full name, ignoring case.
pub fn lookup(name: &str) -> Result<&'static Rope> {
    let n = name.trim().to_lowercase();
    ALL.iter()
        .find(|r| r.id == n || r.name == n)
        .ok_or_else(|| {
            Error::Rope(format!(
                "no rope {name:?}; known: {}",
                ALL.iter().map(|r| r.id).collect::<Vec<_>>().join(", ")
            ))
        })
}

/// The lightest rope whose working load limit at a factor reaches a load, kN.
pub fn lightest_for(load: f64, factor: f64) -> Option<&'static Rope> {
    ALL.iter()
        .filter(|r| r.mbs / factor >= load)
        .min_by(|a, b| a.mass.total_cmp(&b.mass).then(a.mbs.total_cmp(&b.mbs)))
}
