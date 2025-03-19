//! Crane picks: whether a piece is within the crane's chart at the radius it is picked
//! and landed at.
//!
//! A load chart gives the crane's capacity at a list of radii, falling as the radius
//! grows. It is read at the next radius listed at or beyond the one wanted, never between
//! two, which is how a crane driver reads it. The pick is the piece and everything
//! hanging under the hook: the hook block, slings and shackles. A green weight is a guess,
//! so a margin goes on top of it.

use crate::error::{Error, Result};

/// A crane's load chart in one configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// radii in metres and capacities in tonnes, by rising radius
    points: Vec<(f64, f64)>,
}

impl Chart {
    pub fn new(points: &[(f64, f64)]) -> Result<Chart> {
        let mut pts = points.to_vec();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if pts.is_empty() {
            return Err(Error::Crane("a chart with nothing on it".into()));
        }
        for &(r, c) in &pts {
            if r.is_nan() || r <= 0.0 || c.is_nan() || c <= 0.0 {
                return Err(Error::Crane(format!("{c} t at {r} m on a chart")));
            }
        }
        for w in pts.windows(2) {
            if w[0].0 == w[1].0 {
                return Err(Error::Crane(format!("two capacities at {} m", w[0].0)));
            }
            if w[1].1 > w[0].1 {
                return Err(Error::Crane(format!(
                    "the chart rises from {} t at {} m to {} t at {} m",
                    w[0].1, w[0].0, w[1].1, w[1].0
                )));
            }
        }
        Ok(Chart { points: pts })
    }

    /// Reads a chart written as radius:tonnes pairs, such as "3:12, 6:7.5, 10:4".
    pub fn parse(text: &str) -> Result<Chart> {
        let mut pts = Vec::new();
        for pair in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (r, c) = pair
                .split_once(':')
                .ok_or_else(|| Error::Crane(format!("{pair:?} is not radius:tonnes")))?;
            let num = |s: &str| {
                s.trim()
                    .parse::<f64>()
                    .map_err(|_| Error::Crane(format!("{pair:?} is not radius:tonnes")))
            };
            pts.push((num(r)?, num(c)?));
        }
        Chart::new(&pts)
    }

    /// The capacity at a radius, tonnes, and None beyond the chart's reach.
    pub fn capacity(&self, radius: f64) -> Option<f64> {
        self.points
            .iter()
            .find(|p| p.0 >= radius - 1e-9)
            .map(|p| p.1)
    }

    /// The furthest radius on the chart.
    pub fn reach(&self) -> f64 {
        self.points.last().map(|p| p.0).unwrap_or(0.0)
    }
}

/// How hard a pick works the crane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// within three quarters of the chart
    Routine,
    /// past three quarters: planned and supervised as a critical lift
    Critical,
    /// past the chart, or beyond its reach
    Refused,
}

/// A pick worked out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pick {
    /// the pick with the margin, tonnes
    pub tonnes: f64,
    /// the chart at the radius, tonnes; None beyond its reach
    pub capacity: Option<f64>,
    /// the pick as a percentage of the chart
    pub percent: Option<f64>,
    pub grade: Grade,
}

/// Works out a pick of a piece of `mass` kg with `rigging` kg under the hook, at a radius,
/// with a margin as a fraction on the piece's guessed weight.
pub fn pick(chart: &Chart, mass: f64, rigging: f64, margin: f64, radius: f64) -> Result<Pick> {
    if mass.is_nan() || mass <= 0.0 || rigging.is_nan() || rigging < 0.0 {
        return Err(Error::Crane(format!(
            "a piece of {mass} kg with {rigging} kg of rigging"
        )));
    }
    if margin.is_nan() || margin < 0.0 {
        return Err(Error::Crane(format!("a margin of {margin}")));
    }
    let tonnes = (mass * (1.0 + margin) + rigging) / 1000.0;
    let capacity = chart.capacity(radius);
    let percent = capacity.map(|c| 100.0 * tonnes / c);
    let grade = match percent {
        Some(p) if p <= 75.0 => Grade::Routine,
        Some(p) if p <= 100.0 => Grade::Critical,
        _ => Grade::Refused,
    };
    Ok(Pick {
        tonnes,
        capacity,
        percent,
        grade,
    })
}

/// The radius from the crane's centre of rotation to a point, both as east and north
/// positions on the site in metres.
pub fn radius(crane: (f64, f64), point: (f64, f64)) -> f64 {
    (point.0 - crane.0).hypot(point.1 - crane.1)
}
