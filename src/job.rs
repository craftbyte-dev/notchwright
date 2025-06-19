//! A job file: the tree, how it was measured, and how it is to come down, written in TOML
//! with quantities in whatever units the sheet was filled in with.
//!
//! ```toml
//! name = "Oak by the barn"
//!
//! [tree]
//! species = "english oak"
//! dbh = "720 mm"
//! height = "21 m"
//! lean = "4 deg"
//! lean_bearing = 200
//!
//! [fell]
//! bearing = 90
//! notch = "open face"
//! targets = [{ name = "shed", bearing = 100, distance = "15 m", width = "3 m" }]
//! ```
//!
//! Every field that is not known is refused, so a misspelt one is not quietly ignored.

use crate::error::{Error, Result};
use crate::friction::{self, Device, Redirect};
use crate::height::Sighting;
use crate::knots::{self, Rigged};
use crate::limbs::{Limb, LimbPiece};
use crate::notch::{self, Plan, Rules};
use crate::pieces::{self, Piece};
use crate::rig::Setup;
use crate::rope;
use crate::species::{self, Moisture};
use crate::stem::{Form, Profile};
use crate::takedown::{SparTree, Takedown, Tie};
use crate::tree::{self, Tree};
use crate::units::{self, Kind};
use crate::zone::{Target, Zone};
use serde::Deserialize;

/// The file as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub name: Option<String>,
    pub tree: TreeIn,
    pub fell: Option<FellIn>,
    pub rig: Option<RigIn>,
    pub crane: Option<CraneIn>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraneIn {
    /// radius:tonnes pairs, such as "3:12, 6:7.5, 10:4"
    pub chart: String,
    /// where the pieces are picked from the tree, and landed
    pub radius: String,
    pub land: Option<String>,
    pub rigging: Option<String>,
    pub margin: Option<f64>,
    /// heights to cut at, when the job has no rig to take them from
    pub cuts: Option<Vec<String>>,
}

