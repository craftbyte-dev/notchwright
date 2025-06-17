//! `notchwright rig job.toml`: each piece of a takedown checked against the lowering rig.

use super::{emit, Format, FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::report;
use crate::units::{kilograms, kilonewtons, metres};
use std::io::Write;

pub fn run(out: &mut dyn Write, job: &Job, format: Format) -> Result<i32> {
    let r = report::rig(job)?;
    match format {
        Format::Json => say!(out, "{}", report::json(&r)?),
        Format::Csv => emit(out, &report::csv(&report::rig_rows(&r)))?,
        Format::Text => {}
    }
    if format != Format::Text {
        return Ok(if r.failures == 0 { OK } else { FINDINGS });
    }
    say!(out, "{}", r.name);
    say!(
        out,
        "{}, {} as rigged at its weakest, {}",
        r.rope,
        kilonewtons(r.strength),
        r.weakest
    );
    if r.condition < 1.0 {
        say!(
            out,
            "carrying {} at {}:1, the rope at {:.0}% of new",
            kilonewtons(r.limit),
            r.factor,
            r.condition * 100.0
        );
    } else {
        say!(out, "carrying {} at {}:1", kilonewtons(r.limit), r.factor);
    }
    say!(
        out,
        "through {} at {}, {} wraps on the device at {}",
        r.redirect,
        metres(r.point),
        r.wraps,
        metres(r.device)
    );
    if !r.lower.is_empty() {
        let ps: Vec<String> = r.lower.iter().map(|&p| metres(p)).collect();
        say!(
            out,
            "moving the block down to {} as the stem comes down",
            ps.join(" then ")
        );
    }
    let marked: Vec<String> = [("block", r.block_wll), ("device", r.device_wll)]
        .iter()
        .filter_map(|(what, w)| w.map(|w| format!("the {what} marked {}", kilonewtons(w))))
        .collect();
    if !marked.is_empty() {
        say!(out, "{}", marked.join(", "));
    }
    match r.rope_length {
        Some(l) => say!(
            out,
            "{} of rope for the {} it takes from the top point",
            metres(l),
            metres(r.rope_needed)
        ),
        None => say!(
            out,
            "lowering from the top point takes {} of rope",
            metres(r.rope_needed)
        ),
    }
    say!(out, "each piece tied {}", r.tie);
    say!(out, "");
    say!(
        out,
        "{:>11} {:>7} {:>6} {:>6} {:>8} {:>6} {:>8} {:>6}",
        "piece m",
        "mass",
        "tie m",
        "drop m",
        "peak",
        "times",
        "point",
        "hold"
    );
    for s in &r.steps {
        say!(
            out,
            "{:>5.1}-{:<5.1} {:>7} {:>6.2} {:>6.2} {:>8} {:>6.1} {:>8} {:>6.2}{}{}",
            s.piece.from,
            s.piece.to,
            kilograms(s.piece.mass),
            s.tie,
            s.drop,
            kilonewtons(s.peak),
            s.factor,
            kilonewtons(s.point),
            s.hold,
            if s.ok { "" } else { "  !" },
            if s.label == "stem" {
                String::new()
            } else {
                format!("  [{}, {} out]", s.label, metres(s.reach))
            }
        );
    }
    say!(out, "");
    if r.lower.is_empty() {
        say!(
            out,
            "the rigging point takes up to {}",
            kilonewtons(r.worst_point)
        );
    } else {
        for (point, worst) in report::worst_by_point(&r) {
            say!(
                out,
                "the rigging point at {} takes up to {}",
                metres(point),
                kilonewtons(worst)
            );
        }
    }
    if let Some(worst) = r.steps.iter().filter_map(|s| s.spar).reduce(f64::max) {
        say!(
            out,
            "the spar is stressed to {:.0}% of what it may take at worst",
            worst * 100.0
        );
    }
    for s in r.steps.iter().filter(|s| !s.ok) {
        say!(
            out,
            "piece {:.1}-{:.1} m: {}",
            s.piece.from,
            s.piece.to,
            s.problems.join("; ")
        );
        say!(out, "  {}", s.advice);
    }
    if r.failures == 0 {
        say!(out, "every piece is within the rig");
        Ok(OK)
    } else {
        Ok(FINDINGS)
    }
}

/// `notchwright plan job.toml`: the longest pieces the rig takes, from the top down.
pub fn plan(
    out: &mut dyn Write,
    job: &Job,
    shortest: &str,
    longest: &str,
    down_to: Option<&str>,
) -> Result<i32> {
    use crate::units::{self, Kind};
    let rig = job
        .rig
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [rig] section", job.name)))?;
    let td = &rig.takedown;
    let shortest = units::parse(shortest, Kind::Length)?;
    let longest = units::parse(longest, Kind::Length)?;
    let down_to = match down_to {
        Some(d) => units::parse(d, Kind::Length)?,
        None => td.device + 2.0,
    };
    let t = &job.tree;
    let p = crate::takedown::plan(
        td, &t.stem, t.species, t.moisture, shortest, longest, down_to,
    )?;
    say!(
        out,
        "{}: pieces of {} to {} down to {}",
        job.name,
        metres(shortest),
        metres(longest),
        metres(down_to)
    );
    for s in &p.steps {
        say!(
            out,
            "{:>5.1}-{:<5.1} {:>4.1} m {:>8} peak {}",
            s.piece.from,
            s.piece.to,
            s.piece.length(),
            kilograms(s.piece.mass),
            kilonewtons(s.check.catch.peak)
        );
    }
    let list: Vec<String> = p.cuts.iter().map(|c| format!("\"{c:.1} m\"")).collect();
    say!(out, "cuts = [{}]", list.join(", "));
    match p.stuck {
        Some(h) => {
            say!(
                out,
                "below {} even a {} piece is more than the rig takes; fell or crane the rest",
                metres(h),
                metres(shortest)
            );
            Ok(FINDINGS)
        }
        None => Ok(OK),
    }
}
