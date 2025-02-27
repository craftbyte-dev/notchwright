//! Tipping a tree that leans back from the way it is to fall, with wedges driven into
//! the back cut or a line pulling from in front.
//!
//! A tree turns over on its hinge. While its centre of gravity stands behind the hinge
//! the tree wants to sit back on the saw; it has to be lifted, turning about the hinge,
//! until the centre of gravity passes over it, and from then on it falls on its own. The
//! hinge's own stiffness is left out: it makes the work harder, so a real tree needs a
//! little more than these figures.

use crate::error::{Error, Result};
use crate::notch::Plan;
use crate::tree::Balance;
use crate::units::weight;

/// What it takes to tip a tree over its hinge with wedges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lift {
    /// how far the centre of gravity stands behind the hinge, m; nought or less for a tree
    /// that will go on its own
    pub behind: f64,
    /// the angle the tree must be turned through, degrees
    pub angle: f64,
    /// how far the back cut must be opened where the wedges go, m
    pub lift: f64,
    /// the force on the wedges at the start, kN
    pub force: f64,
    /// how many wedges of the given height that takes, one on another
    pub wedges: u32,
}

/// How far in front of the stem's centre the hinge stands, m.
pub fn hinge_forward(plan: &Plan) -> f64 {
    plan.diameter / 2.0 - plan.depth - plan.hinge / 2.0
}

/// Where the wedges sit behind the hinge, m: in the back cut, a fifth of its depth in
/// from the bark, where they bear on sound wood and the saw can still pass them.
pub fn wedge_lever(plan: &Plan) -> f64 {
    plan.hinge / 2.0 + plan.back_cut * 0.8
}

/// What wedges must do to tip a tree whose weight acts at a balance, cut to a plan,
/// with wedges each lifting `wedge_height` metres.
pub fn wedges(balance: &Balance, plan: &Plan, wedge_height: f64) -> Result<Lift> {
    if wedge_height.is_nan() || wedge_height <= 0.0 {
        return Err(Error::Wedge(format!("wedges {wedge_height} m high")));
    }
    let behind = hinge_forward(plan) - balance.forward;
    if behind <= 0.0 {
        return Ok(Lift {
            behind,
            angle: 0.0,
            lift: 0.0,
            force: 0.0,
            wedges: 0,
        });
    }
    let angle = (behind / balance.height).atan();
    // the notch must stay open while the tree turns, or it closes on the hinge first
    if angle.to_degrees() >= plan.closes_at() {
        return Err(Error::Wedge(format!(
            "the tree must turn {:.1} degrees to tip, past the {:.0} the notch opens",
            angle.to_degrees(),
            plan.closes_at()
        )));
    }
    let lever = wedge_lever(plan);
    let lift = lever * angle.tan();
    Ok(Lift {
        behind,
        angle: angle.to_degrees(),
        lift,
        force: weight(balance.mass) * behind / lever,
        wedges: (lift / wedge_height - 1e-9).ceil().max(1.0) as u32,
    })
}

/// What a line from in front must pull to tip the same tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pull {
    /// the line's angle above level at the tree, degrees
    pub angle: f64,
    /// the tension the line must hold, kN
    pub tension: f64,
    /// whether the anchor stands far enough off, a tree length and a half from the stump
    pub clear: bool,
}

/// The pull to tip a tree with a line tied `at` metres up the stem to an anchor
/// `distance` metres in front of the stump on the fall line, with a margin over the
/// moment that just balances it.
pub fn pull(
    balance: &Balance,
    plan: &Plan,
    at: f64,
    distance: f64,
    tree_height: f64,
    margin: f64,
) -> Result<Pull> {
    if at.is_nan() || at <= 0.0 || distance.is_nan() || distance <= 0.0 {
        return Err(Error::Wedge(format!(
            "a line tied {at} m up to an anchor {distance} m off"
        )));
    }
    if margin.is_nan() || margin < 1.0 {
        return Err(Error::Wedge(format!("a margin of {margin}")));
    }
    let behind = (hinge_forward(plan) - balance.forward).max(0.0);
    let angle = (at / distance).atan();
    // the line's level part turns the tree about the hinge; its downward part acts near
    // the hinge and is left out
    let tension = margin * weight(balance.mass) * behind / (at * angle.cos());
    Ok(Pull {
        angle: angle.to_degrees(),
        tension,
        clear: distance >= 1.5 * tree_height,
    })
}
