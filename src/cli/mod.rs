//! The notchwright command line. Each command writes to the output it is given and
//! returns an exit code, so tests drive it as a user would.

use crate::error::{Error, Result};
use crate::height::Sighting;
use crate::species;
use crate::units::{self, Kind};
use clap::{Parser, Subcommand};

/// Writes to the output, turning a broken pipe into an error like any other.
macro_rules! say {
    ($out:expr, $($arg:tt)*) => {
        writeln!($out, $($arg)*).map_err(|e| Error::Io(e.to_string()))?
    };
}

mod check;
mod fell;
mod kit;
mod new;
mod rig;
mod sheet;
mod tables;
mod weigh;

pub use fell::compass;
use std::io::Write;

/// The exit codes every command uses.
pub const OK: i32 = 0;
/// an input could not be read or a result found
pub const FAILED: i32 = 1;
/// the command line could not be run
pub const USAGE: i32 = 2;
/// the command ran and found something to look at before work starts
pub const FINDINGS: i32 = 3;

#[derive(Debug, Parser)]
#[command(
    name = "notchwright",
    version,
    about = "Felling and rigging plans for tree work"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// How tall a tree is, from a clinometer sighting
    Height {
        /// distance to the stem along the ground, such as 25m
        #[arg(long)]
        distance: String,
        /// angle to the top, such as 38deg or 78%; negative when standing above the tree
        #[arg(long, allow_hyphen_values = true)]
        top: String,
        /// angle to the base, negative below the eye
        #[arg(long, allow_hyphen_values = true)]
        base: String,
        /// slope of the ground up towards the tree
        #[arg(long, allow_hyphen_values = true)]
        slope: Option<String>,
        /// the stem's lean, for its length rather than its height
        #[arg(long)]
        lean: Option<String>,
        /// the tree leans away from you rather than towards you
        #[arg(long)]
        away: bool,
    },
    /// The notch, hinge and back cut for a job, and where the tree can land
    Fell {
        /// the job file
        job: std::path::PathBuf,
        /// write the plan as JSON
        #[arg(long)]
        json: bool,
    },
    /// What a tree and its pieces weigh, and where its weight acts
    Weigh {
        /// the job file
        job: std::path::PathBuf,
        /// write the weights as JSON
        #[arg(long)]
        json: bool,
    },
    /// Each piece of a takedown checked against the lowering rig
    Rig {
        /// the job file
        job: std::path::PathBuf,
        /// write the checks as JSON
        #[arg(long, conflicts_with = "csv")]
        json: bool,
        /// write the checks as CSV
        #[arg(long)]
        csv: bool,
    },
    /// The rigging ropes known, with their strengths and working loads
    Ropes {
        /// write the table as JSON
        #[arg(long)]
        json: bool,
    },
    /// What each knot and a tight bend leave of a rope's strength
    Knots,
    /// The shock of catching one falling piece on a rope
    Shock {
        /// the piece, such as 120kg
        #[arg(long)]
        mass: String,
        /// how far it falls before the rope comes tight
        #[arg(long)]
        drop: String,
        /// the rope, by its short name
        #[arg(long, default_value = "db16")]
        rope: String,
        /// the rope in use, from the device to the piece
        #[arg(long)]
        length: String,
    },
    /// What a pulley system gives, such as 3:1 or MFL
    Pulley {
        /// the system, by name or as its sheaves: M moving, F fixed, then A or L
        system: String,
        /// a load to work out the pull for, such as 4kN
        #[arg(long)]
        load: Option<String>,
        /// the efficiency of each sheave
        #[arg(long, default_value_t = 0.9)]
        efficiency: f64,
    },
    /// The lightest lifting sling for a piece in a hitch
    Sling {
        /// the piece, such as 1.5t
        #[arg(long)]
        load: String,
        /// vertical, choker or basket
        #[arg(long, default_value = "choker")]
        hitch: String,
        /// the choke's angle, or the basket legs' angle from upright, degrees
        #[arg(long)]
        angle: Option<f64>,
    },
    /// A crane pick against the load chart, picked and landed
    Crane {
        /// the chart as radius:tonnes pairs, such as "3:12, 6:7.5, 10:4"
        #[arg(long)]
        chart: String,
        /// the piece, such as 2.4t
        #[arg(long)]
        mass: String,
        /// the radius it is picked at
        #[arg(long)]
        radius: String,
        /// the radius it is landed at
        #[arg(long)]
        land: Option<String>,
        /// the hook block, slings and shackles under the hook
        #[arg(long, default_value = "150kg")]
        rigging: String,
        /// a margin on the piece's guessed weight, as a fraction
        #[arg(long, default_value_t = 0.2)]
        margin: f64,
    },
    /// The sag and tension of a speedline with a piece on it
    Speedline {
        /// how far apart the anchors stand across the ground
        #[arg(long)]
        span: String,
        /// how far the top anchor is above the bottom one
        #[arg(long)]
        fall: String,
        /// the rope, by its short name
        #[arg(long, default_value = "db16")]
        rope: String,
        /// the piece riding down it
        #[arg(long)]
        mass: String,
        /// the tension the line is pulled to before the piece goes on
        #[arg(long, default_value = "1kN")]
        pretension: String,
    },
    /// The takedown drawn in elevation as SVG
    Draw {
        /// the job file
        job: std::path::PathBuf,
        /// write to this file rather than the terminal
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,
        /// the drawing's width in pixels
        #[arg(long, default_value_t = 600.0)]
        width: f64,
        /// draw the felling notch at the stump instead
        #[arg(long, conflicts_with = "zone")]
        notch: bool,
        /// draw the felling zone in plan instead
        #[arg(long, conflicts_with = "stump")]
        zone: bool,
        /// draw the stump from above, with the hinge tapered for any side lean
        #[arg(long, conflicts_with = "notch")]
        stump: bool,
    },
    /// Read job files and say what in them wants looking at
    Check {
        /// the job files
        jobs: Vec<std::path::PathBuf>,
        /// say nothing of the jobs that are in order
        #[arg(long)]
        quiet: bool,
        /// write what was found as JSON
        #[arg(long)]
        json: bool,
    },
    /// The whole job as a Markdown sheet
    Report {
        /// the job file
        job: std::path::PathBuf,
        /// write to this file rather than the terminal
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,
    },
    /// Start a job file from what is known of the tree
    New {
        /// what to call the job
        #[arg(long, default_value = "New job")]
        name: String,
        #[arg(long)]
        species: String,
        /// the diameter at breast height
        #[arg(long)]
        dbh: String,
        #[arg(long)]
        height: String,
        /// the bearing to fell it on, for a [fell] section
        #[arg(long)]
        bearing: Option<f64>,
        /// the height of a rigging point, for a [rig] section
        #[arg(long)]
        rig: Option<String>,
        /// write to this file, which must not be there already
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,
    },
    /// Each piece of a job's crane plan graded against the chart
    Picks {
        /// the job file
        job: std::path::PathBuf,
        /// write the picks as JSON
        #[arg(long, conflicts_with = "csv")]
        json: bool,
        /// write the picks as CSV
        #[arg(long)]
        csv: bool,
    },
    /// The longest pieces the rig takes, cut from the top down
    Plan {
        /// the job file
        job: std::path::PathBuf,
        #[arg(long, default_value = "0.5m")]
        shortest: String,
        #[arg(long, default_value = "3m")]
        longest: String,
        /// how far down to take it, two metres above the device if left out
        #[arg(long)]
        down_to: Option<String>,
    },
    /// A quantity in another unit, such as 60ft in m
    Convert {
        /// the quantity, such as 60ft or 7200lbf
        quantity: String,
        /// the unit to give it in
        #[arg(long)]
        to: String,
    },
    /// How tall a tree is from its shadow and a stick's
    Shadow {
        /// the tree's shadow from its base
        #[arg(long)]
        shadow: String,
        /// a stick stood upright
        #[arg(long, default_value = "1m")]
        stick: String,
        /// the stick's shadow
        #[arg(long)]
        stick_shadow: String,
    },
    /// How much a hollow stem has lost, and whether it is likely to fail
    Decay {
        /// the stem's diameter
        #[arg(long)]
        diameter: String,
        /// the cavity's diameter
        #[arg(long)]
        cavity: String,
    },
    /// The species known, with their weights and strengths
    Species {
        /// show one species, looked up by any of its names
        name: Option<String>,
        /// write the table as JSON
        #[arg(long)]
        json: bool,
    },
}

