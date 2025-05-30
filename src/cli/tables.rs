//! The reference commands: the ropes and knots known, and one catch worked out from the
//! command line without a job file.

use super::OK;
use crate::error::{Error, Result};
use crate::knots;
use crate::rope::{self, DYNAMIC, STATIC};
use crate::shock;
use crate::units::{self, kilonewtons, metres, millimetres, Kind};
use std::io::Write;

pub fn ropes(out: &mut dyn Write, json: bool) -> Result<i32> {
    if json {
        let rows: Vec<serde_json::Value> = rope::ALL
            .iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.id, "name": r.name, "diameter": r.diameter, "mbs": r.mbs,
                    "stretch": r.stretch, "mass": r.mass, "stiffness": r.stiffness(),
                })
            })
            .collect();
        say!(out, "{}", crate::report::json(&rows)?);
        return Ok(OK);
    }
    say!(
        out,
        "{:<8} {:<32} {:>8} {:>8} {:>8} {:>8} {:>7}",
        "rope",
        "",
        "mbs",
        "wll 5:1",
        "wll 10:1",
        "stretch",
        "kg/m"
    );
    for r in rope::ALL {
        say!(
            out,
            "{:<8} {:<32} {:>8} {:>8} {:>8} {:>7.1}% {:>7.2}",
            r.id,
            r.name,
            kilonewtons(r.mbs),
            kilonewtons(r.wll(STATIC, 1.0)?),
            kilonewtons(r.wll(DYNAMIC, 1.0)?),
            r.stretch * 100.0,
            r.mass
        );
    }
    say!(out, "stretch is at a tenth of the breaking strength");
    Ok(OK)
}

pub fn knots(out: &mut dyn Write) -> Result<i32> {
    say!(out, "{:<26} {:>6}", "knot", "keeps");
    for k in knots::ALL {
        say!(out, "{:<26} {:>5.0}%", k.name, k.efficiency * 100.0);
    }
    say!(
        out,
        "bent over a pin a rope keeps 1 - 0.5 / sqrt(pin / rope)"
    );
    for ratio in [1.0, 4.0, 8.0, 16.0] {
        say!(
            out,
            "  a pin {ratio:>2} times the rope {:>5.0}%",
            knots::bend(ratio)? * 100.0
        );
    }
    Ok(OK)
}

pub fn shock(
    out: &mut dyn Write,
    mass: &str,
    drop: &str,
    rope_id: &str,
    length: &str,
) -> Result<i32> {
    let m = units::parse(mass, Kind::Mass)?;
    let d = units::parse(drop, Kind::Length)?;
    let l = units::parse(length, Kind::Length)?;
    let r = rope::lookup(rope_id)?;
    let c = shock::catch(m, d, r, l)?;
    say!(
        out,
        "{} falling {} onto {} of {}",
        units::kilograms(m),
        metres(d),
        metres(l),
        r.name
    );
    say!(out, "weight      {}", kilonewtons(c.weight));
    say!(
        out,
        "peak        {}, {:.1} times the weight",
        kilonewtons(c.peak),
        c.factor
    );
    say!(out, "stretch     {}", millimetres(c.stretch));
    say!(out, "fall factor {:.2}", c.fall_factor);
    let wll = r.wll(DYNAMIC, 1.0)?;
    if c.peak > wll {
        say!(out, "over the rope's {} at 10:1", kilonewtons(wll));
        return Ok(super::FINDINGS);
    }
    say!(out, "within the rope's {} at 10:1", kilonewtons(wll));
    Ok(OK)
}

pub fn convert(out: &mut dyn Write, text: &str, to: &str) -> Result<i32> {
    let (v, kind) = units::convert(text, to)?;
    say!(out, "{} is {} {} ({kind})", text.trim(), trim(v), to.trim());
    Ok(OK)
}

/// A number with no more figures than it needs.
fn trim(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

pub fn shadow(out: &mut dyn Write, shadow: &str, stick: &str, stick_shadow: &str) -> Result<i32> {
    let (s, k, ks) = (
        units::parse(shadow, Kind::Length)?,
        units::parse(stick, Kind::Length)?,
        units::parse(stick_shadow, Kind::Length)?,
    );
    let h = units::from_shadows(s, k, ks).ok_or_else(|| {
        crate::Error::Sighting("shadows and a stick must all be longer than nothing".into())
    })?;
    say!(out, "height {}", metres(h));
    say!(out, "the sun is {:.1} deg up", k.atan2(ks).to_degrees());
    Ok(OK)
}

pub fn decay(out: &mut dyn Write, diameter: &str, cavity: &str) -> Result<i32> {
    let d = crate::decay::Section::new(
        units::parse(diameter, Kind::Length)?,
        units::parse(cavity, Kind::Length)?,
    )?;
    say!(
        out,
        "sound shell {} round the cavity",
        millimetres(d.shell())
    );
    say!(out, "t/R {:.2}", d.t_over_r());
    say!(out, "{:.1}% of its bending strength lost", d.loss() * 100.0);
    if d.likely_to_fail() {
        say!(
            out,
            "under Mattheck's {}: likely to fail",
            crate::decay::MATTHECK
        );
        return Ok(super::FINDINGS);
    }
    say!(
        out,
        "a cavity up to {} keeps it over Mattheck's line",
        millimetres(crate::decay::limit_cavity(d.diameter))
    );
    Ok(OK)
}
