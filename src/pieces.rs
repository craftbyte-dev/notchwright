//! The pieces a stem is cut into, from the top down as a tree is taken apart, each with
//! its length, volume, mass and centre of gravity.

use crate::error::{Error, Result};
use crate::species::{Moisture, Species};
use crate::stem::Profile;

/// One piece of stem, between two cuts.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// the heights of its lower and upper cut, m
    pub from: f64,
    pub to: f64,
    /// its diameters at the lower and upper cut, m
    pub butt: f64,
    pub tip: f64,
    pub volume: f64,
    /// kg
    pub mass: f64,
    /// the height of its centre of gravity as it stands, m
    pub centre: f64,
}

impl Piece {
    pub fn length(&self) -> f64 {
        self.to - self.from
    }

    /// How far its centre of gravity lies from its butt, along it: where to tie on so it
    /// comes down butt first.
    pub fn balance(&self) -> f64 {
        self.centre - self.from
    }
}

/// Weighs one piece between two heights.
pub fn piece(
    profile: &Profile,
    species: &Species,
    moisture: Moisture,
    from: f64,
    to: f64,
) -> Piece {
    let volume = profile.volume(from, to);
    Piece {
        from,
        to,
        butt: profile.diameter(from),
        tip: profile.diameter(to),
        volume,
        mass: volume * species.density(moisture),
        centre: profile.centre(from, to),
    }
}

/// Cuts the stem at the given heights and weighs each piece, the topmost first, as they
/// come down. The top piece runs to the top of the stem and the last stops at the lowest
/// cut; what stands below it is the stump or the standing spar.
pub fn cut(
    profile: &Profile,
    species: &Species,
    moisture: Moisture,
    heights: &[f64],
) -> Result<Vec<Piece>> {
    let mut hs: Vec<f64> = heights.to_vec();
    hs.sort_by(|a, b| b.total_cmp(a));
    if hs.is_empty() {
        return Err(Error::Cut("no cuts to make".into()));
    }
    if let Some(&bad) = hs.iter().find(|&&h| !(0.0..profile.height).contains(&h)) {
        return Err(Error::Cut(format!(
            "a cut at {bad} m is not on a stem {} m tall",
            profile.height
        )));
    }
    if let Some(w) = hs.windows(2).find(|w| w[0] == w[1]) {
        return Err(Error::Cut(format!("two cuts at {} m", w[0])));
    }
    let mut out = Vec::with_capacity(hs.len());
    let mut above = profile.height;
    for h in hs {
        out.push(piece(profile, species, moisture, h, above));
        above = h;
    }
    Ok(out)
}

/// Cuts the stem into pieces of a length from the top down to a height. When the length
/// does not go evenly the last piece is shorter, or longer when what is left would be
/// less than half a piece.
pub fn even(
    profile: &Profile,
    species: &Species,
    moisture: Moisture,
    length: f64,
    down_to: f64,
) -> Result<Vec<Piece>> {
    if length.is_nan() || length <= 0.0 {
        return Err(Error::Cut(format!("pieces {length} m long")));
    }
    let mut heights = Vec::new();
    let mut h = profile.height - length;
    while h > down_to + 1e-9 {
        heights.push(h);
        h -= length;
    }
    // a last piece shorter than half the rest goes with the piece above it
    if let Some(&last) = heights.last() {
        if last - down_to < length / 2.0 {
            heights.pop();
        }
    }
    heights.push(down_to);
    cut(profile, species, moisture, &heights)
}

/// The total mass of the pieces, kg.
pub fn total(pieces: &[Piece]) -> f64 {
    pieces.iter().map(|p| p.mass).sum()
}

/// The heaviest piece.
pub fn heaviest(pieces: &[Piece]) -> Option<&Piece> {
    pieces.iter().max_by(|a, b| a.mass.total_cmp(&b.mass))
}
