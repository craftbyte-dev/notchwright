//! `notchwright rig job.toml`: each piece of a takedown checked against the lowering rig.

use super::{FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::report;
use crate::units::{kilograms, kilonewtons, metres};
use std::io::Write;

pub fn run(out: &mut dyn Write, job: &Job) -> Result<i32> {
    let r = report::rig(job)?;
    say!(out, "{}", r.name);
    say!(
        out,
        "{}, {} as rigged at its weakest, {}",
        r.rope,
        kilonewtons(r.strength),
        r.weakest
    );
    say!(out, "carrying {} at {}:1", kilonewtons(r.limit), r.factor);
    say!(
        out,
        "through {} at {}, {} wraps on the device at {}",
        r.redirect,
        metres(r.point),
        r.wraps,
        metres(r.device)
    );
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
            "{:>5.1}-{:<5.1} {:>7} {:>6.2} {:>6.2} {:>8} {:>6.1} {:>8} {:>6.2}{}",
            s.piece.from,
            s.piece.to,
            kilograms(s.piece.mass),
            s.tie,
            s.drop,
            kilonewtons(s.peak),
            s.factor,
            kilonewtons(s.point),
            s.hold,
            if s.ok { "" } else { "  !" }
        );
    }
    say!(out, "");
    say!(
        out,
        "the rigging point takes up to {}",
        kilonewtons(r.worst_point)
    );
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
