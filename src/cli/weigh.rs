//! `notchwright weigh job.toml`: what the tree weighs, where its weight acts and, when
//! the job is to be rigged down, what each piece weighs.

use super::OK;
use crate::error::{Error, Result};
use crate::job::Job;
use crate::pieces;
use crate::units::{self, kilograms, metres, millimetres};
use std::io::Write;

pub fn run(out: &mut dyn Write, job: &Job) -> Result<i32> {
    let t = &job.tree;
    say!(out, "{}", job.name);
    say!(
        out,
        "{} {} tall, {} at breast height, {:.2} m3 of stem",
        t.species.name,
        metres(t.stem.height),
        millimetres(t.stem.diameter(crate::stem::BREAST_HEIGHT)),
        t.stem.total()
    );
    say!(out, "stem   {:>9}", kilograms(t.stem_mass()));
    say!(
        out,
        "crown  {:>9}  ({:.0}% of the stem)",
        kilograms(t.crown_mass()),
        t.crown * 100.0
    );
    say!(
        out,
        "tree   {:>9}  {:.1} kN",
        kilograms(t.mass()),
        units::weight(t.mass())
    );
    let fall = job.fell.as_ref().map(|f| f.bearing);
    let b = t.balance(fall.unwrap_or(0.0))?;
    say!(out, "centre of gravity {} up", metres(b.height));
    if let Some(bearing) = fall {
        let along = if b.forward >= 0.0 {
            "forward of"
        } else {
            "behind"
        };
        let side = if b.side >= 0.0 { "right" } else { "left" };
        say!(
            out,
            "  {} {} the stump on a fall to {}, {} to the {}",
            metres(b.forward.abs()),
            along,
            super::compass(bearing),
            metres(b.side.abs()),
            side
        );
    }
    if let Some(rig) = &job.rig {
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
        for p in &rig.pieces {
            say!(
                out,
                "{:>5.1} {:>5.1} m {:>8} {:>8} {:>8} {:>7} m",
                p.from,
                p.to,
                millimetres(p.butt),
                millimetres(p.tip),
                kilograms(p.mass),
                format!("{:.2}", p.balance())
            );
        }
        let heaviest =
            pieces::heaviest(&rig.pieces).ok_or_else(|| Error::Job("no pieces".into()))?;
        say!(
            out,
            "{} pieces, {} in all; the heaviest {} from {} m",
            rig.pieces.len(),
            kilograms(pieces::total(&rig.pieces)),
            kilograms(heaviest.mass),
            heaviest.from
        );
    }
    Ok(OK)
}
