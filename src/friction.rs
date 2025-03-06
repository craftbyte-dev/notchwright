//! Friction in a lowering system, by the capstan equation: a rope wrapped round a post
//! holds a load e^(mu theta) times the pull on its free end, mu the friction between
//! rope and post and theta the angle it is wrapped through in radians.
//!
//! A piece is lowered on a line that runs up from it to the rigging point, a block or a
//! natural crotch, and down to a lowering device on the stem, a bollard the ground worker
//! takes wraps round. The friction at the crotch and at the device both help the ground
//! worker; a block lets the rope run nearly free.

use crate::error::{Error, Result};
use std::f64::consts::PI;

/// Rope on smooth aluminium, as on a lowering device's bollard.
pub const ALUMINIUM: f64 = 0.25;
/// Rope over bark, as in a natural crotch.
pub const BARK: f64 = 0.4;

/// What the rope from the load bends round at the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Redirect {
    /// a rigging block whose sheave runs with an efficiency, 0.9 or so
    Block { efficiency: f64 },
    /// a natural crotch the rope runs through, at a friction, bending through degrees
    Crotch { friction: f64, angle: f64 },
}

impl Redirect {
    /// How many times the tension on the load's side is the tension on the far side,
    /// while the load is lowered and the rope runs towards it.
    pub fn ratio(&self) -> Result<f64> {
        match *self {
            Redirect::Block { efficiency } => {
                if efficiency.is_nan() || efficiency <= 0.0 || efficiency > 1.0 {
                    return Err(Error::Friction(format!("a block {efficiency} efficient")));
                }
                Ok(1.0 / efficiency)
            }
            Redirect::Crotch { friction, angle } => capstan(friction, angle.to_radians()),
        }
    }
}

/// The capstan ratio e^(mu theta) for a friction and an angle of wrap in radians.
pub fn capstan(friction: f64, wrap: f64) -> Result<f64> {
    if friction.is_nan() || !(0.0..=1.5).contains(&friction) {
        return Err(Error::Friction(format!("a friction of {friction}")));
    }
    if wrap.is_nan() || !(0.0..=40.0 * PI).contains(&wrap) {
        return Err(Error::Friction(format!("a wrap of {wrap} radians")));
    }
    Ok((friction * wrap).exp())
}

/// A lowering device with a number of full wraps round it, at a friction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Device {
    pub wraps: f64,
    pub friction: f64,
}

impl Device {
    pub fn ratio(&self) -> Result<f64> {
        capstan(self.friction, self.wraps * 2.0 * PI)
    }
}

/// The tensions round a lowering system holding a load.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tensions {
    /// on the leg down to the load, kN
    pub load: f64,
    /// on the leg from the rigging point down to the device
    pub fall: f64,
    /// what the ground worker holds on the tail of the device
    pub hold: f64,
}

/// The tensions with a load on the line, as the ground worker lets it run.
pub fn tensions(load: f64, redirect: Redirect, device: Device) -> Result<Tensions> {
    if load.is_nan() || load < 0.0 {
        return Err(Error::Friction(format!("a load of {load} kN")));
    }
    let fall = load / redirect.ratio()?;
    let hold = fall / device.ratio()?;
    Ok(Tensions { load, fall, hold })
}

/// The fewest full wraps that bring the ground worker's hold down to `hand` kN for a
/// load, with the friction of the redirect counted, and None when no sensible number of
/// wraps will.
pub fn wraps_needed(
    load: f64,
    hand: f64,
    redirect: Redirect,
    friction: f64,
) -> Result<Option<u32>> {
    if hand.is_nan() || hand <= 0.0 {
        return Err(Error::Friction(format!("a hold of {hand} kN")));
    }
    for n in 0..=10u32 {
        let t = tensions(
            load,
            redirect,
            Device {
                wraps: n as f64,
                friction,
            },
        )?;
        if t.hold <= hand {
            return Ok(Some(n));
        }
    }
    Ok(None)
}
