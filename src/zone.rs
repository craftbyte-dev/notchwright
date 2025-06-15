//! Where a felled tree can land and who and what must be out of the way.
//!
//! Anyone not felling stays two tree lengths off. The tree itself lands within a swath
//! about its line of fall, as long as the stem and half the crown, a few degrees either
//! side for the error of the cut; anything standing in that swath is in its way. The
//! feller steps back along one of two escape routes, 45 degrees either side of the line
//! straight back from the fall.

use crate::error::{Error, Result};

/// Something near the tree: a building, a fence, a line, a road.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub name: String,
    /// its bearing and distance from the stump, degrees and m
    pub bearing: f64,
    pub distance: f64,
    /// its width across the line from the stump, m
    pub width: f64,
}

/// Where the tree can land.
#[derive(Debug, Clone, PartialEq)]
pub struct Zone {
    /// the line of fall, degrees
    pub fall: f64,
    /// how far the tree reaches along it, m: the stem and half the crown
    pub reach: f64,
    /// the bearings either side of the fall line the tree can land between
    pub left: f64,
    pub right: f64,
    /// the radius everyone but the feller stays outside, m
    pub keep_off: f64,
    /// the two escape routes, bearings back from the stump
    pub escape: [f64; 2],
}

/// A bearing put in the range 0 to 360.
pub fn bearing(b: f64) -> f64 {
    let r = b.rem_euclid(360.0);
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

/// The angle from one bearing to another, from -180 to 180, clockwise positive.
pub fn turn(from: f64, to: f64) -> f64 {
    let d = bearing(to - from);
    if d > 180.0 {
        d - 360.0
    } else {
        d
    }
}

impl Zone {
    /// The zone of a tree with a stem of a length and a crown of a spread, felled on a
    /// bearing to within `error` degrees either side.
    pub fn new(fall: f64, stem: f64, crown_spread: f64, error: f64) -> Result<Zone> {
        if stem.is_nan() || stem <= 0.0 || crown_spread.is_nan() || crown_spread < 0.0 {
            return Err(Error::Zone(format!(
                "a stem {stem} m long with a crown {crown_spread} m across"
            )));
        }
        if error.is_nan() || !(0.0..90.0).contains(&error) {
            return Err(Error::Zone(format!("an error of {error} degrees")));
        }
        let fall = bearing(fall);
        let back = fall + 180.0;
        Ok(Zone {
            fall,
            reach: stem + crown_spread / 2.0,
            left: bearing(fall - error),
            right: bearing(fall + error),
            keep_off: 2.0 * stem,
            escape: [bearing(back - 45.0), bearing(back + 45.0)],
        })
    }

    /// The same zone about another line of fall.
    pub fn turned(&self, fall: f64) -> Zone {
        let half = turn(self.left, self.right) / 2.0;
        let fall = bearing(fall);
        let back = fall + 180.0;
        Zone {
            fall,
            left: bearing(fall - half),
            right: bearing(fall + half),
            escape: [bearing(back - 45.0), bearing(back + 45.0)],
            ..self.clone()
        }
    }

    /// Whether the tree can land on a target: it stands within reach, and some part of its
    /// width lies inside the swath, the crown's half spread counting at its end.
    pub fn hits(&self, t: &Target) -> bool {
        if t.distance > self.reach {
            return false;
        }
        let half_width = (t.width / 2.0).atan2(t.distance.max(1e-9)).to_degrees();
        let half_swath = turn(self.left, self.right) / 2.0;
        turn(self.fall, t.bearing).abs() <= half_swath + half_width
    }

    /// Whether a target stands inside the radius everyone keeps off.
    pub fn inside_keep_off(&self, t: &Target) -> bool {
        t.distance < self.keep_off
    }

    /// The targets the tree can land on.
    pub fn in_the_way<'a>(&self, targets: &'a [Target]) -> Vec<&'a Target> {
        targets.iter().filter(|t| self.hits(t)).collect()
    }

    /// The clearest line of fall within `freedom` degrees of the one planned, in whole
    /// degrees: the one whose nearest target lies furthest round from it.
    pub fn clearest(&self, targets: &[Target], freedom: f64) -> f64 {
        let half = turn(self.left, self.right) / 2.0;
        let mut best = (self.fall, f64::NEG_INFINITY);
        let steps = freedom.max(0.0).floor() as i64;
        // nearest the planned line first, so of lines as clear as each other the least
        // turned is kept
        let order = std::iter::once(0).chain((1..=steps).flat_map(|k| [-k, k]));
        for d in order {
            let zone = self.turned(self.fall + d as f64);
            let fall = zone.fall;
            let margin = targets
                .iter()
                .filter(|t| t.distance <= self.reach)
                .map(|t| {
                    turn(fall, t.bearing).abs()
                        - half
                        - (t.width / 2.0).atan2(t.distance.max(1e-9)).to_degrees()
                })
                .fold(f64::INFINITY, f64::min);
            let clear = !targets.iter().any(|t| zone.hits(t));
            let score = if clear { margin } else { margin - 1000.0 };
            if score > best.1 + 1e-9 {
                best = (fall, score);
            }
        }
        best.0
    }
}

/// How far along an escape route a feller must be able to go, unless a job says, m.
pub const ESCAPE: f64 = 6.0;

impl Zone {
    /// The targets in the way of an escape route: within twenty degrees of it and `clear`
    /// metres of the stump, where the feller has to get past them as the tree goes.
    pub fn blocking<'a>(&self, route: usize, targets: &'a [Target], clear: f64) -> Vec<&'a Target> {
        let b = self.escape[route.min(1)];
        targets
            .iter()
            .filter(|t| {
                let half_width = (t.width / 2.0).atan2(t.distance.max(1e-9)).to_degrees();
                t.distance <= clear && turn(b, t.bearing).abs() <= 20.0 + half_width
            })
            .collect()
    }
}

/// The slope past which a felled stem may slide or roll downhill, or kick back off the
/// stump uphill, degrees.
pub const STEEP: f64 = 10.0;

impl Zone {
    /// The zone on ground that falls `slope` degrees along the line of fall, downhill
    /// positive: felled downhill a stem can slide and roll, so the ring everyone keeps
    /// outside grows by a tree length for every thirty degrees of slope.
    pub fn on_slope(&self, slope: f64) -> Zone {
        let mut z = self.clone();
        if slope > 0.0 {
            z.keep_off += self.reach * slope / 30.0;
        }
        z
    }
}

/// What a slope along the line of fall asks of the feller, downhill positive.
pub fn slope_notes(slope: f64) -> Vec<String> {
    if slope > STEEP {
        vec![format!(
            "felled {slope:.0} deg downhill the stem may slide or roll; keep everyone off the slope below it"
        )]
    } else if slope < -STEEP {
        vec![format!(
            "felled {:.0} deg uphill the butt may kick back off the stump; stand well to the side as it goes",
            -slope
        )]
    } else {
        Vec::new()
    }
}
