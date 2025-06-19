//! What each command works out, gathered into plain structures that the command line
//! writes as text or JSON, so the two always agree. Every length is in metres, every mass
//! in kilograms, every force in kilonewtons and every angle in degrees.

use crate::error::{Error, Result};
use crate::friction::Redirect;
use crate::job::Job;
use crate::pieces::{self, Piece};
use crate::rig::Setup;
use crate::takedown::Step;
use crate::units::{kilograms, metres, millimetres};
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
    /// the crown's spread the reach was worked out with
    pub crown_spread: f64,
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
    /// the strap to leave on a bore cut for a strong forward lean, m; None for a straight
    /// back cut
    pub strap: Option<f64>,
    /// the bearing the tree would fall towards on its own, the way its weight leans; None
    /// for a tree whose weight stands over its stump
    pub natural: Option<f64>,
    /// what the weight asks of the cut, each to look at before work starts
    pub notes: Vec<String>,
}

/// The bearing a tree would fall towards on its own: the way its weight stands off the
/// stump, lean and crown together; None when it stands within a hundredth of its height.
pub fn natural_fall(job: &Job) -> Result<Option<f64>> {
    // measured against a line due north, forward is north and the side is east
    let b = job.tree.balance(0.0)?;
    if b.forward.hypot(b.side) < job.tree.stem.height / 100.0 {
        return Ok(None);
    }
    Ok(Some(crate::zone::bearing(
        b.side.atan2(b.forward).to_degrees(),
    )))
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
            crown_spread: f.crown_spread,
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
        natural: natural_fall(job)?,
        notes: self::tipping(job)?
            .into_iter()
            .filter(|s| s.note)
            .map(|s| s.text)
            .chain(escape_notes(job))
            .chain(crate::zone::slope_notes(f.slope))
            .collect(),
        strap: match crate::notch::back_cut(
            p,
            balance.forward,
            balance.height,
            job.tree.species.splits(),
        ) {
            crate::notch::BackCut::BoreAndStrap { strap } => Some(strap),
            crate::notch::BackCut::Straight => None,
        },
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
    /// the limbs' pieces, named by their limb, and what they weigh together
    pub limbs: Vec<(String, PieceReport)>,
    pub limbs_mass: Option<f64>,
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
        limbs: job
            .rig
            .iter()
            .flat_map(|r| {
                r.limbs
                    .iter()
                    .map(|l| (l.limb.clone(), PieceReport::from(&l.piece)))
            })
            .collect(),
        limbs_mass: job
            .rig
            .as_ref()
            .filter(|r| !r.limbs.is_empty())
            .map(|r| r.limbs.iter().map(|l| l.piece.mass).sum()),
        pieces: ps,
    })
}

