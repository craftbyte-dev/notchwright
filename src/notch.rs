//! The felling notch, the hinge it leaves and the back cut behind it.
//!
//! The notch is cut on the side the tree is to fall, two cuts meeting in a straight line
//! across the stem, the apex. The back cut comes in from behind towards the apex but
//! stops short, leaving the hinge: a strip of uncut fibre the width of the stem that
//! holds the tree on line as it falls and lets go only when the notch closes. The wider
//! the notch opens, the further the tree falls under the hinge's control.

use crate::error::{Error, Result};

/// The shape of the notch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// the top cut steep and the bottom cut rising, 70 degrees or more between them, with
    /// the back cut level with the apex: the hinge holds nearly to the ground
    OpenFace,
    /// a 45 degree top cut onto a level bottom cut, the back cut a little above the apex
    Conventional,
    /// a level top cut onto a bottom cut rising at 45 degrees, which keeps the butt square
    /// and the timber, the back cut a little above the apex
    Humboldt,
}

impl Kind {
    /// The angles of the top cut down from level and the bottom cut up from level, the
    /// usual figures for each notch.
    pub fn angles(self) -> (f64, f64) {
        match self {
            Kind::OpenFace => (55.0, 25.0),
            Kind::Conventional => (45.0, 0.0),
            Kind::Humboldt => (0.0, 45.0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::OpenFace => "open face",
            Kind::Conventional => "conventional",
            Kind::Humboldt => "humboldt",
        }
    }

    pub fn parse(name: &str) -> Result<Kind> {
        match name.trim().to_lowercase().replace(['-', '_'], " ").as_str() {
            "open face" | "open" => Ok(Kind::OpenFace),
            "conventional" => Ok(Kind::Conventional),
            "humboldt" => Ok(Kind::Humboldt),
            other => Err(Error::Notch(format!(
                "{other:?} is not open face, conventional or humboldt"
            ))),
        }
    }
}

/// What to cut, worked out from the stem's diameter where it is cut.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub kind: Kind,
    /// the stem's diameter at the cut, m
    pub diameter: f64,
    /// how far the notch reaches in, m, square to the face
    pub depth: f64,
    /// the angles of the top and bottom cuts from level, degrees
    pub top: f64,
    pub bottom: f64,
    /// the lengths of the two cuts along their slope, m
    pub top_cut: f64,
    pub bottom_cut: f64,
    /// the height of the notch's mouth on the face, m
    pub opening: f64,
    /// the hinge left between the apex and the back cut: its thickness and its length
    /// across the stem, m
    pub hinge: f64,
    pub hinge_length: f64,
    /// how far the back cut reaches in from behind, m
    pub back_cut: f64,
    /// how far above the apex the back cut runs, m: the step that stops the butt sliding
    /// back off the stump
    pub step: f64,
}

/// The fractions of the diameter a notch is sized by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// the notch's depth, a fifth to a third of the diameter
    pub depth: f64,
    /// the hinge's thickness, about a tenth
    pub hinge: f64,
    /// the step of a conventional or humboldt back cut above the apex, about a tenth
    pub step: f64,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            depth: 0.25,
            hinge: 0.1,
            step: 0.1,
        }
    }
}

impl Plan {
    /// The notch of a kind for a stem of a diameter, sized by the rules, with the cuts at
    /// the kind's usual angles.
    pub fn new(kind: Kind, diameter: f64, rules: Rules) -> Result<Plan> {
        let (top, bottom) = kind.angles();
        Plan::with_angles(kind, diameter, rules, top, bottom)
    }

