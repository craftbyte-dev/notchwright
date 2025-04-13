//! Taking a tree down in pieces on a lowering line: each piece in turn, from the top,
//! checked against the rig.
//!
//! Each piece is tied at its centre of gravity so it hangs level, and cut free. Tied
//! above the rigging point it falls down past it and as far again before the line takes
//! it; below it, only the slack left in the line. The rope in use runs from the lowering
//! device on the stem up to the rigging point and back to the tie.

use crate::error::{Error, Result};
use crate::pieces::Piece;
use crate::rig::{Check, Setup};
use crate::shock;

/// Where the rig is on the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Takedown {
    pub setup: Setup,
    /// the height of the rigging point and of the lowering device, m
    pub point: f64,
    pub device: f64,
    /// the slack left in the line when a piece is cut, m
    pub slack: f64,
}

/// One piece checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub piece: Piece,
    /// the height it is tied at, m
    pub tie: f64,
    /// how far it falls before the line takes it, m
    pub drop: f64,
    /// the rope in use, m
    pub rope: f64,
    /// the height the tie comes to rest at, after the drop, the stretch and any run, m
    pub lowest: f64,
    pub check: Check,
}

impl Takedown {
    pub fn new(setup: Setup, point: f64, device: f64, slack: f64) -> Result<Takedown> {
        if point.is_nan() || device.is_nan() || device < 0.0 || point <= device {
            return Err(Error::Rig(format!(
                "a rigging point at {point} m over a device at {device} m"
            )));
        }
        if slack.is_nan() || slack < 0.0 {
            return Err(Error::Rig(format!("{slack} m of slack")));
        }
        Ok(Takedown {
            setup,
            point,
            device,
            slack,
        })
    }

    /// Checks one piece.
    pub fn step(&self, piece: &Piece) -> Result<Step> {
        if piece.to <= self.device {
            return Err(Error::Rig(format!(
                "a piece from {} m to {} m lies below the lowering device",
                piece.from, piece.to
            )));
        }
        let tie = piece.centre;
        let rope = (self.point - self.device) + (tie - self.point).abs();
        let drop = shock::drop(tie - self.point, self.slack);
        let mut setup = self.setup.clone();
        setup.length = rope;
        let mut check = setup.check(piece.mass, drop)?;
        // the tie falls to below the rigging point, then the rope stretches and runs
        let after_drop = tie.min(self.point) - (tie - self.point).max(0.0) - self.slack;
        let lowest = after_drop - check.catch.stretch - check.run;
        // the piece hangs below its tie by half its length or more as it swings down
        let hangs = piece.length() / 2.0;
        if lowest - hangs < 0.0 {
            check.problems.push(format!(
                "the piece comes to rest {:.2} m below the ground; it will hit before the line stops it",
                hangs - lowest
            ));
        }
        Ok(Step {
            piece: piece.clone(),
            tie,
            drop,
            rope,
            lowest,
            check,
        })
    }

    /// Checks every piece, the top first.
    pub fn steps(&self, pieces: &[Piece]) -> Result<Vec<Step>> {
        pieces.iter().map(|p| self.step(p)).collect()
    }
}

/// The steps that fail, with what is wrong.
pub fn failures(steps: &[Step]) -> Vec<&Step> {
    steps.iter().filter(|s| !s.check.ok()).collect()
}

/// The greatest pull on the rigging point over the whole takedown, kN.
pub fn worst_point(steps: &[Step]) -> f64 {
    steps
        .iter()
        .map(|s| s.check.point.force)
        .fold(0.0, f64::max)
}