/// Runs a command line, the program's name first, and returns its exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            let code = if e.use_stderr() { USAGE } else { OK };
            let text = e.render().to_string();
            let _ = if code == OK {
                write!(out, "{text}")
            } else {
                write!(err, "{text}")
            };
            return code;
        }
    };
    match dispatch(cli.command, out) {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(err, "notchwright: {e}");
            FAILED
        }
    }
}

fn dispatch(command: Command, out: &mut dyn Write) -> Result<i32> {
    match command {
        Command::Height {
            distance,
            top,
            base,
            slope,
            lean,
            away,
        } => height(
            out,
            &distance,
            &top,
            &base,
            slope.as_deref(),
            lean.as_deref(),
            away,
        ),
        Command::Species { name, json } => species_list(out, name.as_deref(), json),
        Command::Fell { job, json } => {
            let job = crate::job::read(&job)?;
            if json {
                let r = crate::report::fell(&job)?;
                say!(out, "{}", crate::report::json(&r)?);
                return Ok(
                    if r.in_the_way.is_empty() && r.warnings.is_empty() && r.notes.is_empty() {
                        OK
                    } else {
                        FINDINGS
                    },
                );
            }
            fell::run(out, &job)
        }
        Command::Weigh { job, json } => {
            let job = crate::job::read(&job)?;
            if json {
                say!(
                    out,
                    "{}",
                    crate::report::json(&crate::report::weigh(&job)?)?
                );
                return Ok(OK);
            }
            weigh::run(out, &job)
        }
        Command::Rig { job, json, csv } => {
            let job = crate::job::read(&job)?;
            if json || csv {
                let r = crate::report::rig(&job)?;
                if json {
                    say!(out, "{}", crate::report::json(&r)?);
                } else {
                    write!(out, "{}", crate::report::csv(&crate::report::rig_rows(&r)))
                        .map_err(|e| Error::Io(e.to_string()))?;
                }
                return Ok(if r.failures == 0 { OK } else { FINDINGS });
            }
            rig::run(out, &job)
        }
        Command::Draw {
            job,
            output,
            width,
            notch,
            zone,
            stump,
        } => {
            let job = crate::job::read(&job)?;
            if width.is_nan() || width < 50.0 {
                return Err(Error::Job(format!("a drawing {width} pixels wide")));
            }
            let drawing = if notch || zone || stump {
                let fell = job.fell.as_ref().ok_or_else(|| {
                    Error::Job(format!("{}: the job has no [fell] section", job.name))
                })?;
                if zone {
                    crate::svg::zone(fell, &job.name)
                } else if stump {
                    let side = job.tree.balance(fell.bearing)?.side;
                    crate::svg::stump(&fell.plan, side)
                } else {
                    crate::svg::notch(&fell.plan)
                }
            } else {
                crate::svg::takedown(&job)
            };
            let svg = drawing.render(width);
            match output {
                Some(path) => {
                    std::fs::write(&path, svg)
                        .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
                    say!(out, "wrote {}", path.display());
                }
                None => write!(out, "{svg}").map_err(|e| Error::Io(e.to_string()))?,
            }
            Ok(OK)
        }
        Command::Check { jobs, quiet, json } => check::run(out, &jobs, quiet, json),
        Command::Picks { job, json, csv } => {
            let job = crate::job::read(&job)?;
            if json || csv {
                let picks = crate::report::picks(&job)?;
                if json {
                    say!(out, "{}", crate::report::json(&picks)?);
                } else {
                    let text = crate::report::csv(&crate::report::pick_rows(&picks));
                    write!(out, "{text}").map_err(|e| Error::Io(e.to_string()))?;
                }
                let routine = picks.iter().all(|p| p.grade == "routine");
                return Ok(if routine { OK } else { FINDINGS });
            }
            kit::picks(out, &job)
        }
        Command::Plan {
            job,
            shortest,
            longest,
            down_to,
        } => rig::plan(
            out,
            &crate::job::read(&job)?,
            &shortest,
            &longest,
            down_to.as_deref(),
        ),
        Command::New {
            name,
            species,
            dbh,
            height,
            bearing,
            rig,
            output,
        } => new::run(
            out,
            new::NewArgs {
                name: &name,
                species: &species,
                dbh: &dbh,
                height: &height,
                bearing,
                rig: rig.as_deref(),
            },
            output.as_deref(),
        ),
        Command::Report { job, output } => {
            sheet::run(out, &crate::job::read(&job)?, output.as_deref())
        }
        Command::Ropes { json } => tables::ropes(out, json),
        Command::Decay { diameter, cavity } => tables::decay(out, &diameter, &cavity),
        Command::Convert { quantity, to } => tables::convert(out, &quantity, &to),
        Command::Shadow {
            shadow,
            stick,
            stick_shadow,
        } => tables::shadow(out, &shadow, &stick, &stick_shadow),
        Command::Pulley {
            system,
            load,
            efficiency,
        } => kit::pulley(out, &system, load.as_deref(), efficiency),
        Command::Sling { load, hitch, angle } => kit::sling(out, &load, &hitch, angle),
        Command::Speedline {
            span,
            fall,
            rope,
            mass,
            pretension,
        } => kit::speedline(out, &span, &fall, &rope, &mass, &pretension),
        Command::Crane {
            chart,
            mass,
            radius,
            land,
            rigging,
            margin,
        } => kit::crane(
            out,
            kit::CraneArgs {
                chart: &chart,
                mass: &mass,
                radius: &radius,
                land: land.as_deref(),
                rigging: &rigging,
                margin,
            },
        ),
        Command::Knots => tables::knots(out),
        Command::Shock {
            mass,
            drop,
            rope,
            length,
        } => tables::shock(out, &mass, &drop, &rope, &length),
    }
}

