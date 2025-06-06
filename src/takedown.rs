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
use crate::spar::{self, Spar};

/// Where the rig is on the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Takedown {
    pub setup: Setup,
    /// the height of the rigging point and of the lowering device, m
    pub point: f64,
    pub device: f64,
    /// lower rigging points to move down to as the stem comes down, m
    pub lower: Vec<f64>,
    /// the length of the lowering rope, when it is known, m
    pub rope_length: Option<f64>,
    /// the slack left in the line when a piece is cut, m
    pub slack: f64,
    /// how far out from the stem the pieces hang, m, which swings the leg to them off
    /// upright and bends the spar
    pub reach: f64,
    /// where on each piece the line is tied
    pub tie: Tie,
    /// the stem as it stands, to check the spar below the rigging point, with the
    /// fraction of its diameter rotted away
    pub spar: Option<SparTree>,
}

/// Where a piece is tied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tie {
    /// at its centre of gravity, so it comes down level
    Balance,
    /// a little above the cut at its butt, so it falls least and comes down tip first;
    /// the distance above the cut, m
    Butt { above: f64 },
}

impl Tie {
    /// The height of the tie on a piece as it stands.
    pub fn height(&self, piece: &Piece) -> f64 {
        match *self {
            Tie::Balance => piece.centre,
            Tie::Butt { above } => (piece.from + above.max(0.0)).min(piece.to),
        }
    }
}

/// The standing stem a takedown is rigged in.
#[derive(Debug, Clone, PartialEq)]
pub struct SparTree {
    pub stem: crate::stem::Profile,
    pub species: &'static crate::species::Species,
    pub rot: f64,
    pub factor: f64,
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
    /// the rigging point it is lowered from, m
    pub point: f64,
    /// the height the tie comes to rest at, after the drop, the stretch and any run, m
    pub lowest: f64,
    /// the spar checked under the pull on the rigging point, when the stem is known
    pub spar: Option<Spar>,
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
            reach: 0.0,
            tie: Tie::Balance,
            lower: Vec::new(),
            rope_length: None,
            spar: None,
        })
    }

    /// The rigging point a piece is lowered from: the lowest at or above its top, so it
    /// hangs below the block; the highest when none is.
    pub fn point_for(&self, piece: &Piece) -> f64 {
        std::iter::once(self.point)
            .chain(self.lower.iter().copied())
            .filter(|&p| p >= piece.to - 1e-9)
            .fold(None, |best: Option<f64>, p| {
                Some(best.map_or(p, |b| b.min(p)))
            })
            .unwrap_or(self.point)
    }

    /// Checks one piece of stem, hanging the takedown's reach out from it.
    pub fn step(&self, piece: &Piece) -> Result<Step> {
        self.step_out(piece, self.reach)
    }

    /// Checks one piece hanging a reach out from the stem, as a piece of limb does.
    pub fn step_out(&self, piece: &Piece, reach: f64) -> Result<Step> {
        if piece.to <= self.device {
            return Err(Error::Rig(format!(
                "a piece from {} m to {} m lies below the lowering device",
                piece.from, piece.to
            )));
        }
        let tie = self.tie.height(piece);
        let point = self.point_for(piece);
        let rope = (point - self.device) + (tie - point).abs();
        let drop = shock::drop(tie - point, self.slack);
        let mut setup = self.setup.clone();
        setup.length = rope;
        let first = setup.check(piece.mass, drop)?;
        // the tie falls to below the rigging point, then the rope stretches and runs
        let after_drop = tie.min(point) - (tie - point).max(0.0) - self.slack;
        let lowest = after_drop - first.catch.stretch - first.run;
        // a piece out from the stem pulls its leg off upright where it is caught
        setup.load_angle = reach.atan2((point - lowest).max(0.5)).to_degrees();
        let mut check = setup.check(piece.mass, drop)?;
        let spar = match &self.spar {
            Some(t) => {
                let sp = spar::check(
                    &t.stem,
                    t.species,
                    point,
                    check.point.side,
                    check.point.down,
                    t.rot,
                    t.factor,
                )?;
                if sp.ratio() > 1.0 {
                    check.problems.push(format!(
                        "the spar is stressed to {:.0}% of what it may take at {:.1} m; rig lower or take the pieces closer in",
                        sp.ratio() * 100.0,
                        sp.height
                    ));
                }
                Some(sp)
            }
            None => None,
        };
        // the piece hangs below its tie as it swings down: by half its length tied at its
        // balance, by the rest of it tied near its butt and turned tip down
        if let Some(have) = self.rope_length {
            let need = self.rope_needed(point);
            if have < need {
                check.problems.push(format!(
                    "the rope is {:.1} m short of lowering from {point:.1} m to the ground",
                    need - have
                ));
            }
        }
        let hangs = match self.tie {
            Tie::Balance => piece.length() / 2.0,
            Tie::Butt { .. } => piece.to - tie,
        };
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
            point,
            lowest,
            spar,
            check,
        })
    }

    /// The rope it takes to lower from a rigging point to the ground: up from the device
    /// to the point, down from it to the ground, and a tail for the wraps and the hand.
    pub fn rope_needed(&self, point: f64) -> f64 {
        let tail = 2.0 + self.setup.device.wraps * 0.4;
        (point - self.device) + point + tail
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

/// Plans the cuts: from the top down, each piece as long as the rig will take, up to
/// `longest` metres and no shorter than `shortest`, down to a height. Where even the
/// shortest piece is too much the plan stops there and says so.
pub fn plan(
    td: &Takedown,
    stem: &crate::stem::Profile,
    species: &crate::species::Species,
    moisture: crate::species::Moisture,
    shortest: f64,
    longest: f64,
    down_to: f64,
) -> Result<Plan> {
    if shortest.is_nan() || shortest <= 0.0 || longest.is_nan() || longest < shortest {
        return Err(Error::Rig(format!(
            "pieces from {shortest} to {longest} m long"
        )));
    }
    let mut top = stem.height;
    let mut cuts = Vec::new();
    let mut steps = Vec::new();
    const STEP: f64 = 0.1;
    while top - down_to > 1e-9 {
        let mut length = longest.min(top - down_to);
        let mut found = None;
        while length >= shortest.min(top - down_to) - 1e-9 {
            let p = crate::pieces::piece(stem, species, moisture, top - length, top);
            let s = td.step(&p)?;
            if s.check.ok() {
                found = Some(s);
                break;
            }
            length -= STEP;
        }
        match found {
            Some(s) => {
                top = s.piece.from;
                cuts.push(top);
                steps.push(s);
            }
            None => {
                return Ok(Plan {
                    cuts,
                    steps,
                    stuck: Some(top),
                })
            }
        }
    }
    Ok(Plan {
        cuts,
        steps,
        stuck: None,
    })
}

/// A planned takedown.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// the heights to cut at, from the top down
    pub cuts: Vec<f64>,
    pub steps: Vec<Step>,
    /// the height below which no piece of the shortest length is within the rig
    pub stuck: Option<f64>,
}
