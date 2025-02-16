//! How tall a tree is, from a clinometer. Stand back, measure the distance to the stem,
//! and sight the top and the base: each angle is taken from eye level, up positive and
//! down negative, in degrees or as a percentage slope on the other scale of the dial.
//!
//! For a leaning tree what matters for felling is the length of the stem, not its height,
//! and a lean towards or away from the one sighting it throws the height out too.

use std::fmt;

/// One sighting of a tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sighting {
    /// the distance to the stem, m, along the ground
    pub distance: f64,
    /// the slope of the ground between, degrees, up towards the tree positive; the
    /// distance is horizontal when it is nought
    pub slope: f64,
    /// the angle to the top, degrees above eye level
    pub top: f64,
    /// the angle to the base, degrees above eye level, so negative when below the eye
    pub base: f64,
}

/// A sighting that cannot give a height.
#[derive(Debug, Clone, PartialEq)]
pub struct SightingError(pub String);

impl fmt::Display for SightingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SightingError {}

fn tan(deg: f64) -> f64 {
    deg.to_radians().tan()
}

impl Sighting {
    fn check(&self) -> Result<(), SightingError> {
        let bad = |m: String| Err(SightingError(m));
        if self.distance.is_nan() || self.distance <= 0.0 || self.distance.is_infinite() {
            return bad(format!(
                "the distance to the tree must be above nought, not {}",
                self.distance
            ));
        }
        for (name, a) in [
            ("top", self.top),
            ("base", self.base),
            ("slope", self.slope),
        ] {
            if a.is_nan() || a.abs() >= 90.0 {
                return bad(format!(
                    "an angle to the {name} of {a} degrees cannot be sighted"
                ));
            }
        }
        if self.top <= self.base {
            return bad(format!(
                "the top at {} degrees must be above the base at {} degrees",
                self.top, self.base
            ));
        }
        Ok(())
    }

    /// The horizontal distance to the stem.
    pub fn horizontal(&self) -> f64 {
        self.distance * self.slope.to_radians().cos()
    }

    /// The height of the tree from its base to its top, standing upright.
    pub fn height(&self) -> Result<f64, SightingError> {
        self.check()?;
        Ok(self.horizontal() * (tan(self.top) - tan(self.base)))
    }

    /// The length of the stem of a tree leaning `lean` degrees from upright, towards the
    /// one sighting it when `towards` is true. The top of a tree leaning towards you is
    /// nearer than its base and sights higher than its height.
    pub fn stem_length(&self, lean: f64, towards: bool) -> Result<f64, SightingError> {
        self.check()?;
        if !(0.0..90.0).contains(&lean) {
            return Err(SightingError(format!("a lean of {lean} degrees")));
        }
        let d = self.horizontal();
        let s = if towards { 1.0 } else { -1.0 };
        let (sin, cos) = lean.to_radians().sin_cos();
        // the top stands L cos(lean) above the base and L sin(lean) nearer or further
        let along = cos + s * sin * tan(self.top);
        if along <= 0.0 {
            return Err(SightingError(
                "the sighting to the top runs along the leaning stem".into(),
            ));
        }
        Ok(d * (tan(self.top) - tan(self.base)) / along)
    }
}

/// The distance to stand back so the top sights at a given angle, for a tree of a guessed
/// height: at 45 degrees the distance is the height above the eye.
pub fn stand_back(height_above_eye: f64, angle: f64) -> f64 {
    height_above_eye / tan(angle)
}
