//! `notchwright check job.toml ...`: whether each job file reads, and what in it wants
//! looking at, before anyone climbs.

use super::{FAILED, FINDINGS, OK};
use crate::error::{Error, Result};
use crate::job;
use crate::report;
use std::io::Write;
use std::path::PathBuf;

/// What wants looking at in a job that reads.
pub fn findings(j: &job::Job) -> Result<Vec<String>> {
    let mut out = Vec::new();
    if j.fell.is_some() {
        let f = report::fell(j)?;
        out.extend(f.warnings.iter().cloned());
        for t in &f.in_the_way {
            out.push(format!("{t} is in the way of the fall"));
        }
        if f.tipping.is_none() {
            out.push("the notch cannot open far enough to tip it".into());
        }
    }
    if j.rig.is_some() {
        let r = report::rig(j)?;
        if r.failures > 0 {
            out.push(format!(
                "{} of {} pieces are more than the rig can take",
                r.failures,
                r.steps.len()
            ));
        }
    }
    if j.crane.is_some() {
        for p in report::picks(j)? {
            if p.grade != "routine" {
                out.push(format!(
                    "the crane pick of {:.1} to {:.1} m is {}",
                    p.piece.from, p.piece.to, p.grade
                ));
            }
        }
    }
    Ok(out)
}

/// One file checked, for JSON.
#[derive(Debug, serde::Serialize)]
struct Checked {
    file: String,
    name: Option<String>,
    error: Option<String>,
    notes: Vec<String>,
}

fn json(out: &mut dyn Write, files: &[PathBuf]) -> Result<i32> {
    let mut all = Vec::new();
    for path in files {
        let file = path.display().to_string();
        let c = match job::read(path).and_then(|j| findings(&j).map(|n| (j.name, n))) {
            Ok((name, notes)) => Checked {
                file,
                name: Some(name),
                error: None,
                notes,
            },
            Err(e) => Checked {
                file,
                name: None,
                error: Some(e.to_string()),
                notes: Vec::new(),
            },
        };
        all.push(c);
    }
    say!(out, "{}", report::json(&all)?);
    Ok(if all.iter().any(|c| c.error.is_some()) {
        FAILED
    } else if all.iter().any(|c| !c.notes.is_empty()) {
        FINDINGS
    } else {
        OK
    })
}

pub fn run(out: &mut dyn Write, files: &[PathBuf], quiet: bool, as_json: bool) -> Result<i32> {
    if files.is_empty() {
        return Err(Error::Job("give the job files to check".into()));
    }
    if as_json {
        return json(out, files);
    }
    let (mut broken, mut wanting) = (0, 0);
    for path in files {
        let j = match job::read(path) {
            Ok(j) => j,
            Err(e) => {
                broken += 1;
                say!(out, "{}: {e}", path.display());
                continue;
            }
        };
        let notes = match findings(&j) {
            Ok(n) => n,
            Err(e) => {
                broken += 1;
                say!(out, "{}: {e}", path.display());
                continue;
            }
        };
        if !notes.is_empty() {
            wanting += 1;
        }
        if quiet && notes.is_empty() {
            continue;
        }
        let what: Vec<&str> = [("fell", j.fell.is_some()), ("rig", j.rig.is_some())]
            .iter()
            .filter(|(_, has)| *has)
            .map(|(n, _)| *n)
            .collect();
        say!(
            out,
            "{}: {}, {}{}",
            path.display(),
            j.name,
            j.tree.species.name,
            if what.is_empty() {
                String::new()
            } else {
                format!(", to {}", what.join(" and "))
            }
        );
        for n in notes {
            say!(out, "  {n}");
        }
    }
    Ok(if broken > 0 {
        FAILED
    } else if wanting > 0 {
        FINDINGS
    } else {
        OK
    })
}
