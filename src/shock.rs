//! The shock of catching a falling piece on a rope.
//!
//! A piece cut free falls until the rope comes tight, then the rope stretches until it
//! has taken all the energy of the fall. Taking the rope as a spring of stiffness k, the
//! force that stretches it by its own length over its length in use, a weight W caught
//! after falling h comes to rest at a peak tension
//!
//!   F = W (1 + sqrt(1 + 2 k h / W))
//!
//! so that even a piece caught with no drop at all, let go on a tight line, pulls twice
//! its weight. The rope's stiffness falls as more of it is in use, which is why the same
//! drop on a long line is gentler than on a short one: what matters is the drop over the
//! length, the fall factor. Friction letting the rope run in the device softens this
//! further, and is left out.

use crate::error::{Error, Result};
use crate::rope::Rope;
use crate::units::weight;

/// A piece caught on a rope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Catch {
    /// the piece's weight, kN
    pub weight: f64,
    /// the peak tension in the line, kN
    pub peak: f64,
    /// the peak over the weight
    pub factor: f64,
    /// how far the rope stretches at the peak, m
    pub stretch: f64,
    /// the drop over the rope's length in use
    pub fall_factor: f64,
}

/// The catch of a piece of `mass` kg falling `drop` metres onto `length` metres of rope.
pub fn catch(mass: f64, drop: f64, rope: &Rope, length: f64) -> Result<Catch> {
    if mass.is_nan() || mass <= 0.0 {
        return Err(Error::Shock(format!("a piece of {mass} kg")));
    }
    if drop.is_nan() || drop < 0.0 {
        return Err(Error::Shock(format!("a drop of {drop} m")));
    }
    if length.is_nan() || length <= 0.0 {
        return Err(Error::Shock(format!("{length} m of rope")));
    }
    let w = weight(mass);
    // kN per metre of stretch
    let k = rope.stiffness() / length;
    let peak = w * (1.0 + (1.0 + 2.0 * k * drop / w).sqrt());
    Ok(Catch {
        weight: w,
        peak,
        factor: peak / w,
        stretch: peak / k,
        fall_factor: drop / length,
    })
}

/// How far a piece falls before the rope comes tight: tied `above` metres above the
/// rigging point it falls that far down to it and as far again below, then the slack;
/// tied below it, the slack alone.
pub fn drop(above: f64, slack: f64) -> f64 {
    2.0 * above.max(0.0) + slack.max(0.0)
}

/// The heaviest piece that may be caught after a drop on a length of rope so that the
/// peak stays within a limit, kg, found by halving.
pub fn heaviest(limit: f64, drop: f64, rope: &Rope, length: f64) -> Result<f64> {
    if limit.is_nan() || limit <= 0.0 {
        return Err(Error::Shock(format!("a limit of {limit} kN")));
    }
    let peak = |m: f64| catch(m, drop, rope, length).map(|c| c.peak);
    // a piece caught with no drop pulls twice its weight, so none can be heavier than
    // the mass weighing half the limit
    let (mut lo, mut hi) = (0.0, limit / 2.0 / weight(1.0));
    if peak(hi)? <= limit {
        return Ok(hi);
    }
    for _ in 0..100 {
        let mid = (lo + hi) / 2.0;
        if mid <= 0.0 || peak(mid)? <= limit {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// A piece caught by a line that runs once it is pulled past a tension, as a ground worker
/// lets a heavy piece run through the device to take the shock out of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub catch: Catch,
    /// how far the line runs before the piece stops, m; nought when it never slips
    pub run: f64,
}

/// The catch of a piece on a line that slips at `slip` kN: the peak is the lesser of the
/// elastic peak and the slip, and the work the line does running takes the rest of the
/// energy of the fall.
pub fn let_run(mass: f64, drop: f64, rope: &Rope, length: f64, slip: f64) -> Result<Run> {
    let elastic = catch(mass, drop, rope, length)?;
    if slip.is_nan() || elastic.peak <= slip {
        return Ok(Run {
            catch: elastic,
            run: 0.0,
        });
    }
    let w = elastic.weight;
    if slip <= w {
        return Err(Error::Shock(format!(
            "the line slips at {slip:.2} kN, under the piece's own {w:.2} kN: it would run away"
        )));
    }
    let k = rope.stiffness() / length;
    let x = slip / k;
    // all the energy of the fall and the stretch, less what the stretched rope holds,
    // goes into the line running against the slip, with the piece's weight still on it
    let run = (w * (drop + x) - 0.5 * k * x * x) / (slip - w);
    Ok(Run {
        catch: Catch {
            peak: slip,
            factor: slip / w,
            stretch: x,
            ..elastic
        },
        run: run.max(0.0),
    })
}