/// A crane pick plan as read.
#[derive(Debug, Clone, PartialEq)]
pub struct Crane {
    pub chart: crate::crane::Chart,
    pub radius: f64,
    pub land: Option<f64>,
    /// kg under the hook
    pub rigging: f64,
    pub margin: f64,
    pub pieces: Vec<Piece>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeIn {
    pub species: String,
    pub dbh: Option<String>,
    pub girth: Option<String>,
    pub height: Option<String>,
    pub sighting: Option<SightingIn>,
    pub diameters: Option<Vec<DiameterIn>>,
    pub form: Option<String>,
    pub moisture: Option<String>,
    pub crown: Option<f64>,
    pub crown_base: Option<String>,
    pub crown_offset: Option<String>,
    pub crown_bearing: Option<f64>,
    pub lean: Option<String>,
    pub lean_bearing: Option<f64>,
    pub cavity: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SightingIn {
    pub distance: String,
    pub slope: Option<String>,
    pub top: String,
    pub base: String,
    /// "towards" or "away": which way the tree leans from where it was sighted, so the
    /// sighting gives the length of its stem
    pub leaning: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiameterIn {
    pub height: String,
    pub diameter: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FellIn {
    pub bearing: f64,
    pub notch: Option<String>,
    pub stump: Option<String>,
    pub error: Option<f64>,
    pub crown_spread: Option<String>,
    pub targets: Option<Vec<TargetIn>>,
    pub wedge_height: Option<String>,
    pub pull: Option<PullIn>,
    /// how far along each escape route the feller must get clear
    pub escape_clear: Option<String>,
    /// how the ground falls along the line of fall, downhill positive
    pub slope: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullIn {
    /// the height the line is tied at on the stem
    pub at: String,
    /// how far in front of the stump its anchor is
    pub anchor: String,
    pub margin: Option<f64>,
}

/// A pull line as read: tied at a height to an anchor a distance off, with a margin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PullLine {
    pub at: f64,
    pub anchor: f64,
    pub margin: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetIn {
    pub name: String,
    pub bearing: f64,
    pub distance: String,
    pub width: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigIn {
    pub rope: String,
    pub knots: Option<Vec<String>>,
    pub pin_ratio: Option<f64>,
    /// "block" or "crotch"
    pub redirect: Option<String>,
    pub block_efficiency: Option<f64>,
    pub crotch_angle: Option<String>,
    pub wraps: Option<f64>,
    pub point: String,
    pub device: Option<String>,
    pub slack: Option<String>,
    pub factor: Option<f64>,
    pub hand: Option<String>,
    pub let_run: Option<bool>,
    pub condition: Option<f64>,
    pub block_wll: Option<String>,
    pub device_wll: Option<String>,
    pub reach: Option<String>,
    pub rot: Option<f64>,
    /// "balance" or "butt"
    pub tie: Option<String>,
    pub tie_above: Option<String>,
    pub cuts: Option<Vec<String>>,
    pub piece_length: Option<String>,
    pub down_to: Option<String>,
    pub limbs: Option<Vec<LimbIn>>,
    /// lower rigging points to move down to as the stem comes down
    pub lower_points: Option<Vec<String>>,
    /// how long the lowering rope is
    pub rope_length: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimbIn {
    pub name: String,
    pub height: String,
    pub diameter: String,
    pub length: String,
    pub rise: Option<String>,
    pub piece_length: Option<String>,
}

/// The rigging as read and checked: the rig and the pieces it is to lower.
#[derive(Debug, Clone, PartialEq)]
pub struct Rig {
    pub takedown: Takedown,
    pub pieces: Vec<Piece>,
    /// the limbs' pieces, taken off before the stem, each tip first
    pub limbs: Vec<LimbPiece>,
    /// the limbs as they grow
    pub limb_shapes: Vec<Limb>,
}

/// How far across a tree's crown is, when the job does not say: two fifths of its height
/// for a broadleaf, a quarter for a conifer, whose crown is a narrow spire.
pub fn crown_spread(tree: &Tree) -> f64 {
    tree.stem.height * if tree.species.conifer { 0.25 } else { 0.4 }
}

/// The felling as read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Fell {
    pub bearing: f64,
    /// the height of the cut above the ground, m
    pub stump: f64,
    pub plan: Plan,
    pub zone: Zone,
    pub targets: Vec<Target>,
    /// how far each felling wedge lifts, m
    pub wedge_height: f64,
    pub pull: Option<PullLine>,
    /// how far along each escape route must be clear, m
    pub escape_clear: f64,
    /// how far across the crown is taken to be, m
    pub crown_spread: f64,
    /// the ground's fall along the line of fall, degrees, downhill positive
    pub slope: f64,
}

/// The job as read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub name: String,
    pub tree: Tree,
    pub fell: Option<Fell>,
    pub rig: Option<Rig>,
    pub crane: Option<Crane>,
}

fn field(name: &str, e: Error) -> Error {
    Error::Job(format!("{name}: {e}"))
}

fn quantity(name: &str, text: &str, kind: Kind) -> Result<f64> {
    units::parse(text, kind).map_err(|e| field(name, e))
}

fn optional(name: &str, text: &Option<String>, kind: Kind, default: f64) -> Result<f64> {
    match text {
        Some(t) => quantity(name, t, kind),
        None => Ok(default),
    }
}

fn form(text: &str) -> Result<Form> {
    match text.trim().to_lowercase().as_str() {
        "cone" => Ok(Form::Cone),
        "paraboloid" => Ok(Form::Paraboloid),
        "neiloid" => Ok(Form::Neiloid),
        other => other.parse::<f64>().map(Form::Exponent).map_err(|_| {
            Error::Job(format!(
                "tree.form: {other:?} is not cone, paraboloid, neiloid or a number"
            ))
        }),
    }
}

fn moisture(text: &str) -> Result<Moisture> {
    let t = text.trim().to_lowercase();
    match t.as_str() {
        "green" => Ok(Moisture::Green),
        "seasoned" => Ok(Moisture::Seasoned),
        _ => t
            .strip_suffix('%')
            .and_then(|p| p.trim().parse::<f64>().ok())
            .filter(|p| p.is_finite() && *p >= 0.0)
            .map(|p| Moisture::Content(p / 100.0))
            .ok_or_else(|| {
                Error::Job(format!(
                    "tree.moisture: {text:?} is not green, seasoned or a percentage"
                ))
            }),
    }
}

impl TreeIn {
    fn height(&self) -> Result<f64> {
        match (&self.height, &self.sighting) {
            (Some(h), None) => quantity("tree.height", h, Kind::Length),
            (None, Some(s)) => {
                let sighting = Sighting {
                    distance: quantity("tree.sighting.distance", &s.distance, Kind::Length)?,
                    slope: optional("tree.sighting.slope", &s.slope, Kind::Angle, 0.0)?,
                    top: quantity("tree.sighting.top", &s.top, Kind::Angle)?,
                    base: quantity("tree.sighting.base", &s.base, Kind::Angle)?,
                };
                let lean = optional("tree.lean", &self.lean, Kind::Angle, 0.0)?;
                match s.leaning.as_deref().map(|l| l.trim().to_lowercase()) {
                    None => sighting.height(),
                    Some(l) if l == "towards" => sighting.stem_length(lean, true),
                    Some(l) if l == "away" => sighting.stem_length(lean, false),
                    Some(l) => {
                        return Err(Error::Job(format!(
                            "tree.sighting.leaning: {l:?} is not towards or away"
                        )))
                    }
                }
                .map_err(|e| field("tree.sighting", e))
            }
            (Some(_), Some(_)) => Err(Error::Job(
                "tree: give a height or a sighting, not both".into(),
            )),
            (None, None) => Err(Error::Job("tree: give a height or a sighting".into())),
        }
    }

    fn dbh(&self) -> Result<Option<f64>> {
        match (&self.dbh, &self.girth) {
            (Some(d), None) => quantity("tree.dbh", d, Kind::Length).map(Some),
            (None, Some(g)) => quantity("tree.girth", g, Kind::Length)
                .map(|g| Some(crate::volume::diameter_from_girth(g))),
            (Some(_), Some(_)) => Err(Error::Job("tree: give a dbh or a girth, not both".into())),
            (None, None) => Ok(None),
        }
    }

    fn read(&self) -> Result<Tree> {
        let species = species::lookup(&self.species).ok_or_else(|| {
            Error::Job(format!(
                "tree.species: no species {:?}; did you mean {:?}?",
                self.species,
                species::nearest(&self.species).name
            ))
        })?;
        let height = self.height()?;
        let stem = match (&self.diameters, self.dbh()?) {
            (Some(ds), None) => {
                let mut pts = Vec::new();
                for (i, d) in ds.iter().enumerate() {
                    pts.push((
                        quantity(
                            &format!("tree.diameters[{i}].height"),
                            &d.height,
                            Kind::Length,
                        )?,
                        quantity(
                            &format!("tree.diameters[{i}].diameter"),
                            &d.diameter,
                            Kind::Length,
                        )?,
                    ));
                }
                Profile::measured(&pts, height).map_err(|e| field("tree.diameters", e))?
            }
            (None, Some(dbh)) => {
                let shape = match &self.form {
                    Some(f) => form(f)?,
                    None if species.conifer => Form::Paraboloid,
                    None => Form::Exponent(0.8),
                };
                Profile::taper(dbh, height, shape).map_err(|e| field("tree", e))?
            }
            (Some(_), Some(_)) => {
                return Err(Error::Job("tree: give diameters or a dbh, not both".into()))
            }
            (None, None) => {
                return Err(Error::Job("tree: give a dbh, a girth or diameters".into()))
            }
        };
        let mut t = Tree::new(species, stem);
        if let Some(m) = &self.moisture {
            t.moisture = moisture(m)?;
        }
        t.crown = self.crown.unwrap_or(tree::usual_crown(species));
        t.crown_base = optional(
            "tree.crown_base",
            &self.crown_base,
            Kind::Length,
            height / 2.0,
        )?;
        t.crown_offset = optional("tree.crown_offset", &self.crown_offset, Kind::Length, 0.0)?;
        t.crown_bearing = self.crown_bearing.unwrap_or(0.0);
        t.lean = optional("tree.lean", &self.lean, Kind::Angle, 0.0)?;
        t.lean_bearing = self.lean_bearing.unwrap_or(0.0);
        t.cavity = optional("tree.cavity", &self.cavity, Kind::Length, 0.0)?;
        t.balance(0.0).map_err(|e| field("tree", e))?;
        Ok(t)
    }
}

impl FellIn {
    fn read(&self, tree: &Tree) -> Result<Fell> {
        let stump = optional("fell.stump", &self.stump, Kind::Length, 0.3)?;
        let kind = match &self.notch {
            Some(n) => notch::Kind::parse(n).map_err(|e| field("fell.notch", e))?,
            None => notch::Kind::OpenFace,
        };
        let diameter = tree.stem.diameter(stump);
        let plan = Plan::new(kind, diameter, Rules::default()).map_err(|e| field("fell", e))?;
        let spread = optional(
            "fell.crown_spread",
            &self.crown_spread,
            Kind::Length,
            crown_spread(tree),
        )?;
        let zone = Zone::new(
            self.bearing,
            tree.stem.height,
            spread,
            self.error.unwrap_or(10.0),
        )
        .map_err(|e| field("fell", e))?;
        let slope = optional("fell.slope", &self.slope, Kind::Angle, 0.0)?;
        if slope.abs() >= 60.0 {
            return Err(Error::Job(format!(
                "fell.slope: a slope of {slope} degrees"
            )));
        }
        let zone = zone.on_slope(slope);
        let mut targets = Vec::new();
        for (i, t) in self.targets.iter().flatten().enumerate() {
            targets.push(Target {
                name: t.name.clone(),
                bearing: t.bearing,
                distance: quantity(
                    &format!("fell.targets[{i}].distance"),
                    &t.distance,
                    Kind::Length,
                )?,
                width: optional(
                    &format!("fell.targets[{i}].width"),
                    &t.width,
                    Kind::Length,
                    0.0,
                )?,
            });
        }
        let pull = match &self.pull {
            Some(p) => Some(PullLine {
                at: quantity("fell.pull.at", &p.at, Kind::Length)?,
                anchor: quantity("fell.pull.anchor", &p.anchor, Kind::Length)?,
                margin: p.margin.unwrap_or(1.5),
            }),
            None => None,
        };
        Ok(Fell {
            bearing: crate::zone::bearing(self.bearing),
            stump,
            plan,
            zone,
            targets,
            wedge_height: optional("fell.wedge_height", &self.wedge_height, Kind::Length, 0.03)?,
            pull,
            escape_clear: optional(
                "fell.escape_clear",
                &self.escape_clear,
                Kind::Length,
                crate::zone::ESCAPE,
            )?,
            slope: optional("fell.slope", &self.slope, Kind::Angle, 0.0)?,
            crown_spread: spread,
        })
    }
}

impl RigIn {
    fn read(&self, tree: &Tree) -> Result<Rig> {
        let rope = rope::lookup(&self.rope).map_err(|e| field("rig.rope", e))?;
        let names = self
            .knots
            .clone()
            .unwrap_or_else(|| vec!["running bowline".into()]);
        let ends = names
            .iter()
            .map(|k| knots::lookup(k).map_err(|e| field("rig.knots", e)))
            .collect::<Result<Vec<_>>>()?;
        let redirect = match self.redirect.as_deref().map(|r| r.trim().to_lowercase()) {
            None => Redirect::Block {
                efficiency: self.block_efficiency.unwrap_or(0.9),
            },
            Some(r) if r == "block" => Redirect::Block {
                efficiency: self.block_efficiency.unwrap_or(0.9),
            },
            Some(r) if r == "crotch" => Redirect::Crotch {
                friction: friction::BARK,
                angle: optional("rig.crotch_angle", &self.crotch_angle, Kind::Angle, 180.0)?,
            },
            Some(r) => {
                return Err(Error::Job(format!(
                    "rig.redirect: {r:?} is not block or crotch"
                )))
            }
        };
        let setup = Setup {
            rigged: Rigged {
                rope,
                ends,
                pin_ratio: self.pin_ratio,
            },
            length: 1.0,
            redirect,
            device: Device {
                wraps: self.wraps.unwrap_or(3.0),
                friction: friction::ALUMINIUM,
            },
            load_angle: 0.0,
            fall_angle: 0.0,
            factor: self.factor.unwrap_or(rope::DYNAMIC),
            hand: optional("rig.hand", &self.hand, Kind::Force, 0.3)?,
            let_run: self.let_run.unwrap_or(false),
            condition: self.condition.unwrap_or(1.0),
            block_wll: self
                .block_wll
                .as_ref()
                .map(|w| quantity("rig.block_wll", w, Kind::Force))
                .transpose()?,
            device_wll: self
                .device_wll
                .as_ref()
                .map(|w| quantity("rig.device_wll", w, Kind::Force))
                .transpose()?,
        };
        let point = quantity("rig.point", &self.point, Kind::Length)?;
        let device = optional("rig.device", &self.device, Kind::Length, 1.0)?;
        let slack = optional("rig.slack", &self.slack, Kind::Length, 0.3)?;
        let mut takedown =
            Takedown::new(setup, point, device, slack).map_err(|e| field("rig", e))?;
        takedown.reach = optional("rig.reach", &self.reach, Kind::Length, 0.0)?;
        takedown.rope_length = self
            .rope_length
            .as_ref()
            .map(|l| quantity("rig.rope_length", l, Kind::Length))
            .transpose()?;
        for (i, p) in self.lower_points.iter().flatten().enumerate() {
            let h = quantity(&format!("rig.lower_points[{i}]"), p, Kind::Length)?;
            if h <= device || h >= point {
                return Err(Error::Job(format!(
                    "rig.lower_points[{i}]: a point at {h} m is not between the device at {device} m and the top point at {point} m"
                )));
            }
            takedown.lower.push(h);
        }
        takedown.tie = match self.tie.as_deref().map(|t| t.trim().to_lowercase()) {
            None => Tie::Balance,
            Some(t) if t == "balance" => Tie::Balance,
            Some(t) if t == "butt" => Tie::Butt {
                above: optional("rig.tie_above", &self.tie_above, Kind::Length, 0.3)?,
            },
            Some(t) => return Err(Error::Job(format!("rig.tie: {t:?} is not balance or butt"))),
        };
        if point < tree.stem.height {
            takedown.spar = Some(SparTree {
                stem: tree.stem.clone(),
                species: tree.species,
                rot: self.rot.unwrap_or(0.0),
                factor: crate::spar::FACTOR,
            });
        }
        let pieces = match (&self.cuts, &self.piece_length) {
            (Some(cs), None) => {
                let hs = cs
                    .iter()
                    .enumerate()
                    .map(|(i, c)| quantity(&format!("rig.cuts[{i}]"), c, Kind::Length))
                    .collect::<Result<Vec<_>>>()?;
                pieces::cut(&tree.stem, tree.species, tree.moisture, &hs)
                    .map_err(|e| field("rig.cuts", e))?
            }
            (None, Some(l)) => {
                let length = quantity("rig.piece_length", l, Kind::Length)?;
                let down_to = optional("rig.down_to", &self.down_to, Kind::Length, device + 2.0)?;
                pieces::even(&tree.stem, tree.species, tree.moisture, length, down_to)
                    .map_err(|e| field("rig", e))?
            }
            (Some(_), Some(_)) => {
                return Err(Error::Job(
                    "rig: give cuts or a piece_length, not both".into(),
                ))
            }
            (None, None) => return Err(Error::Job("rig: give the cuts or a piece_length".into())),
        };
        let mut limbs = Vec::new();
        let mut limb_shapes = Vec::new();
        for (i, l) in self.limbs.iter().flatten().enumerate() {
            let at = |f: &str| format!("rig.limbs[{i}].{f}");
            let limb = Limb {
                name: l.name.clone(),
                height: quantity(&at("height"), &l.height, Kind::Length)?,
                diameter: quantity(&at("diameter"), &l.diameter, Kind::Length)?,
                length: quantity(&at("length"), &l.length, Kind::Length)?,
                rise: optional(&at("rise"), &l.rise, Kind::Angle, 0.0)?,
            };
            let length = optional(&at("piece_length"), &l.piece_length, Kind::Length, 1.5)?;
            limbs.extend(
                limb.cut(tree.species, tree.moisture, length)
                    .map_err(|e| field(&format!("rig.limbs[{i}]"), e))?,
            );
            limb_shapes.push(limb);
        }
        Ok(Rig {
            takedown,
            pieces,
            limbs,
            limb_shapes,
        })
    }
}

impl CraneIn {
    fn read(&self, tree: &Tree, rig: Option<&Rig>) -> Result<Crane> {
        let chart = crate::crane::Chart::parse(&self.chart).map_err(|e| field("crane.chart", e))?;
        let pieces = match (&self.cuts, rig) {
            (Some(cs), _) => {
                let hs = cs
                    .iter()
                    .enumerate()
                    .map(|(i, c)| quantity(&format!("crane.cuts[{i}]"), c, Kind::Length))
                    .collect::<Result<Vec<_>>>()?;
                pieces::cut(&tree.stem, tree.species, tree.moisture, &hs)
                    .map_err(|e| field("crane.cuts", e))?
            }
            (None, Some(r)) => r.pieces.clone(),
            (None, None) => {
                return Err(Error::Job(
                    "crane: give the cuts, or a [rig] to take them from".into(),
                ))
            }
        };
        Ok(Crane {
            chart,
            radius: quantity("crane.radius", &self.radius, Kind::Length)?,
            land: self
                .land
                .as_ref()
                .map(|l| quantity("crane.land", l, Kind::Length))
                .transpose()?,
            rigging: optional("crane.rigging", &self.rigging, Kind::Mass, 150.0)?,
            margin: self.margin.unwrap_or(0.2),
            pieces,
        })
    }
}

/// The line and column, both from one, of a byte offset into a text.
pub fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..text.floor_char_boundary_compat(offset)];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, column)
}

trait FloorBoundary {
    fn floor_char_boundary_compat(&self, i: usize) -> usize;
}

impl FloorBoundary for str {
    /// The nearest char boundary at or before a byte offset, as str::floor_char_boundary
    /// will be once it is stable.
    fn floor_char_boundary_compat(&self, i: usize) -> usize {
        let mut i = i.min(self.len());
        while !self.is_char_boundary(i) {
            i -= 1;
        }
        i
    }
}

/// A TOML error as "file:line:column: what is wrong", with the field it is in when the
/// error is about a field.
fn syntax(text: &str, file: &str, e: &toml::de::Error) -> String {
    match e.span() {
        Some(span) => {
            let (line, column) = position(text, span.start);
            format!("{file}:{line}:{column}: {}", e.message())
        }
        None => format!("{file}: {}", e.message()),
    }
}

/// Reads a job from its text, naming the file in any error.
pub fn parse(text: &str, file: &str) -> Result<Job> {
    let f: File = toml::from_str(text).map_err(|e| Error::Job(syntax(text, file, &e)))?;
    let tree = f.tree.read()?;
    let fell = f.fell.as_ref().map(|fl| fl.read(&tree)).transpose()?;
    let rig = f.rig.as_ref().map(|r| r.read(&tree)).transpose()?;
    let crane = f
        .crane
        .as_ref()
        .map(|c| c.read(&tree, rig.as_ref()))
        .transpose()?;
    Ok(Job {
        name: f.name.unwrap_or_else(|| file.to_string()),
        tree,
        fell,
        rig,
        crane,
    })
}

/// Reads a job from a file.
pub fn read(path: &std::path::Path) -> Result<Job> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::Job(format!("{}: {e}", path.display())))?;
    parse(&text, &path.display().to_string())
}
