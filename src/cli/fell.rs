//! `notchwright fell job.toml`: the notch, the hinge and the back cut, where the tree can
//! land, what is in its way and where to step back to.

use super::{FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::notch;
use crate::units::{self, metres, millimetres};
use crate::wedge;
use crate::zone;
use std::io::Write;

/// A compass bearing as a whole number of degrees and its nearest point.
pub fn compass(b: f64) -> String {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let b = zone::bearing(b);
    let i = ((b + 22.5) / 45.0).floor() as usize % 8;
    format!("{:03.0} {}", b.round() % 360.0, POINTS[i])
}

pub fn run(out: &mut dyn Write, job: &Job) -> Result<i32> {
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
    say!(out, "everyone else stays {} off", units::metres(z.keep_off));
    say!(
        out,
        "escape routes towards {} and {}",
        compass(z.escape[0]),
        compass(z.escape[1])
    );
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
    let fell = job.fell.as_ref().expect("felling plans only");
    let b = job.tree.balance(fell.bearing)?;
    let p = &fell.plan;
    let mut found = 0;
    // weight a quarter of the stem's width off the line pulls the tree off it
    if b.side.abs() > p.diameter / 4.0 {
        let (lean, thick) = if b.side > 0.0 {
            ("right", "left")
        } else {
            ("left", "right")
        };
        say!(
            out,
            "note: the weight is {} to the {lean} of the line; leave the hinge thicker on the {thick}",
            metres(b.side.abs())
        );
        found += 1;
    }
    if let notch::BackCut::BoreAndStrap { strap } =
        notch::back_cut(p, b.forward, b.height, job.tree.species.splits())
    {
        say!(
            out,
            "note: the weight is {} forward; bore the back cut behind the hinge and leave a {} strap at the back to cut last, from the side",
            metres(b.forward),
            millimetres(strap)
        );
        found += 1;
    }
    match wedge::wedges(&b, p, fell.wedge_height) {
        Ok(l) if l.behind > 0.0 => {
            say!(
                out,
                "the weight is {} behind the hinge: lift {} with {} wedge{} of {}, {} on them",
                millimetres(l.behind),
                millimetres(l.lift),
                l.wedges,
                if l.wedges == 1 { "" } else { "s" },
                millimetres(fell.wedge_height),
                units::kilonewtons(l.force)
            );
            if l.wedges > 2 {
                say!(
                    out,
                    "note: more than two wedges stacked; pull it over with a line instead"
                );
                found += 1;
            }
        }
        Ok(_) => say!(
            out,
            "the weight is over the hinge: the tree goes on its own"
        ),
        Err(e) => {
            say!(out, "note: {e}");
            found += 1;
        }
    }
    if let Some(pull) = &fell.pull {
        let line = wedge::pull(
            &b,
            p,
            pull.at,
            pull.anchor,
            job.tree.stem.height,
            pull.margin,
        )?;
        say!(
            out,
            "a line tied {} up to an anchor {} off pulls {} at {:.0} deg",
            metres(pull.at),
            metres(pull.anchor),
            units::kilonewtons(line.tension),
            line.angle
        );
        if !line.clear {
            say!(
                out,
                "note: the anchor is inside a tree length and a half; move it back"
            );
            found += 1;
        }
    }
    Ok(found)
}
