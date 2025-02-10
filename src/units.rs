//! Quantities as people write them on a job sheet: "18 m", "60ft", "14in", "850 kg",
//! "1.2 t", "32 kN", "7200 lbf", "35 deg" or "70%" for a slope. Each kind has a base unit
//! the rest of the crate works in, and a bare number is taken in it.

use std::fmt;

/// Standard gravity, m/s2: what turns a mass in kg into a weight in N.
pub const GRAVITY: f64 = 9.806_65;

/// What a quantity measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// metres
    Length,
    /// kilograms
    Mass,
    /// kilonewtons
    Force,
    /// degrees; a slope written as a percentage is turned into its angle
    Angle,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Length => "length",
            Kind::Mass => "mass",
            Kind::Force => "force",
            Kind::Angle => "angle",
        }
    }

    fn factor(self, unit: &str) -> Option<f64> {
        let f = match (self, unit) {
            (Kind::Length, "" | "m") => 1.0,
            (Kind::Length, "mm") => 0.001,
            (Kind::Length, "cm") => 0.01,
            (Kind::Length, "ft" | "'") => 0.3048,
            (Kind::Length, "in" | "\"") => 0.0254,
            (Kind::Mass, "" | "kg") => 1.0,
            (Kind::Mass, "t" | "tonne" | "tonnes") => 1000.0,
            (Kind::Mass, "lb" | "lbs") => 0.453_592_37,
            (Kind::Force, "" | "kn") => 1.0,
            (Kind::Force, "n") => 0.001,
            (Kind::Force, "lbf") => 0.453_592_37 * GRAVITY / 1000.0,
            (Kind::Force, "kgf") => GRAVITY / 1000.0,
            (Kind::Force, "tf") => GRAVITY,
            (Kind::Angle, "" | "deg" | "°") => 1.0,
            (Kind::Angle, "rad") => 180.0 / std::f64::consts::PI,
            _ => return None,
        };
        Some(f)
    }
}

/// A quantity that could not be read.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitError {
    pub text: String,
    pub kind: Kind,
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a {}", self.text, self.kind.name())
    }
}

impl std::error::Error for UnitError {}

/// Reads a quantity of the given kind into its base unit.
pub fn parse(text: &str, kind: Kind) -> Result<f64, UnitError> {
    let fail = || UnitError {
        text: text.to_string(),
        kind,
    };
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return Err(fail());
    }
    if kind == Kind::Length {
        if let Some(v) = feet_and_inches(&t) {
            return v.ok_or_else(fail);
        }
    }
    let (value, unit) = split(&t).ok_or_else(fail)?;
    if kind == Kind::Angle && unit == "%" {
        // a slope of 100% rises one in one, 45 degrees
        return Ok((value / 100.0).atan().to_degrees());
    }
    let factor = kind.factor(unit).ok_or_else(fail)?;
    let v = value * factor;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(fail())
    }
}

/// Splits a number from the unit after it, as "12.5" and "mm".
fn split(t: &str) -> Option<(f64, &str)> {
    let bytes = t.as_bytes();
    let mut end = 0;
    while end < bytes.len() {
        let c = bytes[end];
        let exponent = (c == b'e')
            && end > 0
            && bytes
                .get(end + 1)
                .is_some_and(|n| n.is_ascii_digit() || *n == b'-' || *n == b'+');
        if c.is_ascii_digit()
            || c == b'.'
            || exponent
            || ((c == b'-' || c == b'+') && (end == 0 || bytes[end - 1] == b'e'))
        {
            end += 1;
        } else {
            break;
        }
    }
    let value: f64 = t[..end].parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some((value, t[end..].trim()))
}

/// Reads "12ft 6in" or "12' 6\"": feet and then inches, each half a single quantity, so
/// the halves are never taken for another pair. None when the text is not of that form.
fn feet_and_inches(t: &str) -> Option<Option<f64>> {
    let (feet, rest) = t.split_once("ft").or_else(|| t.split_once('\''))?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let inches = rest.strip_suffix("in").or_else(|| rest.strip_suffix('"'));
    let read = || {
        let inches = inches?.trim();
        let (f, fu) = split(feet.trim())?;
        let (i, iu) = split(inches)?;
        if !fu.is_empty() || !iu.is_empty() || inches.starts_with(['-', '+']) {
            return None;
        }
        let v = f.abs() * 0.3048 + i * 0.0254;
        Some(if f.is_sign_negative() { -v } else { v })
    };
    Some(read())
}

/// A length to the centimetre, as a climber would call it out.
pub fn metres(v: f64) -> String {
    format!("{:.2} m", tidy(v, 2))
}

/// A short length in whole millimetres, for a notch or a hinge.
pub fn millimetres(v: f64) -> String {
    format!("{:.0} mm", tidy(v * 1000.0, 0))
}

/// A mass to the kilogram.
pub fn kilograms(v: f64) -> String {
    format!("{:.0} kg", tidy(v, 0))
}

/// A force to a tenth of a kilonewton.
pub fn kilonewtons(v: f64) -> String {
    format!("{:.1} kN", tidy(v, 1))
}

/// An angle to a tenth of a degree.
pub fn degrees(v: f64) -> String {
    format!("{:.1} deg", tidy(v, 1))
}

/// The weight of a mass in kg, kN.
pub fn weight(mass: f64) -> f64 {
    mass * GRAVITY / 1000.0
}

/// Rounds away a negative nought, which would print as "-0".
fn tidy(v: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    if (v * scale).round() == 0.0 {
        0.0
    } else {
        v
    }
}
