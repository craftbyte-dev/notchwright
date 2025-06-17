//! `notchwright weigh job.toml`: what the tree weighs, where its weight acts and, when
//! the job is to be rigged down, what each piece weighs.

use super::{Format, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::report;
use crate::units::{self, kilograms, metres, millimetres};
use std::io::Write;

pub fn run(out: &mut dyn Write, job: &Job, format: Format) -> Result<i32> {
    let r = report::weigh(job)?;
    match format {
        Format::Json => {
            say!(out, "{}", report::json(&r)?);
            return Ok(OK);
        }
        Format::Csv => {
            super::emit(out, &report::csv(&report::piece_rows(&r)))?;
            return Ok(OK);
        }
        Format::Text => {}
    }
    let t = &job.tree;
    say!(out, "{}", r.name);
    say!(
        out,
        "{} {} tall, {} at breast height, {:.2} m3 of stem",
        r.species,
        metres(r.height),
        millimetres(t.stem.diameter(crate::stem::BREAST_HEIGHT)),
        r.stem_volume
    );
    say!(out, "stem   {:>9}", kilograms(r.stem_mass));
    say!(
        out,
        "crown  {:>9}  ({:.0}% of the stem)",
        kilograms(r.crown_mass),
        t.crown * 100.0
    );
    say!(
        out,
        "tree   {:>9}  {:.1} kN",
        kilograms(r.mass),
        units::weight(r.mass)
    );
    say!(out, "centre of gravity {} up", metres(r.centre_height));
    if let (Some(forward), Some(side), Some(f)) = (r.forward, r.side, job.fell.as_ref()) {
        say!(
            out,
            "  {} {} the stump on a fall to {}, {} to the {}",
            metres(forward.abs()),
            if forward >= 0.0 {
                "forward of"
            } else {
                "behind"
            },
            super::compass(f.bearing),
            metres(side.abs()),
            if side >= 0.0 { "right" } else { "left" }
        );
    }
    if let Some(total) = r.pieces_mass {
        say!(out, "");
        say!(
            out,
            "{:>13} {:>8} {:>8} {:>8} {:>9}",
            "piece",
            "butt",
            "tip",
            "mass",
            "balance"
        );
        for p in &r.pieces {
            say!(
                out,
                "{:>5.1} {:>5.1} m {:>8} {:>8} {:>8} {:>7.2} m",
                p.from,
                p.to,
                millimetres(p.butt),
                millimetres(p.tip),
                kilograms(p.mass),
                p.balance
            );
        }
        let heaviest = r
            .pieces
            .iter()
            .max_by(|a, b| a.mass.total_cmp(&b.mass))
            .ok_or_else(|| Error::Job("no pieces".into()))?;
        say!(
            out,
            "{} pieces, {} in all; the heaviest {} from {} m",
            r.pieces.len(),
            kilograms(total),
            kilograms(heaviest.mass),
            heaviest.from
        );
    }
    if let Some(total) = r.limbs_mass {
        say!(out, "");
        for (limb, p) in &r.limbs {
            say!(
                out,
                "{:>8} out on the {limb}, {} through",
                kilograms(p.mass),
                millimetres(p.butt)
            );
        }
        say!(
            out,
            "{} limb pieces, {} in all",
            r.limbs.len(),
            kilograms(total)
        );
    }
    Ok(OK)
}
