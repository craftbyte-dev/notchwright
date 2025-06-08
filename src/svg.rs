//! Drawings as SVG: the tree in elevation with its cuts and rigging, for the job sheet.
//!
//! The drawing is in metres, the y axis turned up the way a tree grows, and scaled to a
//! width in pixels when it is written out.

use std::fmt::Write;

/// A drawing being built.
#[derive(Debug, Clone)]
pub struct Drawing {
    title: String,
    shapes: Vec<String>,
    // the extent drawn so far, in metres
    min: (f64, f64),
    max: (f64, f64),
}

/// Escapes text for an SVG element.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Drawing {
    pub fn new(title: &str) -> Drawing {
        Drawing {
            title: title.to_string(),
            shapes: Vec::new(),
            min: (f64::INFINITY, f64::INFINITY),
            max: (f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }

    fn grow(&mut self, x: f64, y: f64) {
        self.min = (self.min.0.min(x), self.min.1.min(y));
        self.max = (self.max.0.max(x), self.max.1.max(y));
    }

    /// A line through points, in metres.
    pub fn line(&mut self, points: &[(f64, f64)], class: &str) {
        for &(x, y) in points {
            self.grow(x, y);
        }
        let pts: Vec<String> = points
            .iter()
            .map(|(x, y)| format!("{x:.3},{:.3}", -y))
            .collect();
        self.shapes.push(format!(
            "<polyline class=\"{class}\" points=\"{}\"/>",
            pts.join(" ")
        ));
    }

    /// A closed outline.
    pub fn polygon(&mut self, points: &[(f64, f64)], class: &str) {
        for &(x, y) in points {
            self.grow(x, y);
        }
        let pts: Vec<String> = points
            .iter()
            .map(|(x, y)| format!("{x:.3},{:.3}", -y))
            .collect();
        self.shapes.push(format!(
            "<polygon class=\"{class}\" points=\"{}\"/>",
            pts.join(" ")
        ));
    }

    /// A circle at a point, its radius in metres.
    pub fn circle(&mut self, at: (f64, f64), r: f64, class: &str) {
        self.grow(at.0 - r, at.1 - r);
        self.grow(at.0 + r, at.1 + r);
        self.shapes.push(format!(
            "<circle class=\"{class}\" cx=\"{:.3}\" cy=\"{:.3}\" r=\"{r:.3}\"/>",
            at.0, -at.1
        ));
    }

    /// An ellipse about a centre.
    pub fn ellipse(&mut self, at: (f64, f64), rx: f64, ry: f64, class: &str) {
        self.grow(at.0 - rx, at.1 - ry);
        self.grow(at.0 + rx, at.1 + ry);
        self.shapes.push(format!(
            "<ellipse class=\"{class}\" cx=\"{:.3}\" cy=\"{:.3}\" rx=\"{rx:.3}\" ry=\"{ry:.3}\"/>",
            at.0, -at.1
        ));
    }

    /// A label with its left end at a point.
    pub fn text(&mut self, at: (f64, f64), text: &str) {
        self.grow(at.0, at.1);
        self.shapes.push(format!(
            "<text x=\"{:.3}\" y=\"{:.3}\">{}</text>",
            at.0,
            -at.1,
            escape(text)
        ));
    }

    /// How many shapes the drawing holds.
    pub fn len(&self) -> usize {
        self.shapes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    /// The drawing as an SVG document `width` pixels wide, with a margin round it.
    pub fn render(&self, width: f64) -> String {
        let (w, h) = if self.is_empty() {
            (1.0, 1.0)
        } else {
            (self.max.0 - self.min.0, self.max.1 - self.min.1)
        };
        let margin = 0.08 * w.max(h).max(1.0);
        let (x0, y0) = if self.is_empty() {
            (0.0, -1.0)
        } else {
            (self.min.0 - margin, -self.max.1 - margin)
        };
        let (vw, vh) = (w + 2.0 * margin, h + 2.0 * margin);
        let height = width * vh / vw;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"{x0:.3} {y0:.3} {vw:.3} {vh:.3}\">"
        );
        let _ = writeln!(out, "<title>{}</title>", escape(&self.title));
        let font = vh / 45.0;
        let stroke = vh / 600.0;
        let _ = writeln!(
            out,
            "<style>polyline,polygon,circle,ellipse{{fill:none;stroke:#333;stroke-width:{stroke:.4}}} .stem{{fill:#d9c3a0}} .crown{{fill:#cfe3c4;stroke:#7a9a6a}} .cut{{stroke:#b22}} .rope{{stroke:#1a5fb4;stroke-dasharray:{d:.3}}} .ground{{stroke:#666}} .point{{fill:#1a5fb4}} text{{font:{font:.3}px sans-serif;fill:#222}}</style>",
            d = 4.0 * stroke
        );
        for s in &self.shapes {
            let _ = writeln!(out, "{s}");
        }
        out.push_str("</svg>\n");
        out
    }
}

/// The takedown of a job drawn in elevation: the stem to scale, the crown, the ground,
/// each cut with its piece's weight, and the rigging point with the lowering line.
pub fn takedown(job: &crate::job::Job) -> Drawing {
    let t = &job.tree;
    let mut d = Drawing::new(&job.name);
    let h = t.stem.height;
    let steps = 60;
    let side = |sign: f64| -> Vec<(f64, f64)> {
        (0..=steps)
            .map(|i| {
                let z = h * i as f64 / steps as f64;
                (sign * t.stem.diameter(z) / 2.0, z)
            })
            .collect()
    };
    let crown_mid = (t.crown_base + h) / 2.0;
    let spread = (h - t.crown_base) / 3.0 + t.stem.diameter(t.crown_base);
    d.ellipse((0.0, crown_mid), spread, (h - t.crown_base) / 2.0, "crown");
    let mut outline = side(-1.0);
    outline.extend(side(1.0).into_iter().rev());
    d.polygon(&outline, "stem");
    let ground = h / 3.0;
    d.line(&[(-ground, 0.0), (ground, 0.0)], "ground");
    if let Some(rig) = &job.rig {
        for p in &rig.pieces {
            let half = t.stem.diameter(p.from) / 2.0 + 0.3;
            d.line(&[(-half, p.from), (half, p.from)], "cut");
            d.text(
                (half + 0.3, (p.from + p.to) / 2.0),
                &format!("{:.0} kg", p.mass),
            );
        }
        // each limb out from the stem's right side at its rise, a dot at each piece
        for l in &rig.limb_shapes {
            let (sin, cos) = l.rise.to_radians().sin_cos();
            let root = (t.stem.diameter(l.height) / 2.0, l.height);
            let tip = (root.0 + l.length * cos, root.1 + l.length * sin);
            d.line(&[root, tip], "stem");
            d.text((tip.0 + 0.3, tip.1), &l.name);
        }
        for lp in &rig.limbs {
            d.circle(
                (
                    t.stem.diameter(lp.piece.centre) / 2.0 + lp.reach,
                    lp.piece.centre,
                ),
                0.12,
                "cut",
            );
            // the cut at the piece's near end, square across the limb
            if let Some(l) = rig.limb_shapes.iter().find(|l| l.name == lp.limb) {
                let (sin, cos) = l.rise.to_radians().sin_cos();
                let root = t.stem.diameter(l.height) / 2.0;
                let at = (root + lp.near * cos, l.height + lp.near * sin);
                let half = l.diameter_at(lp.near) / 2.0 + 0.15;
                d.line(
                    &[
                        (at.0 + half * sin, at.1 - half * cos),
                        (at.0 - half * sin, at.1 + half * cos),
                    ],
                    "cut",
                );
                let mid = (lp.near + lp.far) / 2.0;
                let label = (root + mid * cos, l.height + mid * sin + half + 0.2);
                d.text(label, &format!("{:.0} kg", lp.piece.mass));
            }
        }
        let td = &rig.takedown;
        let x = t.stem.diameter(td.point) / 2.0;
        d.circle((x, td.point), 0.25, "point");
        if let Some(top) = rig.pieces.first() {
            let tie_x = -t.stem.diameter(top.centre) / 2.0;
            d.line(
                &[(x, td.device), (x, td.point), (tie_x, top.centre)],
                "rope",
            );
        }
        d.text((x + 0.5, td.point), "rigging point");
    }
    if let Some(f) = &job.fell {
        d.text(
            (-ground, -h / 30.0),
            &format!("felled towards {:03.0}", f.bearing),
        );
    }
    d
}

/// The notch drawn side on, at the stump: the fall is to the right. The stem's outline
/// with the notch taken out of its face, the back cut coming in from the left at its step,
/// and the hinge between them, with their sizes.
pub fn notch(plan: &crate::notch::Plan) -> Drawing {
    let p = plan;
    let r = p.diameter / 2.0;
    let mut d = Drawing::new(&format!("{} notch", p.kind.name()));
    let apex = r - p.depth;
    let top = p.depth * p.top.to_radians().tan();
    let bottom = p.depth * p.bottom.to_radians().tan();
    let (low, high) = (-0.5 * p.diameter - bottom, 0.6 * p.diameter + top);
    // the stem with the notch's wedge taken out of the face
    d.polygon(
        &[
            (-r, low),
            (r, low),
            (r, -bottom),
            (apex, 0.0),
            (r, top),
            (r, high),
            (-r, high),
        ],
        "stem",
    );
    d.line(&[(r, top), (apex, 0.0), (r, -bottom)], "cut");
    let hinge_back = apex - p.hinge;
    d.line(&[(-r, p.step), (hinge_back, p.step)], "cut");
    d.line(&[(hinge_back, p.step.min(0.0)), (apex, 0.0)], "rope");
    let size = |v: f64| format!("{:.0} mm", v * 1000.0);
    d.text(
        (apex, top + 0.05 * p.diameter),
        &format!(
            "notch {} deep, closing at {:.0} deg",
            size(p.depth),
            p.closes_at()
        ),
    );
    d.text(
        (hinge_back, -0.12 * p.diameter),
        &format!("hinge {}", size(p.hinge)),
    );
    if p.step > 0.0 {
        d.text(
            (-r, p.step + 0.05 * p.diameter),
            &format!("back cut {} above the apex", size(p.step)),
        );
    } else {
        d.text((-r, 0.05 * p.diameter), "back cut level with the apex");
    }
    d.text((r + 0.05 * p.diameter, 0.0), "fall");
    d
}

/// A point a distance off on a compass bearing, in plan with north up.
fn off(bearing: f64, distance: f64) -> (f64, f64) {
    let (s, c) = bearing.to_radians().sin_cos();
    (distance * s, distance * c)
}

/// The felling zone of a job in plan, north up: the swath the tree can land in, the ring
/// everyone else stays outside, the escape routes and every target with its name.
pub fn zone(fell: &crate::job::Fell, title: &str) -> Drawing {
    let z = &fell.zone;
    let mut d = Drawing::new(&format!("{title}: felling zone"));
    let ring: Vec<(f64, f64)> = (0..=72).map(|i| off(i as f64 * 5.0, z.keep_off)).collect();
    d.line(&ring, "ground");
    let half = crate::zone::turn(z.left, z.right);
    let mut swath = vec![(0.0, 0.0)];
    for i in 0..=20 {
        swath.push(off(z.left + half * i as f64 / 20.0, z.reach));
    }
    d.polygon(&swath, "crown");
    d.line(&[(0.0, 0.0), off(z.fall, z.reach)], "cut");
    for e in z.escape {
        d.line(&[(0.0, 0.0), off(e, z.reach / 3.0)], "rope");
        let (x, y) = off(e, z.reach / 3.0);
        d.text((x, y), "escape");
    }
    for t in &fell.targets {
        let at = off(t.bearing, t.distance);
        let class = if z.hits(t) { "cut" } else { "point" };
        d.circle(at, (t.width / 2.0).max(0.3), class);
        d.text((at.0 + 0.5, at.1), &t.name);
    }
    d.circle((0.0, 0.0), 0.4, "stem");
    d.text(off(z.fall, z.reach * 1.05), &format!("{:03.0}", z.fall));
    d
}

/// The stump from above with the fall to the right: the notch's apex across the face, the
/// hinge behind it, tapered when the weight stands `side` metres off the line, and the
/// back cut coming in from behind.
pub fn stump(plan: &crate::notch::Plan, side: f64) -> Drawing {
    let p = plan;
    let r = p.diameter / 2.0;
    let mut d = Drawing::new(&format!("{} notch from above", p.kind.name()));
    let ring: Vec<(f64, f64)> = (0..=72)
        .map(|i| {
            let a = (i as f64 * 5.0).to_radians();
            (r * a.cos(), r * a.sin())
        })
        .collect();
    d.polygon(&ring, "stem");
    let apex = r - p.depth;
    let chord = |x: f64| (r * r - x * x).max(0.0).sqrt();
    let half = chord(apex);
    d.line(&[(apex, -half), (apex, half)], "cut");
    // the hinge strip behind the apex, thick where it holds against the lean
    let (held, thinned) = crate::notch::tapered_hinge(p, side);
    let (left, right) = if side > 0.0 {
        (held, thinned)
    } else {
        (thinned, held)
    };
    d.polygon(
        &[
            (apex, half),
            (apex - left, half),
            (apex - right, -half),
            (apex, -half),
        ],
        "crown",
    );
    let back = apex - left.max(right);
    d.line(&[(-r, 0.0), (back, 0.0)], "cut");
    let size = |v: f64| format!("{:.0} mm", v * 1000.0);
    d.text((apex - left, half + 0.05 * p.diameter), &size(left));
    d.text((apex - right, -half - 0.1 * p.diameter), &size(right));
    d.text((r + 0.05 * p.diameter, 0.0), "fall");
    d
}
