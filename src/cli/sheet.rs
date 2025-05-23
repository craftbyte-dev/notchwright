//! `notchwright report job.toml`: the whole job as a Markdown sheet, to print and take to
//! the tree or keep with the job's records.

use super::{FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::report;
use crate::units::{kilograms, kilonewtons, metres, millimetres};
use std::io::Write;

/// The job sheet as Markdown, and what in it wants looking at.
pub fn markdown(job: &Job) -> Result<(String, Vec<String>)> {
    let mut s = String::new();
    let mut add = |line: String| {
        s.push_str(&line);
        s.push('\n');
    };
    let w = report::weigh(job)?;
    add(format!("# {}", w.name));
    add(String::new());
    add("## Tree".into());
    add(String::new());
    add("| | |".into());
    add("| --- | --- |".into());
    add(format!("| species | {} |", w.species));
    add(format!("| height | {} |", metres(w.height)));
    add(format!(
        "| stem | {:.2} m3, {} |",
        w.stem_volume,
        kilograms(w.stem_mass)
    ));
    add(format!("| crown | {} |", kilograms(w.crown_mass)));
    add(format!("| whole tree | {} |", kilograms(w.mass)));
    add(format!(
        "| centre of gravity | {} up |",
        metres(w.centre_height)
    ));
    let notes = super::check::findings(job)?;
    if job.fell.is_some() {
        let f = report::fell(job)?;
        let n = &f.notch;
        add(String::new());
        add(format!("## Felling towards {}", super::compass(f.bearing)));
        add(String::new());
        add(format!(
            "- {} notch {} deep in a stem {} through, closing at {:.0} deg",
            n.kind,
            millimetres(n.depth),
            millimetres(f.diameter),
            n.closes_at
        ));
        add(format!(
            "- hinge {} thick and {} long",
            millimetres(n.hinge),
            millimetres(n.hinge_length)
        ));
        add(match f.strap {
            Some(strap) => format!(
                "- bore the back cut and leave a {} strap to cut last",
                millimetres(strap)
            ),
            None if n.step > 0.0 => format!("- back cut {} above the apex", millimetres(n.step)),
            None => "- back cut level with the apex".into(),
        });
        if let Some(t) = &f.tipping {
            if t.behind > 0.0 {
                add(format!(
                    "- lift {} with {} wedge{} at the back cut",
                    millimetres(t.lift),
                    t.wedges,
                    if t.wedges == 1 { "" } else { "s" }
                ));
            }
        }
        add(format!(
            "- lands within {}; everyone else {} off; escape towards {} or {}",
            metres(f.zone.reach),
            metres(f.zone.keep_off),
            super::compass(f.zone.escape[0]),
            super::compass(f.zone.escape[1])
        ));
    }
    if job.rig.is_some() {
        let r = report::rig(job)?;
        add(String::new());
        add("## Takedown".into());
        add(String::new());
        add(format!(
            "{} through {} at {}, carrying {} at {}:1.",
            r.rope,
            r.redirect,
            metres(r.point),
            kilonewtons(r.limit),
            r.factor
        ));
        add(String::new());
        add("| piece | mass | drop | peak | rigging point | |".into());
        add("| --- | --- | --- | --- | --- | --- |".into());
        for st in &r.steps {
            add(format!(
                "| {:.1} to {:.1} m | {} | {} | {} | {} | {} |",
                st.piece.from,
                st.piece.to,
                kilograms(st.piece.mass),
                metres(st.drop),
                kilonewtons(st.peak),
                kilonewtons(st.point),
                if st.ok { "ok" } else { "**too much**" }
            ));
        }
    }
    if let Some(c) = &job.crane {
        add(String::new());
        add("## Crane picks".into());
        add(String::new());
        let land = c
            .land
            .map(|l| format!(", landed at {}", metres(l)))
            .unwrap_or_default();
        add(format!(
            "Picked at {}{land}, with {} of rigging and {:.0}% on each guessed weight.",
            metres(c.radius),
            kilograms(c.rigging),
            c.margin * 100.0
        ));
        add(String::new());
        add("| piece | mass | pick | of the chart | |".into());
        add("| --- | --- | --- | --- | --- |".into());
        for p in report::picks(job)? {
            let worst = p
                .landed
                .or(p.picked)
                .map(|v| format!("{v:.0}%"))
                .unwrap_or_else(|| "beyond it".into());
            add(format!(
                "| {:.1} to {:.1} m | {} | {:.2} t | {} | {} |",
                p.piece.from,
                p.piece.to,
                kilograms(p.piece.mass),
                p.tonnes,
                worst,
                p.grade
            ));
        }
    }
    add(String::new());
    add("## To look at before work starts".into());
    add(String::new());
    if notes.is_empty() {
        add("Nothing.".into());
    }
    for n in &notes {
        add(format!("- {n}"));
    }
    Ok((s, notes))
}

pub fn run(out: &mut dyn Write, job: &Job, output: Option<&std::path::Path>) -> Result<i32> {
    let (text, notes) = markdown(job)?;
    match output {
        Some(path) => {
            std::fs::write(path, &text)
                .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            say!(out, "wrote {}", path.display());
        }
        None => write!(out, "{text}").map_err(|e| Error::Io(e.to_string()))?,
    }
    Ok(if notes.is_empty() { OK } else { FINDINGS })
}