fn height(
    out: &mut dyn Write,
    distance: &str,
    top: &str,
    base: &str,
    slope: Option<&str>,
    lean: Option<&str>,
    away: bool,
) -> Result<i32> {
    let s = Sighting {
        distance: units::parse(distance, Kind::Length)?,
        slope: slope
            .map(|t| units::parse(t, Kind::Angle))
            .transpose()?
            .unwrap_or(0.0),
        top: units::parse(top, Kind::Angle)?,
        base: units::parse(base, Kind::Angle)?,
    };
    say!(out, "horizontal distance {}", units::metres(s.horizontal()));
    say!(out, "height {}", units::metres(s.height()?));
    if let Some(l) = lean {
        let lean = units::parse(l, Kind::Angle)?;
        let way = if away { "away" } else { "towards you" };
        say!(
            out,
            "stem length {} leaning {} {way}",
            units::metres(s.stem_length(lean, !away)?),
            units::degrees(lean)
        );
    }
    Ok(OK)
}

fn species_list(out: &mut dyn Write, name: Option<&str>, json: bool) -> Result<i32> {
    let list: Vec<&species::Species> = match name {
        Some(n) => vec![species::lookup(n).ok_or_else(|| {
            Error::Job(format!(
                "no species {n:?}; did you mean {:?}?",
                species::nearest(n).name
            ))
        })?],
        None => species::ALL.iter().collect(),
    };
    if json {
        let rows: Vec<serde_json::Value> = list
            .iter()
            .map(|s| {
                serde_json::json!({
                    "name": s.name, "aliases": s.aliases, "green": s.green, "seasoned": s.seasoned,
                    "strength": s.strength, "conifer": s.conifer, "splits": s.splits(),
                })
            })
            .collect();
        say!(out, "{}", crate::report::json(&rows)?);
        return Ok(OK);
    }
    say!(
        out,
        "{:<20} {:>8} {:>10} {:>10}",
        "species",
        "green",
        "seasoned",
        "strength"
    );
    say!(
        out,
        "{:<20} {:>8} {:>10} {:>10}",
        "",
        "kg/m3",
        "kg/m3",
        "MPa"
    );
    for s in list {
        say!(
            out,
            "{:<20} {:>8.0} {:>10.0} {:>10.0}",
            s.name,
            s.green,
            s.seasoned,
            s.strength
        );
    }
    Ok(OK)
}
