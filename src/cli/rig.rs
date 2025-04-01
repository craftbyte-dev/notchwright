//! `notchwright rig job.toml`: each piece of a takedown checked against the lowering rig.

use super::{FINDINGS, OK};
use crate::error::{Error, Result};
use crate::friction::Redirect;
use crate::job::Job;
use crate::takedown::{self, Step};
use crate::units::{kilograms, kilonewtons, metres};
use std::io::Write;

/// What to do about a piece the rig cannot take.
pub fn advice(job: &Job, step: &Step) -> Result<String> {
    let rig = job.rig.as_ref().expect("rigged jobs only");
    let mut setup = rig.takedown.setup.clone();
    setup.length = step.rope;
    let mut parts = Vec::new();
    if step.check.catch.peak > step.check.limit {
        let most = setup.heaviest(step.drop)?;
        parts.push(format!("cut it to {} or less", kilograms(most)));
        match setup.longest_drop(step.piece.mass)? {
            Some(d) => parts.push(format!("or let it fall no more than {}", metres(d))),
            None => parts.push(
                "as it is, it is too heavy to catch on this rope even on a tight line".into(),
            ),
        }
    }
    if step.check.tensions.hold > setup.hand {
        parts.push("take another wrap".into());
    }
    Ok(parts.join("; "))
}

pub fn run(out: &mut dyn Write, job: &Job) -> Result<i32> {
    let rig = job
        .rig
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [rig] section", job.name)))?;
    let td = &rig.takedown;
    let s = &td.setup;
    say!(out, "{}", job.name);
    say!(
        out,
        "{}, {} as rigged at its weakest, {}",
        s.rigged.rope.name,
        kilonewtons(s.rigged.strength()?),
        s.rigged.weakest()?
    );
    say!(
        out,
        "carrying {} at {}:1",
        kilonewtons(s.limit()?),
        s.factor
    );
    let redirect = match s.redirect {
        Redirect::Block { efficiency } => format!("a block at {:.0}%", efficiency * 100.0),
        Redirect::Crotch { angle, .. } => format!("a natural crotch bending it {angle:.0} deg"),
    };
    say!(
        out,
        "through {redirect} at {}, {} wraps on the device at {}",
        metres(td.point),
        s.device.wraps,
        metres(td.device)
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
    let steps = td.steps(&rig.pieces)?;
    for st in &steps {
        let c = &st.check;
        say!(
            out,
            "{:>5.1}-{:<5.1} {:>7} {:>6.2} {:>6.2} {:>8} {:>6.1} {:>8} {:>6.2}{}",
            st.piece.from,
            st.piece.to,
            kilograms(st.piece.mass),
            st.tie,
            st.drop,
            kilonewtons(c.catch.peak),
            c.catch.factor,
            kilonewtons(c.point.force),
            c.tensions.hold,
            if c.ok() { "" } else { "  !" }
        );
    }
    say!(out, "");
    say!(
        out,
        "the rigging point takes up to {}",
        kilonewtons(takedown::worst_point(&steps))
    );
    let fails = takedown::failures(&steps);
    for st in &fails {
        say!(
            out,
            "piece {:.1}-{:.1} m: {}",
            st.piece.from,
            st.piece.to,
            st.check.problems.join("; ")
        );
        say!(out, "  {}", advice(job, st)?);
    }
    if fails.is_empty() {
        say!(out, "every piece is within the rig");
        Ok(OK)
    } else {
        Ok(FINDINGS)
    }
}
