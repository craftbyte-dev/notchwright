//! What each command works out, gathered into plain structures that the command line
//! writes as text or JSON, so the two always agree. Every length is in metres, every mass
//! in kilograms, every force in kilonewtons and every angle in degrees.

use crate::error::{Error, Result};
use crate::job::Job;
use crate::pieces::{self, Piece};
use crate::wedge;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotchReport {
    pub kind: &'static str,
    pub closes_at: f64,
    pub top: f64,
    pub bottom: f64,
    pub top_cut: f64,
    pub bottom_cut: f64,
    pub depth: f64,
    pub opening: f64,
    pub hinge: f64,
    pub hinge_length: f64,
    pub back_cut: f64,
    pub step: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ZoneReport {
    pub reach: f64,
    pub left: f64,
    pub right: f64,
    pub keep_off: f64,
    pub escape: [f64; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TipReport {
    /// how far the weight is behind the hinge; nought or less when it goes on its own
    pub behind: f64,
    pub lift: f64,
    pub wedges: u32,
    pub force: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FellReport {
    pub name: String,
    pub species: &'static str,
    pub height: f64,
    pub bearing: f64,
    pub stump: f64,
    pub diameter: f64,
    pub notch: NotchReport,
    pub warnings: Vec<String>,
    pub zone: ZoneReport,
    pub in_the_way: Vec<String>,
    /// None when the notch cannot open far enough to tip it
    pub tipping: Option<TipReport>,
}

/// The felling plan of a job.
pub fn fell(job: &Job) -> Result<FellReport> {
    let f = job
        .fell
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [fell] section", job.name)))?;
    let p = &f.plan;
    let balance = job.tree.balance(f.bearing)?;
    let tipping = wedge::wedges(&balance, p, f.wedge_height)
        .ok()
        .map(|l| TipReport {
            behind: l.behind,
            lift: l.lift,
            wedges: l.wedges,
            force: l.force,
        });
    Ok(FellReport {
        name: job.name.clone(),
        species: job.tree.species.name,
        height: job.tree.stem.height,
        bearing: f.bearing,
        stump: f.stump,
        diameter: p.diameter,
        notch: NotchReport {
            kind: p.kind.name(),
            closes_at: p.closes_at(),
            top: p.top,
            bottom: p.bottom,
            top_cut: p.top_cut,
            bottom_cut: p.bottom_cut,
            depth: p.depth,
            opening: p.opening,
            hinge: p.hinge,
            hinge_length: p.hinge_length,
            back_cut: p.back_cut,
            step: p.step,
        },
        warnings: p.warnings(),
        zone: ZoneReport {
            reach: f.zone.reach,
            left: f.zone.left,
            right: f.zone.right,
            keep_off: f.zone.keep_off,
            escape: f.zone.escape,
        },
        in_the_way: f
            .zone
            .in_the_way(&f.targets)
            .iter()
            .map(|t| t.name.clone())
            .collect(),
        tipping,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PieceReport {
    pub from: f64,
    pub to: f64,
    pub butt: f64,
    pub tip: f64,
    pub volume: f64,
    pub mass: f64,
    pub balance: f64,
}

impl From<&Piece> for PieceReport {
    fn from(p: &Piece) -> PieceReport {
        PieceReport {
            from: p.from,
            to: p.to,
            butt: p.butt,
            tip: p.tip,
            volume: p.volume,
            mass: p.mass,
            balance: p.balance(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeighReport {
    pub name: String,
    pub species: &'static str,
    pub height: f64,
    pub stem_volume: f64,
    pub stem_mass: f64,
    pub crown_mass: f64,
    pub mass: f64,
    pub centre_height: f64,
    /// how far the weight stands forward of the stump on the fall line, and to its right;
    /// None without a fall line
    pub forward: Option<f64>,
    pub side: Option<f64>,
    pub pieces: Vec<PieceReport>,
    pub pieces_mass: Option<f64>,
}

/// What a job's tree and pieces weigh.
pub fn weigh(job: &Job) -> Result<WeighReport> {
    let t = &job.tree;
    let fall = job.fell.as_ref().map(|f| f.bearing);
    let b = t.balance(fall.unwrap_or(0.0))?;
    let ps: Vec<PieceReport> = job
        .rig
        .iter()
        .flat_map(|r| r.pieces.iter().map(PieceReport::from))
        .collect();
    Ok(WeighReport {
        name: job.name.clone(),
        species: t.species.name,
        height: t.stem.height,
        stem_volume: t.stem.total(),
        stem_mass: t.stem_mass(),
        crown_mass: t.crown_mass(),
        mass: t.mass(),
        centre_height: b.height,
        forward: fall.map(|_| b.forward),
        side: fall.map(|_| b.side),
        pieces_mass: job.rig.as_ref().map(|r| pieces::total(&r.pieces)),
        pieces: ps,
    })
}

/// A report as pretty printed JSON.
pub fn json<T: Serialize>(report: &T) -> Result<String> {
    serde_json::to_string_pretty(report).map_err(|e| Error::Io(e.to_string()))
}
