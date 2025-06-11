//! The kit commands: what a pulley system gives and what a sling takes.

use super::{emit, Format, FINDINGS, OK};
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

pub fn speedline(
    out: &mut dyn Write,
    span: &str,
    fall: &str,
    rope_id: &str,
    mass: &str,
    pretension: &str,
) -> Result<i32> {
    let line = crate::speedline::Line {
        rope: crate::rope::lookup(rope_id)?,
        span: units::parse(span, Kind::Length)?,
        fall: units::parse(fall, Kind::Length)?,
        pretension: units::parse(pretension, Kind::Force)?,
    };
    let m = units::parse(mass, Kind::Mass)?;
    let w = line.worst(m)?;
    say!(
        out,
        "{} of {} from {} up, {} across",
        units::metres(line.chord()),
        line.rope.name,
        units::metres(line.fall),
        units::metres(line.span)
    );
    say!(
        out,
        "{} at its worst, {:.0}% of the way down: {} of sag, {} in the line",
        units::kilograms(m),
        w.at * 100.0,
        units::metres(w.sag),
        kilonewtons(w.tension)
    );
    let wll = line.rope.wll(crate::rope::STATIC, 1.0)?;
    if w.tension > wll {
        say!(
            out,
            "over the rope's {} at 5:1; slacken it or send lighter pieces",
            kilonewtons(wll)
        );
        Ok(FINDINGS)
    } else {
        say!(out, "within the rope's {} at 5:1", kilonewtons(wll));
        Ok(OK)
    }
}

pub fn picks(out: &mut dyn Write, job: &crate::job::Job, format: Format) -> Result<i32> {
    let picks = crate::report::picks(job)?;
    if format != Format::Text {
        match format {
            Format::Json => say!(out, "{}", crate::report::json(&picks)?),
            _ => emit(out, &crate::report::csv(&crate::report::pick_rows(&picks)))?,
        }
        let routine = picks.iter().all(|p| p.grade == "routine");
        return Ok(if routine { OK } else { FINDINGS });
    }
    let pct = |p: Option<f64>| {
        p.map(|v| format!("{v:.0}%"))
            .unwrap_or_else(|| "beyond".into())
    };
    say!(out, "{}", job.name);
    say!(
        out,
        "{:>11} {:>8} {:>8} {:>8} {:>8}  ",
        "piece m",
        "mass",
        "pick t",
        "picked",
        "landed"
    );
    for p in &picks {
        say!(
            out,
            "{:>5.1}-{:<5.1} {:>8} {:>8.2} {:>8} {:>8}  {:<9} {}",
            p.piece.from,
            p.piece.to,
            units::kilograms(p.piece.mass),
            p.tonnes,
            pct(p.picked),
            if p.landed.is_some() || job.crane.as_ref().is_some_and(|c| c.land.is_some()) {
                pct(p.landed)
            } else {
                "-".into()
            },
            p.grade,
            p.sling
                .map(|c| format!("{c} sling"))
                .unwrap_or_else(|| "two slings".into())
        );
    }
    let bad = picks.iter().filter(|p| p.grade != "routine").count();
    if bad == 0 {
        say!(out, "every pick is routine");
        Ok(OK)
    } else {
        say!(out, "{bad} of {} picks are not routine", picks.len());
        Ok(FINDINGS)
    }
}
