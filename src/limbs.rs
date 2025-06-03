//! Limbs taken off before the stem: each a cone from where it leaves the stem to its tip,
//! rising at an angle, cut into pieces from the tip in towards the stem.
//!
//! A limb piece hangs out from the stem, so its leg pulls on the rigging point at an angle
//! and bends the spar, which a stem piece hanging straight down does not.

use crate::error::{Error, Result};
use crate::pieces::Piece;
use crate::species::{Moisture, Species};
use std::f64::consts::PI;

/// One limb.
#[derive(Debug, Clone, PartialEq)]
pub struct Limb {
    pub name: String,
    /// the height it leaves the stem at, m
    pub height: f64,
    /// its diameter where it leaves the stem, m
    pub diameter: f64,
    /// its length from the stem to its tip, m
    pub length: f64,
    /// its rise above level, degrees; negative for a limb that droops
    pub rise: f64,
}

/// A piece of limb, as a stem piece with where it hangs out from the stem.
#[derive(Debug, Clone, PartialEq)]
pub struct LimbPiece {
    pub limb: String,
    /// the piece, its heights those of its two ends
    pub piece: Piece,
    /// how far out from the stem its centre of gravity hangs, m
    pub reach: f64,
    /// where along the limb from the stem it was cut, its near end and its far, m
    pub near: f64,
    pub far: f64,
}

/// The distance from the thick end of a frustum to its centre of gravity, along it.
pub fn frustum_centre(thick: f64, thin: f64, length: f64) -> f64 {
    let (r1, r2) = (thick / 2.0, thin / 2.0);
    let den = r1 * r1 + r1 * r2 + r2 * r2;
    if den == 0.0 {
        return length / 2.0;
    }
    length * (r1 * r1 + 2.0 * r1 * r2 + 3.0 * r2 * r2) / (4.0 * den)
}

impl Limb {
    fn check(&self) -> Result<()> {
        if self.diameter.is_nan()
            || self.diameter <= 0.0
            || self.length.is_nan()
            || self.length <= 0.0
        {
            return Err(Error::Limb(format!(
                "{}: a limb {} m through and {} m long",
                self.name, self.diameter, self.length
            )));
        }
        if self.rise.is_nan()
            || self.rise.abs() >= 90.0
            || self.height.is_nan()
            || self.height <= 0.0
        {
            return Err(Error::Limb(format!(
                "{}: a limb at {} m rising {} degrees",
                self.name, self.height, self.rise
            )));
        }
        Ok(())
    }

    /// The diameter a distance out along it.
    pub fn diameter_at(&self, out: f64) -> f64 {
        self.diameter * (1.0 - (out / self.length).clamp(0.0, 1.0))
    }

    /// Cuts it into pieces of a length from the tip in. When the length does not go
    /// evenly the piece against the stem is shorter, or longer when what is left would be
    /// less than half a piece.
    pub fn cut(
        &self,
        species: &Species,
        moisture: Moisture,
        piece_length: f64,
    ) -> Result<Vec<LimbPiece>> {
        self.check()?;
        if piece_length.is_nan() || piece_length <= 0.0 {
            return Err(Error::Limb(format!(
                "{}: pieces {piece_length} m long",
                self.name
            )));
        }
        let (sin, cos) = self.rise.to_radians().sin_cos();
        let mut out = Vec::new();
        let mut far = self.length;
        while far > 1e-9 {
            let mut near = (far - piece_length).max(0.0);
            // a stub at the stem shorter than half a piece goes with the piece before it
            if near > 0.0 && near < piece_length / 2.0 {
                near = 0.0;
            }
            let (thick, thin) = (self.diameter_at(near), self.diameter_at(far));
            let l = far - near;
            let volume = PI * l / 12.0 * (thick * thick + thick * thin + thin * thin);
            let along = near + frustum_centre(thick, thin, l);
            let (z0, z1) = (self.height + near * sin, self.height + far * sin);
            out.push(LimbPiece {
                limb: self.name.clone(),
                piece: Piece {
                    from: z0.min(z1),
                    to: z0.max(z1),
                    butt: thick,
                    tip: thin,
                    volume,
                    mass: volume * species.density(moisture),
                    centre: self.height + along * sin,
                },
                reach: along * cos,
                near,
                far,
            });
            far = near;
        }
        Ok(out)
    }
}
