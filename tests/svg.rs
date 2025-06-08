use notchwright::job;
use notchwright::svg::{self, Drawing};

#[test]
fn a_drawing_is_scaled_to_its_contents() {
    let mut d = Drawing::new("a & b");
    assert!(d.is_empty());
    d.line(&[(0.0, 0.0), (10.0, 20.0)], "stem");
    d.circle((5.0, 5.0), 1.0, "point");
    assert_eq!(d.len(), 2);
    let out = d.render(400.0);
    assert!(
        out.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"400\""),
        "{out}"
    );
    assert!(out.contains("<title>a &amp; b</title>"));
    // the y axis is turned over so the tree grows up the page
    assert!(
        out.contains("points=\"0.000,-0.000 10.000,-20.000\""),
        "{out}"
    );
    assert!(out.trim_end().ends_with("</svg>"));
    // 13.2 m wide and 23.2 m tall with a 1.6 m margin round it: 703 pixels tall
    assert!(out.contains("height=\"703\""), "{out}");
    assert_eq!(
        Drawing::new("empty").render(100.0).matches("<svg").count(),
        1
    );
}

#[test]
fn text_is_escaped() {
    assert_eq!(
        svg::escape("<oak> & \"ash\""),
        "&lt;oak&gt; &amp; &quot;ash&quot;"
    );
}

#[test]
fn drawing_a_takedown() {
    let text = r#"
name = "Ash <drive>"
[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"
[fell]
bearing = 90
[rig]
rope = "db16"
point = "12 m"
cuts = ["15.5 m", "13 m", "10.5 m"]
"#;
    let j = job::parse(text, "ash.toml").unwrap();
    let out = svg::takedown(&j).render(600.0);
    assert!(out.contains("<title>Ash &lt;drive&gt;</title>"), "{out}");
    assert_eq!(out.matches("class=\"cut\"").count(), 3);
    assert_eq!(out.matches(" kg</text>").count(), 3);
    assert_eq!(out.matches("class=\"rope\"").count(), 1);
    assert!(out.contains("rigging point") && out.contains("felled towards 090"));
    assert_eq!(out.matches("class=\"stem\"").count(), 1);
    // a tree with nothing planned is just the tree and the ground
    let bare = job::parse(
        "[tree]\nspecies = \"ash\"\ndbh = \"300 mm\"\nheight = \"12 m\"\n",
        "a.toml",
    )
    .unwrap();
    let out = svg::takedown(&bare).render(300.0);
    assert!(!out.contains("class=\"cut\"") && !out.contains("rigging point"));
    assert!(out.contains("class=\"ground\""));
}

#[test]
fn drawing_a_notch() {
    use notchwright::notch::{Kind, Plan, Rules};
    let open = Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap();
    let out = svg::notch(&open).render(400.0);
    assert!(out.contains("<title>open face notch</title>"), "{out}");
    assert!(
        out.contains("notch 150 mm deep, closing at 80 deg"),
        "{out}"
    );
    assert!(
        out.contains("hinge 60 mm") && out.contains("level with the apex"),
        "{out}"
    );
    // the face cuts and the back cut
    assert_eq!(out.matches("class=\"cut\"").count(), 2);
    let conv = Plan::new(Kind::Conventional, 0.5, Rules::default()).unwrap();
    let out = svg::notch(&conv).render(400.0);
    assert!(out.contains("back cut 50 mm above the apex"), "{out}");
    // the apex of the notch sits a notch depth in from the face
    assert!(
        out.contains(&format!("{:.3},-0.000", 0.25 - 0.125)),
        "{out}"
    );
}

#[test]
fn drawing_the_zone() {
    let text = r#"
name = "Oak"
[tree]
species = "oak"
dbh = "700 mm"
height = "20 m"
[fell]
bearing = 90
targets = [
  { name = "shed", bearing = 95, distance = "12 m", width = "3 m" },
  { name = "wall", bearing = 0, distance = "8 m", width = "6 m" },
]
"#;
    let j = job::parse(text, "oak.toml").unwrap();
    let out = svg::zone(j.fell.as_ref().unwrap(), &j.name).render(500.0);
    assert!(out.contains("<title>Oak: felling zone</title>"), "{out}");
    assert_eq!(out.matches(">escape</text>").count(), 2);
    assert!(
        out.contains(">shed</text>") && out.contains(">wall</text>") && out.contains(">090</text>")
    );
    // the shed is in the way and drawn as such; the wall is not
    assert_eq!(out.matches("<circle class=\"cut\"").count(), 1);
    // due east is along x, due north up the page
    assert!(out.contains("cx=\"0.000\" cy=\"-8.000\""), "{out}");
}

#[test]
fn drawing_the_limbs() {
    let text = r#"
[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"
[rig]
rope = "db16"
point = "14 m"
cuts = ["15 m"]
limbs = [{ name = "road limb", height = "10 m", diameter = "200 mm", length = "5 m", rise = "20 deg", piece_length = "1.5 m" }]
"#;
    let j = job::parse(text, "ash.toml").unwrap();
    let out = svg::takedown(&j).render(500.0);
    assert!(out.contains(">road limb</text>"), "{out}");
    let rig = j.rig.as_ref().unwrap();
    // a dot and a cut for each limb piece, and the stem's cut
    assert_eq!(
        out.matches("class=\"cut\"").count(),
        2 * rig.limbs.len() + 1
    );
    // a weight on each limb piece and on the stem's
    assert_eq!(out.matches(" kg</text>").count(), rig.limbs.len() + 1);
    assert_eq!(rig.limb_shapes.len(), 1);
}

#[test]
fn drawing_the_stump() {
    use notchwright::notch::{Kind, Plan, Rules};
    let p = Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap();
    let even = svg::stump(&p, 0.0).render(300.0);
    assert!(
        even.contains("<title>open face notch from above</title>"),
        "{even}"
    );
    assert_eq!(even.matches(">60 mm</text>").count(), 2, "{even}");
    // weight off to the right: thick on the left, thin on the right
    let leaning = svg::stump(&p, 0.06).render(300.0);
    assert!(
        leaning.contains(">72 mm</text>") && leaning.contains(">48 mm</text>"),
        "{leaning}"
    );
}
