//! What a cubic metre of each tree weighs, green as it stands or seasoned as it lies, and
//! how strong its wood is in bending. The figures are typical of each species as the
//! timber tables and arborists' weight charts give them; a particular tree can be ten or
//! twenty per cent either side, more for a hollow or a wet one.

/// One species of tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Species {
    pub name: &'static str,
    /// other names it is looked up by
    pub aliases: &'static [&'static str],
    /// kg per cubic metre of wood as felled
    pub green: f64,
    /// kg per cubic metre at twelve per cent moisture, as firewood or sawn timber
    pub seasoned: f64,
    /// modulus of rupture of the green wood, MPa: the bending stress at which it breaks
    pub strength: f64,
    /// a conifer, whose stem tapers less and whose limbs are lighter than a broadleaf's
    pub conifer: bool,
}

macro_rules! species {
    ($name:expr, [$($alias:expr),*], $green:expr, $seasoned:expr, $strength:expr, $conifer:expr) => {
        Species { name: $name, aliases: &[$($alias),*], green: $green, seasoned: $seasoned, strength: $strength, conifer: $conifer }
    };
}

/// Every species known, broadleaves first.
pub const ALL: &[Species] = &[
    species!(
        "english oak",
        ["oak", "pedunculate oak", "quercus robur"],
        1070.0,
        720.0,
        59.0,
        false
    ),
    species!("red oak", ["quercus rubra"], 1010.0, 660.0, 57.0, false),
    species!(
        "ash",
        ["european ash", "fraxinus excelsior"],
        860.0,
        710.0,
        66.0,
        false
    ),
    species!("beech", ["fagus sylvatica"], 980.0, 720.0, 62.0, false),
    species!(
        "sycamore",
        ["acer pseudoplatanus"],
        900.0,
        630.0,
        58.0,
        false
    ),
    species!(
        "sugar maple",
        ["maple", "acer saccharum"],
        900.0,
        705.0,
        65.0,
        false
    ),
    species!(
        "silver birch",
        ["birch", "betula pendula"],
        930.0,
        670.0,
        50.0,
        false
    ),
    species!(
        "horse chestnut",
        ["aesculus hippocastanum"],
        950.0,
        510.0,
        40.0,
        false
    ),
    species!(
        "sweet chestnut",
        ["chestnut", "castanea sativa"],
        1000.0,
        560.0,
        48.0,
        false
    ),
    species!(
        "lime",
        ["linden", "basswood", "tilia"],
        830.0,
        560.0,
        42.0,
        false
    ),
    species!(
        "cherry",
        ["wild cherry", "prunus avium"],
        920.0,
        610.0,
        55.0,
        false
    ),
    species!(
        "london plane",
        ["plane", "platanus"],
        950.0,
        620.0,
        50.0,
        false
    ),
    species!("walnut", ["juglans regia"], 930.0, 650.0, 66.0, false),
    species!("elm", ["ulmus"], 1000.0, 560.0, 42.0, false),
    species!("poplar", ["populus", "aspen"], 880.0, 450.0, 35.0, false),
    species!("willow", ["salix"], 900.0, 450.0, 33.0, false),
    species!(
        "eucalyptus",
        ["blue gum", "gum"],
        1100.0,
        850.0,
        70.0,
        false
    ),
    species!(
        "scots pine",
        ["pine", "pinus sylvestris"],
        830.0,
        510.0,
        42.0,
        true
    ),
    species!(
        "douglas fir",
        ["pseudotsuga menziesii"],
        720.0,
        530.0,
        52.0,
        true
    ),
    species!(
        "norway spruce",
        ["spruce", "picea abies"],
        780.0,
        450.0,
        38.0,
        true
    ),
    species!(
        "larch",
        ["european larch", "larix"],
        820.0,
        590.0,
        50.0,
        true
    ),
    species!(
        "western red cedar",
        ["red cedar", "thuja plicata"],
        520.0,
        380.0,
        36.0,
        true
    ),
    species!(
        "leyland cypress",
        ["leylandii", "cupressus x leylandii"],
        900.0,
        500.0,
        40.0,
        true
    ),
];

/// How wet the wood is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moisture {
    /// as felled
    Green,
    /// twelve per cent of its dry weight water
    Seasoned,
    /// a moisture content as a fraction of the oven dry weight, 0.45 for 45%
    Content(f64),
}

/// The species whose wood splits up the stem under a strong forward lean when the back
/// cut frees it too fast: the barber chair.
const SPLITTERS: &[&str] = &[
    "ash",
    "english oak",
    "red oak",
    "sycamore",
    "sugar maple",
    "elm",
    "eucalyptus",
];

impl Species {
    /// Whether the wood is known to barber chair.
    pub fn splits(&self) -> bool {
        SPLITTERS.contains(&self.name)
    }

    /// The oven dry mass of wood in a cubic metre of the standing tree, kg: the basic
    /// density, taken here as four fifths of the seasoned density, the wood shrinking by a
    /// tenth as it dries and the water at twelve per cent gone.
    pub fn basic(&self) -> f64 {
        self.seasoned * 0.8
    }

    /// The moisture content of the green wood as a fraction of its dry weight.
    pub fn green_moisture(&self) -> f64 {
        self.green / self.basic() - 1.0
    }

    /// The mass of a cubic metre of the wood at a moisture, kg. A content is taken over
    /// the volume of the wood as it grew: a log cut and left loses weight long before it
    /// shrinks.
    pub fn density(&self, moisture: Moisture) -> f64 {
        match moisture {
            Moisture::Green => self.green,
            Moisture::Seasoned => self.seasoned,
            Moisture::Content(mc) => self.basic() * (1.0 + mc.max(0.0)),
        }
    }
}

/// Finds a species by its name or one of its other names, ignoring case and spaces at
/// the ends.
pub fn lookup(name: &str) -> Option<&'static Species> {
    let n = name.trim().to_lowercase();
    ALL.iter()
        .find(|s| s.name == n || s.aliases.contains(&n.as_str()))
}

/// The names of every species, in the order of the table.
pub fn names() -> Vec<&'static str> {
    ALL.iter().map(|s| s.name).collect()
}

/// The species whose name is nearest to one that is not known, for a "did you mean".
pub fn nearest(name: &str) -> &'static Species {
    let n = name.trim().to_lowercase();
    ALL.iter()
        .flat_map(|s| {
            std::iter::once(s.name)
                .chain(s.aliases.iter().copied())
                .map(move |a| (s, a))
        })
        .min_by_key(|(_, a)| distance(&n, a))
        .map(|(s, _)| s)
        .expect("the table is not empty")
}

/// The edit distance between two names: letters put in, taken out or changed.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let here = row[j + 1];
            row[j + 1] = if ca == *cb {
                prev
            } else {
                1 + prev.min(here).min(row[j])
            };
            prev = here;
        }
    }
    row[b.len()]
}