    /// The notch with its cuts at given angles from level.
    pub fn with_angles(
        kind: Kind,
        diameter: f64,
        rules: Rules,
        top: f64,
        bottom: f64,
    ) -> Result<Plan> {
        let bad = |m: String| Err(Error::Notch(m));
        if diameter.is_nan() || diameter <= 0.0 {
            return bad(format!("a stem {diameter} m through"));
        }
        for (name, f) in [
            ("depth", rules.depth),
            ("hinge", rules.hinge),
            ("step", rules.step),
        ] {
            if f.is_nan() || !(0.0..1.0).contains(&f) {
                return bad(format!("a {name} of {f} of the diameter"));
            }
        }
        if rules.depth + rules.hinge >= 1.0 {
            return bad("the notch and the hinge take the whole stem".into());
        }
        for a in [top, bottom] {
            if a.is_nan() || !(0.0..90.0).contains(&a) {
                return bad(format!("a cut at {a} degrees from level"));
            }
        }
        if top + bottom <= 0.0 {
            return bad("the two cuts of the notch are the same cut".into());
        }
        let depth = rules.depth * diameter;
        let r = diameter / 2.0;
        let from_centre = r - depth;
        let step = if kind == Kind::OpenFace {
            0.0
        } else {
            rules.step * diameter
        };
        let hinge = rules.hinge * diameter;
        Ok(Plan {
            kind,
            diameter,
            depth,
            top,
            bottom,
            top_cut: depth / top.to_radians().cos(),
            bottom_cut: depth / bottom.to_radians().cos(),
            opening: depth * (top.to_radians().tan() + bottom.to_radians().tan()),
            hinge,
            // the hinge runs along the apex, a chord of the stem
            hinge_length: 2.0 * (r * r - from_centre * from_centre).max(0.0).sqrt(),
            back_cut: diameter - depth - hinge,
            step,
        })
    }

    /// The angle the tree falls through before the notch closes and the hinge breaks.
    pub fn closes_at(&self) -> f64 {
        self.top + self.bottom
    }

    /// What is out of the ordinary about the plan, to look at before cutting.
    pub fn warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        let d = self.depth / self.diameter;
        if d < 0.2 {
            out.push(format!(
                "a notch {:.0}% of the diameter deep is shallow, leaving a short hinge",
                d * 100.0
            ));
        } else if d > 1.0 / 3.0 {
            out.push(format!(
                "a notch {:.0}% of the diameter deep is past a third and weakens the stem",
                d * 100.0
            ));
        }
        let h = self.hinge / self.diameter;
        if h < 0.05 {
            out.push(format!(
                "a hinge {:.0}% of the diameter thick may break before the notch closes",
                h * 100.0
            ));
        } else if h > 0.15 {
            out.push(format!(
                "a hinge {:.0}% of the diameter thick will be hard to break and may split the stem",
                h * 100.0
            ));
        }
        if self.kind == Kind::OpenFace && self.closes_at() < 70.0 {
            out.push(format!(
                "an open face notch closing at {:.0} degrees lets go of the tree early; open it to 70",
                self.closes_at()
            ));
        }
        out
    }
}

/// How the back cut is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BackCut {
    /// in from behind straight towards the hinge
    Straight,
    /// the bar bored through behind the hinge and drawn back, leaving a strap of wood at
    /// the back that holds the tree until it is cut last, from outside, standing clear;
    /// the strap's width, m
    BoreAndStrap { strap: f64 },
}

/// The back cut for a tree whose weight stands `forward` metres in front of the stump at
/// `height` metres up, cut to a plan. Past ten degrees of forward lean, or five in wood
/// that splits, a straight back cut frees the tree before the hinge is formed and it
/// splits up the stem.
pub fn back_cut(plan: &Plan, forward: f64, height: f64, splits: bool) -> BackCut {
    let lean = forward.atan2(height.max(1e-9)).to_degrees();
    let limit = if splits { 5.0 } else { 10.0 };
    if lean > limit {
        BackCut::BoreAndStrap {
            strap: 0.1 * plan.diameter,
        }
    } else {
        BackCut::Straight
    }
}

/// The hinge tapered for a tree whose weight stands `side` metres off the line of fall:
/// thicker on the side away from the lean, which holds it on line, and thinner on the
/// side it leans to. The taper grows with the lean, to half as thick again and half as
/// thin when the weight is a quarter of the diameter off the line or more. Returns the
/// hinge's thickness on the side away from the lean and on the side towards it, m.
pub fn tapered_hinge(plan: &Plan, side: f64) -> (f64, f64) {
    let share = (side.abs() / plan.diameter * 2.0).min(0.5);
    (plan.hinge * (1.0 + share), plan.hinge * (1.0 - share))
}
