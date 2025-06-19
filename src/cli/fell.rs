//! `notchwright fell job.toml`: the notch, the hinge and the back cut, where the tree can
//! land, what is in its way and where to step back to.

use super::{Format, FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::units::{self, millimetres};
use crate::zone;
use std::io::Write;

/// A compass bearing as a whole number of degrees and its nearest point.
pub fn compass(b: f64) -> String {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let b = zone::bearing(b);
    let i = ((b + 22.5) / 45.0).floor() as usize % 8;
    format!("{:03.0} {}", b.round() % 360.0, POINTS[i])
}

pub fn run(out: &mut dyn Write, job: &Job, format: Format) -> Result<i32> {
    if format != Format::Text {
        let r = crate::report::fell(job)?;
        say!(out, "{}", crate::report::json(&r)?);
        let quiet = r.in_the_way.is_empty() && r.warnings.is_empty() && r.notes.is_empty();
        return Ok(if quiet { OK } else { FINDINGS });
    }
    let fell = job
        .fell
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [fell] section", job.name)))?;
    let t = &job.tree;
    let p = &fell.plan;
    say!(out, "{}", job.name);
    say!(
        out,
        "{} {} tall, {} through at the cut {} up",
        t.species.name,
        units::metres(t.stem.height),
        millimetres(p.diameter),
        units::metres(fell.stump)
    );
    say!(out, "fell towards {}", compass(fell.bearing));
    if let Some(n) = crate::report::natural_fall(job)? {
        say!(out, "on its own it would go towards {}", compass(n));
    }
    say!(out, "");
    say!(
        out,
        "{} notch, closing at {:.0} deg",
        p.kind.name(),
        p.closes_at()
    );
    say!(
        out,
        "  top cut      {:>4.0} deg down, {} long",
        p.top,
        millimetres(p.top_cut)
    );
    say!(
        out,
        "  bottom cut   {:>4.0} deg up, {} long",
        p.bottom,
        millimetres(p.bottom_cut)
    );
    say!(out, "  depth        {}", millimetres(p.depth));
    say!(out, "  mouth        {}", millimetres(p.opening));
    say!(
        out,
        "hinge          {} thick, {} long",
        millimetres(p.hinge),
        millimetres(p.hinge_length)
    );
    if p.step > 0.0 {
        say!(
            out,
            "back cut       {} in, {} above the apex",
            millimetres(p.back_cut),
            millimetres(p.step)
        );
    } else {
        say!(
            out,
            "back cut       {} in, level with the apex",
            millimetres(p.back_cut)
        );
    }
    let mut findings = 0;
    for w in p.warnings() {
        say!(out, "note: {w}");
        findings += 1;
    }
    findings += tipping(out, job)?;
    let z = &fell.zone;
    say!(out, "");
    say!(
        out,
        "lands within {} between {} and {}",
        units::metres(z.reach),
        compass(z.left),
        compass(z.right)
    );
    say!(
        out,
        "with a crown taken as {} across",
        units::metres(fell.crown_spread)
    );
    say!(out, "everyone else stays {} off", units::metres(z.keep_off));
    say!(
        out,
        "escape routes towards {} and {}",
        compass(z.escape[0]),
        compass(z.escape[1])
    );
    for note in crate::report::escape_notes(job)
        .into_iter()
        .chain(crate::zone::slope_notes(fell.slope))
    {
        say!(out, "note: {note}");
        findings += 1;
    }
    let hit = z.in_the_way(&fell.targets);
    for t in &hit {
        say!(
            out,
            "in the way: {} at {}, {}",
            t.name,
            compass(t.bearing),
            units::metres(t.distance)
        );
        findings += 1;
    }
    if !hit.is_empty() {
        let better = z.turned(z.clearest(&fell.targets, 45.0));
        if better.in_the_way(&fell.targets).is_empty() {
            say!(out, "a line of {} misses them", compass(better.fall));
        } else {
            say!(
                out,
                "no line within 45 deg misses them: rig it down instead"
            );
        }
    }
    Ok(if findings > 0 { FINDINGS } else { OK })
}

/// What the tree's weight asks of the cut: wedges or a pull for a back lean, a tapered
/// hinge for a side lean. Returns how many things it found to look at.
fn tipping(out: &mut dyn Write, job: &Job) -> Result<usize> {
    let mut found = 0;
    for said in crate::report::tipping(job)? {
        if said.note {
            say!(out, "note: {}", said.text);
            found += 1;
        } else {
            say!(out, "{}", said.text);
        }
    }
    Ok(found)
}
