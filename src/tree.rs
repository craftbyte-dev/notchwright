//! A whole standing tree: its stem, the weight of its crown, and where its centre of
//! gravity lies, which is what decides whether it will fall the way it is cut to.
//!
//! Directions are compass bearings in degrees. A tree's lean has a direction and a size;
//! against the line it is to be felled on, it splits into a forward lean (negative for a
//! back lean, against the fall) and a side lean (positive to the right of the fall line,
//! looking along it).

use crate::error::{Error, Result};
use crate::species::{Moisture, Species};
use crate::stem::Profile;

/// A standing tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    pub species: &'static Species,
    pub stem: Profile,
    pub moisture: Moisture,
    /// the mass of the limbs and leaves as a fraction of the stem's: about a third for a
    /// conifer and two thirds for a broadleaf in leaf
    pub crown: f64,
    /// the height of the lowest limbs, m
    pub crown_base: f64,
    /// how far the crown's weight lies to one side of the stem, m, and towards which bearing
    pub crown_offset: f64,
    pub crown_bearing: f64,
    /// the stem's lean from upright, degrees, and the bearing it leans towards
    pub lean: f64,
    pub lean_bearing: f64,
    /// the diameter of the rotten core at the cut, m; nought for a sound stem
    pub cavity: f64,
}

/// The usual crown fraction of a species.
pub fn usual_crown(species: &Species) -> f64 {
    if species.conifer {
        1.0 / 3.0
    } else {
        2.0 / 3.0
    }
}

/// Lean measured with a plumb line: the top stands `offset` to one side of the vertical
/// through the base, `height` up. Degrees from upright.
pub fn lean_from_plumb(offset: f64, height: f64) -> Result<f64> {
    if height.is_nan() || height <= 0.0 || offset.is_nan() {
        return Err(Error::Tree(format!(
            "a top {offset} m over at {height} m up"
        )));
    }
    Ok((offset.abs() / height).atan().to_degrees())
}

/// The lean split along and across a line of fall, degrees: forward (back lean negative)
/// and to the right (left negative).
pub fn components(lean: f64, lean_bearing: f64, fall_bearing: f64) -> (f64, f64) {
    let off = (lean_bearing - fall_bearing).to_radians();
    // split the lean's horizontal reach, not the angle, then turn each back to an angle
    let reach = lean.to_radians().tan();
    let forward = (reach * off.cos()).atan().to_degrees();
    let side = (reach * off.sin()).atan().to_degrees();
    (forward, side)
}

/// Where a tree's weight acts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balance {
    /// kg
    pub mass: f64,
    /// the height of the centre of gravity, m
    pub height: f64,
    /// how far the centre of gravity stands forward of the stump along the fall line, m,
    /// and to its right; back of the stump is negative
    pub forward: f64,
    pub side: f64,
}

impl Tree {
    /// A tree of a species and stem, its crown its species' usual fraction and starting
    /// at half its height, upright, with its crown even all round.
    pub fn new(species: &'static Species, stem: Profile) -> Tree {
        Tree {
            species,
            crown: usual_crown(species),
            crown_base: stem.height / 2.0,
            stem,
            moisture: Moisture::Green,
            crown_offset: 0.0,
            crown_bearing: 0.0,
            lean: 0.0,
            lean_bearing: 0.0,
            cavity: 0.0,
        }
    }

    pub fn stem_mass(&self) -> f64 {
        self.stem.total() * self.species.density(self.moisture)
    }

    pub fn crown_mass(&self) -> f64 {
        self.stem_mass() * self.crown
    }

    /// The whole tree's mass, kg.
    pub fn mass(&self) -> f64 {
        self.stem_mass() + self.crown_mass()
    }

    /// The height of the crown's centre of gravity: two fifths of the way up the crown.
    pub fn crown_height(&self) -> f64 {
        self.crown_base + 0.4 * (self.stem.height - self.crown_base)
    }

    /// Where the tree's weight acts against a line of fall, with the lean and the crown.
    pub fn balance(&self, fall_bearing: f64) -> Result<Balance> {
        if !(0.0..1.0).contains(&(self.crown_base / self.stem.height)) {
            return Err(Error::Tree(format!(
                "a crown starting at {} m on a tree {} m tall",
                self.crown_base, self.stem.height
            )));
        }
        if self.crown.is_nan()
            || self.crown < 0.0
            || self.lean.is_nan()
            || !(0.0..60.0).contains(&self.lean)
        {
            return Err(Error::Tree(format!(
                "a crown of {} of the stem leaning {} degrees",
                self.crown, self.lean
            )));
        }
        let (stem, crown) = (self.stem_mass(), self.crown_mass());
        let mass = stem + crown;
        let stem_z = self.stem.centre(0.0, self.stem.height);
        let crown_z = self.crown_height();
        let height = (stem * stem_z + crown * crown_z) / mass;
        // the lean carries every height over in the direction of the lean
        let reach = self.lean.to_radians().tan();
        let lean_off = (self.lean_bearing - fall_bearing).to_radians();
        let crown_off = (self.crown_bearing - fall_bearing).to_radians();
        let over = height * reach;
        let crown_reach = self.crown_offset * crown / mass;
        Ok(Balance {
            mass,
            height,
            forward: over * lean_off.cos() + crown_reach * crown_off.cos(),
            side: over * lean_off.sin() + crown_reach * crown_off.sin(),
        })
    }
}
