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
