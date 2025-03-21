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
use crate::height::Sighting;
use crate::notch::{self, Plan, Rules};
use crate::species::{self, Moisture};
use crate::stem::{Form, Profile};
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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SightingIn {
    pub distance: String,
    pub slope: Option<String>,
    pub top: String,
    pub base: String,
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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetIn {
    pub name: String,
    pub bearing: f64,
    pub distance: String,
    pub width: Option<String>,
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
}

/// The job as read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub name: String,
    pub tree: Tree,
    pub fell: Option<Fell>,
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
                sighting.height().map_err(|e| field("tree.sighting", e))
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
            tree.stem.height / 3.0,
        )?;
        let zone = Zone::new(
            self.bearing,
            tree.stem.height,
            spread,
            self.error.unwrap_or(10.0),
        )
        .map_err(|e| field("fell", e))?;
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
        Ok(Fell {
            bearing: crate::zone::bearing(self.bearing),
            stump,
            plan,
            zone,
            targets,
        })
    }
}

/// Reads a job from its text, naming the file in any error.
pub fn parse(text: &str, file: &str) -> Result<Job> {
    let f: File =
        toml::from_str(text).map_err(|e| Error::Job(format!("{file}: {}", e.message())))?;
    let tree = f.tree.read()?;
    let fell = f.fell.as_ref().map(|fl| fl.read(&tree)).transpose()?;
    Ok(Job {
        name: f.name.unwrap_or_else(|| file.to_string()),
        tree,
        fell,
    })
}

/// Reads a job from a file.
pub fn read(path: &std::path::Path) -> Result<Job> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::Job(format!("{}: {e}", path.display())))?;
    parse(&text, &path.display().to_string())
}
