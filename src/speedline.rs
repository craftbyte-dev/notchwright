//! A speedline: a rope strung tight from high in the tree to an anchor on the ground,
//! that pieces slide down on a pulley to where they are wanted, over whatever is beneath.
//!
//! A piece on the line pulls it down into a sag. The line stretches as it sags, and its
//! tension rises from what it was pulled up to; the piece hangs where the two halves of
//! the line, pulling along their own slopes, hold its weight. The sag that satisfies both
//! is found by halving. The line's own weight is left out, and the piece is taken to hang
//! square below the chord between the anchors.

use crate::error::{Error, Result};
use crate::rope::Rope;
use crate::units::weight;

/// A speedline between two anchors.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub rope: &'static Rope,
    /// how far apart the anchors stand across the ground, and how far the top one is
    /// above the bottom one, m
    pub span: f64,
    pub fall: f64,
    /// the tension the line is pulled to before a piece goes on, kN
    pub pretension: f64,
}

/// A piece on the line at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sag {
    /// how far along the line from the top, as a fraction
    pub at: f64,
    /// how far the piece pulls the line below the straight chord, m
    pub sag: f64,
    /// the tension in the line, kN
    pub tension: f64,
}

impl Line {
    /// The straight distance between the anchors.
    pub fn chord(&self) -> f64 {
        self.span.hypot(self.fall)
    }

    fn check(&self) -> Result<()> {
        if self.span.is_nan() || self.span <= 0.0 || self.fall.is_nan() || self.fall < 0.0 {
            return Err(Error::Speedline(format!(
                "anchors {} m apart with {} m between their heights",
                self.span, self.fall
            )));
        }
        if self.pretension.is_nan() || self.pretension < 0.0 {
            return Err(Error::Speedline(format!(
                "a pretension of {} kN",
                self.pretension
            )));
        }
        Ok(())
    }

    /// The sag and tension with a piece of a mass at a fraction of the way down.
    pub fn sag(&self, mass: f64, at: f64) -> Result<Sag> {
        self.check()?;
        if mass.is_nan() || mass <= 0.0 {
            return Err(Error::Speedline(format!("a piece of {mass} kg")));
        }
        if at.is_nan() || at <= 0.0 || at >= 1.0 {
            return Err(Error::Speedline(format!("a piece {at} of the way down")));
        }
        let c = self.chord();
        // only the part of the weight square to the chord sags the line
        let w = weight(mass) * self.span / c;
        let (a, b) = (at * c, (1.0 - at) * c);
        let ea = self.rope.stiffness();
        let tension = |s: f64| {
            let stretched = a.hypot(s) + b.hypot(s);
            self.pretension + ea * (stretched - c) / c
        };
        // the line holds up what it pulls up with along its two slopes
        let holds = |s: f64| tension(s) * (s / a.hypot(s) + s / b.hypot(s));
        let (mut lo, mut hi) = (0.0, c);
        for _ in 0..200 {
            let mid = (lo + hi) / 2.0;
            if holds(mid) < w {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let sag = (lo + hi) / 2.0;
        Ok(Sag {
            at,
            sag,
            tension: tension(sag),
        })
    }

    /// The worst place for a piece: the one with the most tension, found along the line.
    pub fn worst(&self, mass: f64) -> Result<Sag> {
        let mut worst = self.sag(mass, 0.5)?;
        for i in 1..20 {
            let s = self.sag(mass, i as f64 / 20.0)?;
            if s.tension > worst.tension {
                worst = s;
            }
        }
        Ok(worst)
    }
}
