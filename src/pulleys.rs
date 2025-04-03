//! Mechanical advantage systems, for pulling a tree over, tensioning a speedline or
//! lifting a piece off a roof.
//!
//! A system is the rope from the hauler's hands through a run of sheaves to where its end
//! is tied. Each sheave is fixed to the anchor or moves with the load, and the end is tied
//! to one or the other. The hauler's pull runs round each sheave losing a little to its
//! friction; every leg of rope that pulls on the load adds its tension. With no friction a
//! system's advantage is just the count of legs on the load.

use crate::error::{Error, Result};

/// A sheave, or where the rope's end is tied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// a sheave on the anchor
    Fixed,
    /// a sheave on the load
    Moving,
}

/// Where the rope's end is tied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Anchor,
    Load,
}

/// A rope through sheaves.
#[derive(Debug, Clone, PartialEq)]
pub struct System {
    pub parts: Vec<Part>,
    pub end: End,
}

impl System {
    /// Reads a system as its sheaves in order from the hauler, M for moving and F for
    /// fixed, then A or L for where the end is tied: "MFL" is a three to one Z rig. The
    /// usual names "1:1" to "9:1" are known too.
    pub fn parse(text: &str) -> Result<System> {
        let t = text.trim().to_uppercase();
        let named = match t.as_str() {
            "1:1" => Some("FL"),
            "2:1" => Some("MA"),
            "3:1" => Some("MFL"),
            "4:1" => Some("MFMA"),
            "5:1" => Some("MFMFL"),
            "6:1" => Some("MFMFMA"),
            _ => None,
        };
        let code = named.unwrap_or(&t).replace([' ', '-'], "");
        let bad = || {
            Error::Pulleys(format!(
                "{text:?} is not a pulley system such as 3:1 or MFL"
            ))
        };
        // split off the last letter by characters, not bytes, so any text is safe
        let mut letters = code.chars();
        let end = match letters.next_back() {
            Some('A') => End::Anchor,
            Some('L') => End::Load,
            _ => return Err(bad()),
        };
        let sheaves = letters.as_str();
        let parts = sheaves
            .chars()
            .map(|c| match c {
                'M' => Ok(Part::Moving),
                'F' => Ok(Part::Fixed),
                _ => Err(bad()),
            })
            .collect::<Result<Vec<_>>>()?;
        if parts.is_empty() && end == End::Anchor {
            return Err(Error::Pulleys(
                "a rope tied to the anchor and nothing else".into(),
            ));
        }
        Ok(System { parts, end })
    }

    /// The tension of each leg of rope, from the hauler's to the end, for a pull of one,
    /// each sheave passing on `efficiency` of what comes in.
    fn legs(&self, efficiency: f64) -> Vec<f64> {
        (0..=self.parts.len())
            .map(|i| efficiency.powi(i as i32))
            .collect()
    }

    /// How many times the hauler's pull the load feels, through sheaves of an efficiency.
    pub fn advantage(&self, efficiency: f64) -> Result<f64> {
        if efficiency.is_nan() || efficiency <= 0.0 || efficiency > 1.0 {
            return Err(Error::Pulleys(format!("sheaves {efficiency} efficient")));
        }
        let legs = self.legs(efficiency);
        let mut on_load = 0.0;
        for (i, p) in self.parts.iter().enumerate() {
            if *p == Part::Moving {
                // a moving sheave is pulled by the legs either side of it
                on_load += legs[i] + legs[i + 1];
            }
        }
        if self.end == End::Load {
            on_load += legs[self.parts.len()];
        }
        if self.parts.is_empty() {
            // the hauler holds the load straight on the rope
            on_load = 1.0;
        }
        Ok(on_load)
    }

    /// The advantage with no friction: the legs on the load.
    pub fn ideal(&self) -> f64 {
        self.advantage(1.0).expect("one is a sound efficiency")
    }

    /// The pull a hauler must make to hold or lift a load, kN.
    pub fn haul(&self, load: f64, efficiency: f64) -> Result<f64> {
        if load.is_nan() || load < 0.0 {
            return Err(Error::Pulleys(format!("a load of {load} kN")));
        }
        Ok(load / self.advantage(efficiency)?)
    }

    /// The system written as its code.
    pub fn code(&self) -> String {
        let mut s: String = self
            .parts
            .iter()
            .map(|p| if *p == Part::Moving { 'M' } else { 'F' })
            .collect();
        s.push(if self.end == End::Load { 'L' } else { 'A' });
        s
    }
}

/// The advantage of one system hauling on the hauling end of another: they multiply.
pub fn compound(systems: &[&System], efficiency: f64) -> Result<f64> {
    if systems.is_empty() {
        return Err(Error::Pulleys("no systems to put together".into()));
    }
    systems
        .iter()
        .map(|s| s.advantage(efficiency))
        .product::<Result<f64>>()
}
