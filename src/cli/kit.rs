//! The kit commands: what a pulley system gives and what a sling takes.

use super::{FINDINGS, OK};
use crate::crane;
use crate::error::{Error, Result};
use crate::pulleys::System;
use crate::slings::{self, Hitch};
use crate::units::{self, kilonewtons, Kind};
use std::io::Write;

pub fn pulley(
    out: &mut dyn Write,
    system: &str,
    load: Option<&str>,
    efficiency: f64,
) -> Result<i32> {
    let s = System::parse(system)?;
    let ma = s.advantage(efficiency)?;
    say!(
        out,
        "{} ({}): {:.0} to 1 with no friction",
        system.trim(),
        s.code(),
        s.ideal()
    );
    say!(
        out,
        "{ma:.2} to 1 through sheaves at {:.0}%",
        efficiency * 100.0
    );
    say!(
        out,
        "{:.0} m of rope pulled through for each metre the load moves",
        s.ideal()
    );
    if let Some(l) = load {
        let load = units::parse(l, Kind::Force)?;
        say!(
            out,
            "holding {} takes a pull of {}",
            kilonewtons(load),
            kilonewtons(s.haul(load, efficiency)?)
        );
    }
    Ok(OK)
}

pub fn sling(out: &mut dyn Write, load: &str, hitch: &str, angle: Option<f64>) -> Result<i32> {
    let mass = units::parse(load, Kind::Mass)?;
    let tonnes = mass / 1000.0;
    let h = match (hitch.trim().to_lowercase().as_str(), angle) {
        ("vertical", None) => Hitch::Vertical,
        ("choker", a) => Hitch::Choker {
            angle: a.unwrap_or(120.0),
        },
        ("basket", a) => Hitch::Basket {
            angle: a.unwrap_or(0.0),
        },
        ("vertical", Some(_)) => return Err(Error::Sling("a vertical lift has no angle".into())),
        (other, _) => {
            return Err(Error::Sling(format!(
                "{other:?} is not a vertical, choker or basket hitch"
            )))
        }
    };
    say!(
        out,
        "{} hitched {} takes {:.2} of a sling's vertical limit",
        units::kilograms(mass),
        hitch.trim(),
        h.factor()?
    );
    match slings::lightest(tonnes, h)? {
        Some(s) => {
            say!(
                out,
                "the lightest sling is {}, {:.1} t in this hitch",
                s.colour,
                s.limit(h)?
            );
            Ok(OK)
        }
        None => {
            say!(
                out,
                "no single sling takes it hitched this way; use two, or another hitch"
            );
            Ok(FINDINGS)
        }
    }
}

pub struct CraneArgs<'a> {
    pub chart: &'a str,
    pub mass: &'a str,
    pub radius: &'a str,
    pub land: Option<&'a str>,
    pub rigging: &'a str,
    pub margin: f64,
}

pub fn crane(out: &mut dyn Write, a: CraneArgs) -> Result<i32> {
    let chart = crane::Chart::parse(a.chart)?;
    let mass = units::parse(a.mass, Kind::Mass)?;
    let rigging = units::parse(a.rigging, Kind::Mass)?;
    let mut radii = vec![("picked", units::parse(a.radius, Kind::Length)?)];
    if let Some(l) = a.land {
        radii.push(("landed", units::parse(l, Kind::Length)?));
    }
    let mut worst = crane::Grade::Routine;
    for (what, r) in radii {
        let p = crane::pick(&chart, mass, rigging, a.margin, r)?;
        let reading = match (p.capacity, p.percent) {
            (Some(c), Some(pc)) => format!("{c:.1} t on the chart, {pc:.0}%"),
            _ => format!("beyond the chart's {}", units::metres(chart.reach())),
        };
        let grade = match p.grade {
            crane::Grade::Routine => "routine",
            crane::Grade::Critical => "a critical lift: plan and supervise it as one",
            crane::Grade::Refused => "not to be lifted",
        };
        say!(
            out,
            "{what} at {}: {:.2} t against {reading}; {grade}",
            units::metres(r),
            p.tonnes
        );
        worst = worst.max(p.grade);
    }
    say!(
        out,
        "the pick is the piece with {:.0}% on its weight and {} of rigging",
        a.margin * 100.0,
        units::kilograms(rigging)
    );
    Ok(if worst == crane::Grade::Routine {
        OK
    } else {
        FINDINGS
    })
}
