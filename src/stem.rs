//! The shape of a stem from the ground to its top: how thick it is at any height, so the
//! pieces it is cut into can be weighed before they are cut.
//!
//! Either the stem is measured at a few heights, a climber calling down diameters with a
//! tape as they go up, or it is taken to taper from its diameter at breast height to
//! nothing at the top in one of the shapes foresters use: a cone, a paraboloid (fuller,
//! like the long stem of a conifer) or a neiloid (hollow sided, like the swelling butt).

/// Breast height, m: where a stem's diameter is measured.
pub const BREAST_HEIGHT: f64 = 1.3;

/// How a stem tapers to its top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Form {
    Cone,
    Paraboloid,
    Neiloid,
    /// the diameter falls as the height left to the top raised to this power: 1 is a
    /// cone, a half a paraboloid, three halves a neiloid
    Exponent(f64),
}

impl Form {
    fn exponent(self) -> f64 {
        match self {
            Form::Cone => 1.0,
            Form::Paraboloid => 0.5,
            Form::Neiloid => 1.5,
            Form::Exponent(p) => p,
        }
    }
}

/// A stem's diameters up its height.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// the height of the top, m
    pub height: f64,
    shape: Shape,
}

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Taper {
        dbh: f64,
        exponent: f64,
    },
    /// heights and diameters, rising, the last at the top with a diameter of nought
    Measured(Vec<(f64, f64)>),
}

/// A profile that cannot be drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileError(pub String);

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ProfileError {}

impl Profile {
    /// A stem of a diameter at breast height tapering to a top of the given height.
    pub fn taper(dbh: f64, height: f64, form: Form) -> Result<Profile, ProfileError> {
        let p = form.exponent();
        if dbh.is_nan() || dbh <= 0.0 || height.is_nan() || height <= BREAST_HEIGHT {
            return Err(ProfileError(format!(
                "a stem {dbh} m through at breast height and {height} m tall"
            )));
        }
        if p.is_nan() || p <= 0.0 || p > 3.0 {
            return Err(ProfileError(format!("a taper exponent of {p}")));
        }
        Ok(Profile {
            height,
            shape: Shape::Taper { dbh, exponent: p },
        })
    }

    /// A stem measured at heights, each a pair of height and diameter. The stem runs
    /// straight between them, at the lowest diameter below the lowest, and tapers from
    /// the highest to nothing at the top.
    pub fn measured(points: &[(f64, f64)], height: f64) -> Result<Profile, ProfileError> {
        let mut pts: Vec<(f64, f64)> = points.to_vec();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if pts.is_empty() {
            return Err(ProfileError("no diameters measured".into()));
        }
        for w in pts.windows(2) {
            if w[0].0 == w[1].0 {
                return Err(ProfileError(format!("two diameters at {} m", w[0].0)));
            }
        }
        for &(z, d) in &pts {
            if !(z >= 0.0 && z < height && d > 0.0 && d.is_finite()) {
                return Err(ProfileError(format!(
                    "a diameter of {d} m at {z} m on a stem {height} m tall"
                )));
            }
        }
        pts.push((height, 0.0));
        Ok(Profile {
            height,
            shape: Shape::Measured(pts),
        })
    }

    /// The diameter at a height, m; nought above the top.
    pub fn diameter(&self, z: f64) -> f64 {
        if z >= self.height {
            return 0.0;
        }
        match &self.shape {
            Shape::Taper { dbh, exponent } => {
                let left = (self.height - z.max(0.0)) / (self.height - BREAST_HEIGHT);
                dbh * left.powf(*exponent)
            }
            Shape::Measured(pts) => {
                if z <= pts[0].0 {
                    return pts[0].1;
                }
                let i = pts.partition_point(|p| p.0 <= z);
                let (z0, d0) = pts[i - 1];
                let (z1, d1) = pts[i];
                d0 + (d1 - d0) * (z - z0) / (z1 - z0)
            }
        }
    }

    /// The volume of the stem between two heights, m3, by Simpson's rule.
    pub fn volume(&self, from: f64, to: f64) -> f64 {
        self.integrate(from, to, |_| 1.0)
    }

    /// The height of the centre of gravity of the stem between two heights.
    pub fn centre(&self, from: f64, to: f64) -> f64 {
        let v = self.volume(from, to);
        if v == 0.0 {
            return (from + to) / 2.0;
        }
        self.integrate(from, to, |z| z) / v
    }

    /// The stem's whole volume, ground to top.
    pub fn total(&self) -> f64 {
        self.volume(0.0, self.height)
    }

    fn integrate(&self, from: f64, to: f64, weight: impl Fn(f64) -> f64) -> f64 {
        let (a, b) = (from.max(0.0), to.min(self.height));
        if b <= a {
            return 0.0;
        }
        // a measured stem bends at each measurement, which Simpson's rule cannot cross, so
        // each straight run between them is integrated on its own
        let mut cuts = vec![a];
        if let Shape::Measured(pts) = &self.shape {
            cuts.extend(pts.iter().map(|p| p.0).filter(|&z| z > a && z < b));
        }
        cuts.push(b);
        cuts.windows(2)
            .map(|w| {
                simpson(w[0], w[1], |z| {
                    crate::volume::area(self.diameter(z)) * weight(z)
                })
            })
            .sum()
    }
}

/// Simpson's rule over one smooth run.
fn simpson(a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
    const N: usize = 200;
    let h = (b - a) / N as f64;
    let mut sum = f(a) + f(b);
    for i in 1..N {
        sum += f(a + h * i as f64) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * h / 3.0
}
