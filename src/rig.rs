//! A lowering rig checked for one piece: the catch, the tensions round the system, the
//! pull on the rigging point, and whether the rope as rigged and the ground worker can
//! take them.

use crate::anchor::{self, Leg, Resultant};
use crate::error::{Error, Result};
use crate::friction::{self, Device, Redirect, Tensions};
use crate::knots::Rigged;
use crate::shock::{self, Catch};

/// How a piece is to be lowered.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    pub rigged: Rigged,
    /// the rope in use from the device up through the rigging point to the piece, m
    pub length: f64,
    pub redirect: Redirect,
    pub device: Device,
    /// the angles of the leg to the piece and the leg down to the device, from straight
    /// down, degrees
    pub load_angle: f64,
    pub fall_angle: f64,
    /// the design factor on the rope's strength as rigged
    pub factor: f64,
    /// the most the ground worker can hold on the tail, kN
    pub hand: f64,
    /// whether the ground worker lets the line run when it pulls past what the hand,
    /// the device and the redirect hold, rather than holding it fast
    pub let_run: bool,
    /// the rope's strength as a fraction of what it was new, for one that has been worked
    pub condition: f64,
    /// the working load limits marked on the rigging block and the lowering device, kN,
    /// when they are known
    pub block_wll: Option<f64>,
    pub device_wll: Option<f64>,
}

/// A rig checked for a piece.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub catch: Catch,
    /// how far the line ran through the device, m
    pub run: f64,
    pub tensions: Tensions,
    pub point: Resultant,
    /// the most the line may carry: the rope's strength as rigged over the design factor
    pub limit: f64,
    pub problems: Vec<String>,
}

impl Check {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

impl Setup {
    /// The most the line may carry, kN.
    pub fn limit(&self) -> Result<f64> {
        if self.factor.is_nan() || self.factor < 1.0 {
            return Err(Error::Rig(format!("a design factor of {}", self.factor)));
        }
        if self.condition.is_nan() || self.condition <= 0.0 || self.condition > 1.0 {
            return Err(Error::Rig(format!(
                "a rope at {} of its new strength",
                self.condition
            )));
        }
        Ok(self.rigged.strength()? * self.condition / self.factor)
    }

    /// Checks the rig for a piece of a mass falling a drop before the rope comes tight.
    pub fn check(&self, mass: f64, drop: f64) -> Result<Check> {
        let limit = self.limit()?;
        let (catch, run) = if self.let_run {
            let r = shock::let_run(mass, drop, self.rigged.rope, self.length, self.slip()?)?;
            (r.catch, r.run)
        } else {
            (
                shock::catch(mass, drop, self.rigged.rope, self.length)?,
                0.0,
            )
        };
        let tensions = friction::tensions(catch.peak, self.redirect, self.device)?;
        let point = anchor::resultant(&[
            Leg {
                tension: tensions.load,
                angle: self.load_angle,
            },
            Leg {
                tension: tensions.fall,
                angle: self.fall_angle,
            },
        ])?;
        let mut problems = Vec::new();
        if catch.peak > limit {
            problems.push(format!(
                "the line peaks at {:.1} kN, over the {:.1} kN it may carry; {}",
                catch.peak,
                limit,
                self.rigged.weakest()?
            ));
        }
        if let Some(wll) = self.block_wll {
            if point.force > wll {
                problems.push(format!(
                    "the block takes {:.1} kN, over the {:.1} kN marked on it",
                    point.force, wll
                ));
            }
        }
        if let Some(wll) = self.device_wll {
            if tensions.fall > wll {
                problems.push(format!(
                    "the lowering device takes {:.1} kN, over the {:.1} kN marked on it",
                    tensions.fall, wll
                ));
            }
        }
        if tensions.hold > self.hand {
            problems.push(format!(
                "the ground worker must hold {:.2} kN, over {:.2} kN; take another wrap",
                tensions.hold, self.hand
            ));
        }
        Ok(Check {
            catch,
            run,
            tensions,
            point,
            limit,
            problems,
        })
    }

    /// The tension on the load leg at which the line runs: what the hand holds on the
    /// tail, through the device's wraps and the redirect.
    pub fn slip(&self) -> Result<f64> {
        Ok(self.hand * self.device.ratio()? * self.redirect.ratio()?)
    }

    /// The heaviest piece this rig takes after a drop, kg.
    pub fn heaviest(&self, drop: f64) -> Result<f64> {
        shock::heaviest(self.limit()?, drop, self.rigged.rope, self.length)
    }

    /// The longest drop this rig takes for a piece of a mass, m, and None when even a
    /// piece let go on a tight line is too heavy.
    pub fn longest_drop(&self, mass: f64) -> Result<Option<f64>> {
        let limit = self.limit()?;
        let w = crate::units::weight(mass);
        if 2.0 * w > limit {
            return Ok(None);
        }
        // from the peak formula: limit = w (1 + sqrt(1 + 2 k h / w))
        let k = self.rigged.rope.stiffness() / self.length;
        let root = limit / w - 1.0;
        Ok(Some((root * root - 1.0) * w / (2.0 * k)))
    }
}