/// A report as pretty printed JSON.
pub fn json<T: Serialize>(report: &T) -> Result<String> {
    serde_json::to_string_pretty(report).map_err(|e| Error::Io(e.to_string()))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepReport {
    /// "stem", or the name of the limb the piece is off
    pub label: String,
    pub piece: PieceReport,
    /// how far out from the stem it hangs, m
    pub reach: f64,
    pub tie: f64,
    pub drop: f64,
    pub rope: f64,
    /// the rigging point it is lowered from
    pub point_height: f64,
    pub peak: f64,
    pub factor: f64,
    pub point: f64,
    pub hold: f64,
    /// the spar's stress over what it may take, when the stem is known
    pub spar: Option<f64>,
    pub ok: bool,
    pub problems: Vec<String>,
    /// what to change, empty when the piece is within the rig
    pub advice: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RigReport {
    pub name: String,
    pub rope: &'static str,
    pub strength: f64,
    pub weakest: String,
    pub limit: f64,
    pub factor: f64,
    /// the rope's strength as a fraction of new
    pub condition: f64,
    /// the rope it takes to lower from the top point, and the rope there is, m
    pub rope_needed: f64,
    pub rope_length: Option<f64>,
    /// the limits marked on the block and the device, kN, when given
    pub block_wll: Option<f64>,
    pub device_wll: Option<f64>,
    pub redirect: String,
    pub wraps: f64,
    /// where each piece is tied, in words
    pub tie: String,
    pub point: f64,
    /// the lower points moved down to, highest first
    pub lower: Vec<f64>,
    pub device: f64,
    pub steps: Vec<StepReport>,
    pub worst_point: f64,
    pub failures: usize,
}

/// What to do about a piece the rig cannot take; empty when it can.
pub fn advice(setup: &Setup, step: &Step) -> Result<String> {
    let mut setup = setup.clone();
    setup.length = step.rope;
    let mut parts = Vec::new();
    if step.check.catch.peak > step.check.limit {
        let most = setup.heaviest(step.drop)?;
        parts.push(format!("cut it to {} or less", kilograms(most)));
        match setup.longest_drop(step.piece.mass)? {
            Some(d) => parts.push(format!("or let it fall no more than {}", metres(d))),
            None => parts.push(
                "as it is, it is too heavy to catch on this rope even on a tight line".into(),
            ),
        }
    }
    if step.check.tensions.hold > setup.hand {
        parts.push("take another wrap".into());
    }
    Ok(parts.join("; "))
}

/// Every piece of a job's takedown checked.
pub fn rig(job: &Job) -> Result<RigReport> {
    let r = job
        .rig
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [rig] section", job.name)))?;
    let td = &r.takedown;
    let s = &td.setup;
    let mut labelled = Vec::new();
    for l in &r.limbs {
        labelled.push((l.limb.clone(), l.reach, td.step_out(&l.piece, l.reach)?));
    }
    for p in &r.pieces {
        labelled.push(("stem".to_string(), td.reach, td.step(p)?));
    }
    let steps: Vec<Step> = labelled.iter().map(|(_, _, s)| s.clone()).collect();
    let mut reports = Vec::with_capacity(steps.len());
    for (label, reach, st) in &labelled {
        reports.push(StepReport {
            label: label.clone(),
            reach: *reach,
            piece: PieceReport::from(&st.piece),
            tie: st.tie,
            drop: st.drop,
            rope: st.rope,
            point_height: st.point,
            peak: st.check.catch.peak,
            factor: st.check.catch.factor,
            point: st.check.point.force,
            hold: st.check.tensions.hold,
            spar: st.spar.map(|s| s.ratio()),
            ok: st.check.ok(),
            problems: st.check.problems.clone(),
            advice: advice(s, st)?,
        });
    }
    let redirect = match s.redirect {
        Redirect::Block { efficiency } => format!("a block at {:.0}%", efficiency * 100.0),
        Redirect::Crotch { angle, .. } => format!("a natural crotch bending it {angle:.0} deg"),
    };
    Ok(RigReport {
        name: job.name.clone(),
        rope: s.rigged.rope.name,
        strength: s.rigged.strength()?,
        weakest: s.rigged.weakest()?,
        limit: s.limit()?,
        factor: s.factor,
        condition: s.condition,
        rope_needed: td.rope_needed(td.point),
        rope_length: td.rope_length,
        block_wll: s.block_wll,
        device_wll: s.device_wll,
        redirect,
        wraps: s.device.wraps,
        tie: match td.tie {
            crate::takedown::Tie::Balance => "at its balance".into(),
            crate::takedown::Tie::Butt { above } => {
                format!("{} above the butt", millimetres(above))
            }
        },
        point: td.point,
        lower: {
            let mut l = td.lower.clone();
            l.sort_by(|a, b| b.total_cmp(a));
            l
        },
        device: td.device,
        worst_point: crate::takedown::worst_point(&steps),
        failures: crate::takedown::failures(&steps).len(),
        steps: reports,
    })
}

/// Writes rows as CSV, quoting any cell that holds a comma, a quote or a line break.
pub fn csv(rows: &[Vec<String>]) -> String {
    let cell = |c: &String| {
        if c.contains([',', '"', '\n']) {
            format!("\"{}\"", c.replace('"', "\"\""))
        } else {
            c.clone()
        }
    };
    rows.iter()
        .map(|r| r.iter().map(cell).collect::<Vec<_>>().join(",") + "\n")
        .collect()
}

/// The takedown as CSV rows, a heading first.
pub fn rig_rows(r: &RigReport) -> Vec<Vec<String>> {
    let mut rows = vec![[
        "from m", "to m", "mass kg", "tie m", "drop m", "rope m", "peak kN", "times", "point kN",
        "hold kN", "ok", "problems", "piece of", "point m",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()];
    for s in &r.steps {
        rows.push(vec![
            format!("{:.2}", s.piece.from),
            format!("{:.2}", s.piece.to),
            format!("{:.1}", s.piece.mass),
            format!("{:.2}", s.tie),
            format!("{:.2}", s.drop),
            format!("{:.2}", s.rope),
            format!("{:.2}", s.peak),
            format!("{:.2}", s.factor),
            format!("{:.2}", s.point),
            format!("{:.3}", s.hold),
            s.ok.to_string(),
            s.problems.join("; "),
            s.label.clone(),
            format!("{:.2}", s.point_height),
        ]);
    }
    rows
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PickReport {
    pub piece: PieceReport,
    /// the pick with its margin and rigging, tonnes
    pub tonnes: f64,
    /// the pick as a percentage of the chart where it is picked and where it is landed
    pub picked: Option<f64>,
    pub landed: Option<f64>,
    pub grade: &'static str,
    /// the lightest sling that takes the piece choked, by its colour; None when no single
    /// sling will
    pub sling: Option<&'static str>,
}

/// Every piece of a job's crane plan graded against the chart.
pub fn picks(job: &Job) -> Result<Vec<PickReport>> {
    let c = job
        .crane
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [crane] section", job.name)))?;
    let mut out = Vec::new();
    for p in &c.pieces {
        let at = crate::crane::pick(&c.chart, p.mass, c.rigging, c.margin, c.radius)?;
        let land = c
            .land
            .map(|l| crate::crane::pick(&c.chart, p.mass, c.rigging, c.margin, l))
            .transpose()?;
        let grade = land.map(|l| l.grade.max(at.grade)).unwrap_or(at.grade);
        out.push(PickReport {
            piece: PieceReport::from(p),
            tonnes: at.tonnes,
            picked: at.percent,
            landed: land.and_then(|l| l.percent),
            sling: crate::slings::lightest(
                p.mass / 1000.0,
                crate::slings::Hitch::Choker { angle: 120.0 },
            )?
            .map(|s| s.colour),
            grade: match grade {
                crate::crane::Grade::Routine => "routine",
                crate::crane::Grade::Critical => "critical",
                crate::crane::Grade::Refused => "refused",
            },
        });
    }
    Ok(out)
}

/// What stands in the way of the feller getting clear.
pub fn escape_notes(job: &Job) -> Vec<String> {
    let Some(f) = &job.fell else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for route in 0..2 {
        for t in f.zone.blocking(route, &f.targets, f.escape_clear) {
            out.push(format!(
                "the escape route towards {:03.0} is blocked by the {} {} off",
                f.zone.escape[route],
                t.name,
                metres(t.distance)
            ));
        }
    }
    out
}

/// One thing said about a job, and whether it is a note to look at before work starts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Said {
    pub text: String,
    pub note: bool,
}

impl Said {
    fn line(text: String) -> Said {
        Said { text, note: false }
    }
    fn note(text: String) -> Said {
        Said { text, note: true }
    }
}

/// What the tree's weight asks of the cut, in the order the felling plan gives it: a
/// tapered hinge for a side lean, a bore cut for a forward one, wedges or a pull line for
/// a back lean.
pub fn tipping(job: &Job) -> Result<Vec<Said>> {
    let fell = job
        .fell
        .as_ref()
        .ok_or_else(|| Error::Job(format!("{}: the job has no [fell] section", job.name)))?;
    let b = job.tree.balance(fell.bearing)?;
    let p = &fell.plan;
    let mut said = Vec::new();
    // weight a quarter of the stem's width off the line pulls the tree off it
    if b.side.abs() > p.diameter / 4.0 {
        let (lean, thick) = if b.side > 0.0 {
            ("right", "left")
        } else {
            ("left", "right")
        };
        let (held, thinned) = crate::notch::tapered_hinge(p, b.side);
        said.push(Said::note(format!(
            "the weight is {} to the {lean} of the line; taper the hinge from {} on the {thick} to {} on the {lean}",
            metres(b.side.abs()),
            millimetres(held),
            millimetres(thinned)
        )));
    }
    if let crate::notch::BackCut::BoreAndStrap { strap } =
        crate::notch::back_cut(p, b.forward, b.height, job.tree.species.splits())
    {
        said.push(Said::note(format!(
            "the weight is {} forward; bore the back cut behind the hinge and leave a {} strap at the back to cut last, from the side",
            metres(b.forward),
            millimetres(strap)
        )));
    }
    if job.tree.cavity > 0.0 {
        match crate::decay::Section::new(p.diameter, job.tree.cavity) {
            Ok(d) => {
                if d.likely_to_fail() {
                    said.push(Said::note(format!(
                        "the sound shell is {:.2} of the radius at the cut, under {}: the stem may fail as it is cut",
                        d.t_over_r(),
                        crate::decay::MATTHECK
                    )));
                }
                if d.hinge_in_rot(p.depth, p.hinge) {
                    said.push(Said::note(
                        "the hinge runs into the rot and will not steer the tree; pull it over or take it down in pieces".into(),
                    ));
                }
            }
            Err(e) => said.push(Said::note(e.to_string())),
        }
    }
    match wedge::wedges(&b, p, fell.wedge_height) {
        Ok(l) if l.behind > 0.0 => {
            said.push(Said::line(format!(
                "the weight is {} behind the hinge: lift {} with {} wedge{} of {}, {} on them",
                millimetres(l.behind),
                millimetres(l.lift),
                l.wedges,
                if l.wedges == 1 { "" } else { "s" },
                millimetres(fell.wedge_height),
                crate::units::kilonewtons(l.force)
            )));
            if l.wedges > 2 {
                said.push(Said::note(
                    "more than two wedges stacked; pull it over with a line instead".into(),
                ));
            }
        }
        Ok(_) => said.push(Said::line(
            "the weight is over the hinge: the tree goes on its own".into(),
        )),
        Err(e) => said.push(Said::note(e.to_string())),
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
        said.push(Said::line(format!(
            "a line tied {} up to an anchor {} off pulls {} at {:.0} deg",
            metres(pull.at),
            metres(pull.anchor),
            crate::units::kilonewtons(line.tension),
            line.angle
        )));
        if !line.clear {
            said.push(Said::note(
                "the anchor is inside a tree length and a half; move it back".into(),
            ));
        }
    }
    Ok(said)
}

/// The crane picks as CSV rows, a heading first.
pub fn pick_rows(picks: &[PickReport]) -> Vec<Vec<String>> {
    let pct = |p: Option<f64>| p.map(|v| format!("{v:.1}")).unwrap_or_default();
    let mut rows = vec![[
        "from m", "to m", "mass kg", "pick t", "picked %", "landed %", "grade", "sling",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<_>>()];
    for p in picks {
        rows.push(vec![
            format!("{:.2}", p.piece.from),
            format!("{:.2}", p.piece.to),
            format!("{:.1}", p.piece.mass),
            format!("{:.3}", p.tonnes),
            pct(p.picked),
            pct(p.landed),
            p.grade.to_string(),
            p.sling.unwrap_or("none").to_string(),
        ]);
    }
    rows
}

/// The greatest pull on each rigging point a takedown used, highest point first.
pub fn worst_by_point(r: &RigReport) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for s in &r.steps {
        match out
            .iter_mut()
            .find(|(p, _)| (*p - s.point_height).abs() < 1e-9)
        {
            Some(entry) => entry.1 = entry.1.max(s.point),
            None => out.push((s.point_height, s.point)),
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out
}

/// The tree's pieces as CSV rows, stem then limbs, a heading first.
pub fn piece_rows(w: &WeighReport) -> Vec<Vec<String>> {
    let mut rows = vec![[
        "piece of",
        "from m",
        "to m",
        "butt mm",
        "tip mm",
        "volume m3",
        "mass kg",
        "balance m",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<_>>()];
    let stem = w.pieces.iter().map(|p| ("stem".to_string(), p));
    let limbs = w.limbs.iter().map(|(l, p)| (l.clone(), p));
    for (label, p) in stem.chain(limbs) {
        rows.push(vec![
            label,
            format!("{:.2}", p.from),
            format!("{:.2}", p.to),
            format!("{:.0}", p.butt * 1000.0),
            format!("{:.0}", p.tip * 1000.0),
            format!("{:.4}", p.volume),
            format!("{:.1}", p.mass),
            format!("{:.2}", p.balance),
        ]);
    }
    rows
}
