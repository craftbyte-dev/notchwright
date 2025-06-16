//! `notchwright new`: a job file to start from, filled in with what is known and read
//! back before it is written, so it always reads.

use super::{emit, OK};
use crate::error::{Error, Result};
use crate::job;
use std::io::Write;

pub struct NewArgs<'a> {
    pub name: &'a str,
    pub species: &'a str,
    pub dbh: &'a str,
    pub height: &'a str,
    pub bearing: Option<f64>,
    pub rig: Option<&'a str>,
    /// a crane's chart, for a [crane] section picking at a radius
    pub crane: Option<(&'a str, &'a str)>,
}

/// The text of a starting job.
pub fn text(a: &NewArgs) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut t = format!(
        "name = {}\n\n[tree]\nspecies = {}\ndbh = {}\nheight = {}\n# lean = \"3 deg\"\n# lean_bearing = 180\n# cavity = \"200 mm\"\n",
        quote(a.name),
        quote(a.species),
        quote(a.dbh),
        quote(a.height)
    );
    if let Some(b) = a.bearing {
        t.push_str(&format!(
            "\n[fell]\nbearing = {b}\nnotch = \"open face\"\n# targets = [{{ name = \"shed\", bearing = 100, distance = \"15 m\", width = \"3 m\" }}]\n# slope = \"10 deg\"\n# escape_clear = \"6 m\"\n"
        ));
    }
    if let Some(point) = a.rig {
        t.push_str(&format!(
            "\n[rig]\nrope = \"db16\"\nknots = [\"running bowline\"]\npoint = {}\npiece_length = \"2 m\"\n# tie = \"butt\"\n# let_run = true\n# rope_length = \"45 m\"\n# block_wll = \"40 kN\"\n",
            quote(point)
        ));
    }
    if let Some((chart, radius)) = a.crane {
        let cuts = if a.rig.is_some() {
            String::new()
        } else {
            "cuts = [\"12 m\", \"8 m\", \"4 m\"]\n".to_string()
        };
        t.push_str(&format!(
            "\n[crane]\nchart = {}\nradius = {}\n# land = \"18 m\"\nrigging = \"150 kg\"\n{cuts}",
            quote(chart),
            quote(radius)
        ));
    }
    t
}

pub fn run(out: &mut dyn Write, a: NewArgs, output: Option<&std::path::Path>) -> Result<i32> {
    let t = text(&a);
    // read it back, so a mistake on the command line is caught now and not at the tree
    job::parse(&t, "the new job")?;
    match output {
        Some(path) => {
            if path.exists() {
                return Err(Error::Io(format!(
                    "{} is there already; new will not write over it",
                    path.display()
                )));
            }
            std::fs::write(path, &t).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            say!(out, "wrote {}", path.display());
        }
        None => emit(out, &t)?,
    }
    Ok(OK)
}
