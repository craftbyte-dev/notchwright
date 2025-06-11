//! `notchwright draw job.toml`: the takedown in elevation, the notch side on, the stump
//! from above or the felling zone in plan, as SVG.

use super::{emit, OK};
use crate::error::{Error, Result};
use crate::job::Job;
use crate::svg;
use std::io::Write;
use std::path::Path;

/// What to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Takedown,
    Notch,
    Stump,
    Zone,
}

pub fn run(
    out: &mut dyn Write,
    job: &Job,
    view: View,
    width: f64,
    output: Option<&Path>,
) -> Result<i32> {
    if width.is_nan() || width < 50.0 {
        return Err(Error::Job(format!("a drawing {width} pixels wide")));
    }
    let fell = || {
        job.fell
            .as_ref()
            .ok_or_else(|| Error::Job(format!("{}: the job has no [fell] section", job.name)))
    };
    let drawing = match view {
        View::Takedown => svg::takedown(job),
        View::Notch => svg::notch(&fell()?.plan),
        View::Zone => svg::zone(fell()?, &job.name),
        View::Stump => {
            let f = fell()?;
            svg::stump(&f.plan, job.tree.balance(f.bearing)?.side)
        }
    };
    let text = drawing.render(width);
    match output {
        Some(path) => {
            std::fs::write(path, text)
                .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            say!(out, "wrote {}", path.display());
        }
        None => emit(out, &text)?,
    }
    Ok(OK)
}
