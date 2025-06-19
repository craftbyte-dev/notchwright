use notchwright::job;
use notchwright::species::Moisture;

const OAK: &str = r#"
name = "Oak by the barn"

[tree]
species = "Oak"
dbh = "720 mm"
height = "21 m"
lean = "4 deg"
lean_bearing = 200
crown_base = "7 m"

[fell]
bearing = 90
notch = "open face"
targets = [
  { name = "shed", bearing = 100, distance = "15 m", width = "3 m" },
  { name = "fence", bearing = 180, distance = "8 m" },
]
"#;

#[test]
fn reading_a_job() {
    let j = job::parse(OAK, "oak.toml").unwrap();
    assert_eq!(j.name, "Oak by the barn");
    assert_eq!(j.tree.species.name, "english oak");
    assert_eq!(j.tree.stem.height, 21.0);
    assert!((j.tree.stem.diameter(1.3) - 0.72).abs() < 1e-12);
    assert_eq!(
        (j.tree.lean, j.tree.lean_bearing, j.tree.crown_base),
        (4.0, 200.0, 7.0)
    );
    assert_eq!(j.tree.moisture, Moisture::Green);
    let f = j.fell.unwrap();
    assert_eq!(f.bearing, 90.0);
    assert_eq!(f.stump, 0.3);
    // the notch is sized on the stem where it is cut, a little fatter than at breast height
    assert!(f.plan.diameter > 0.72);
    assert_eq!(f.targets.len(), 2);
    assert_eq!(f.targets[1].width, 0.0);
    let hit: Vec<_> = f
        .zone
        .in_the_way(&f.targets)
        .iter()
        .map(|t| t.name.clone())
        .collect();
    assert_eq!(hit, ["shed"]);
}

#[test]
fn other_ways_to_measure() {
    let girth = OAK.replace(r#"dbh = "720 mm""#, r#"girth = "7ft 5in""#);
    let j = job::parse(&girth, "oak.toml").unwrap();
    assert!((j.tree.stem.diameter(1.3) - (89.0 * 0.0254) / std::f64::consts::PI).abs() < 1e-12);
    let sighted = OAK.replace(
        r#"height = "21 m""#,
        "sighting = { distance = \"25 m\", top = \"100%\", base = \"-6%\" }",
    );
    let j = job::parse(&sighted, "oak.toml").unwrap();
    assert!((j.tree.stem.height - 26.5).abs() < 1e-9);
    let measured = OAK.replace(
        r#"dbh = "720 mm""#,
        "diameters = [{ height = \"1.3 m\", diameter = \"720 mm\" }, { height = \"9 m\", diameter = \"480 mm\" }]",
    );
    let j = job::parse(&measured, "oak.toml").unwrap();
    assert!((j.tree.stem.diameter(9.0) - 0.48).abs() < 1e-12);
    let dry = OAK.replace(
        r#"species = "Oak""#,
        "species = \"Oak\"\nmoisture = \"40%\"\nform = \"cone\"",
    );
    let j = job::parse(&dry, "oak.toml").unwrap();
    assert_eq!(j.tree.moisture, Moisture::Content(0.4));
    // a broadleaf without a form tapers at an exponent of 0.8, a conifer as a paraboloid
    let pine = OAK.replace(r#"species = "Oak""#, r#"species = "scots pine""#);
    let jp = job::parse(&pine, "pine.toml").unwrap();
    let jo = job::parse(OAK, "oak.toml").unwrap();
    assert!(jp.tree.stem.diameter(15.0) > jo.tree.stem.diameter(15.0));
}

#[test]
fn a_job_with_no_felling() {
    let j = job::parse(
        "[tree]\nspecies = \"ash\"\ndbh = \"400 mm\"\nheight = \"15 m\"\n",
        "ash.toml",
    )
    .unwrap();
    assert_eq!(j.name, "ash.toml");
    assert!(j.fell.is_none());
}

#[test]
fn mistakes_name_the_field() {
    let cases = [
        (
            OAK.replace(r#"species = "Oak""#, r#"species = "sycamor""#),
            "did you mean \"sycamore\"",
        ),
        (
            OAK.replace(r#"dbh = "720 mm""#, r#"dbh = "thick""#),
            "tree.dbh: \"thick\" is not a length",
        ),
        (
            OAK.replace(r#"dbh = "720 mm""#, ""),
            "give a dbh, a girth or diameters",
        ),
        (
            OAK.replace(r#"height = "21 m""#, ""),
            "give a height or a sighting",
        ),
        (
            OAK.replace(
                r#"lean = "4 deg""#,
                r#"lean = "4 deg"
form = "banana""#,
            ),
            "tree.form:",
        ),
        (
            OAK.replace(
                r#"lean = "4 deg""#,
                r#"lean = "4 deg"
moisture = "damp""#,
            ),
            "tree.moisture:",
        ),
        (
            OAK.replace(r#"notch = "open face""#, r#"notch = "dutchman""#),
            "fell.notch: notch:",
        ),
        (
            OAK.replace(r#"distance = "15 m""#, r#"distance = "near""#),
            "fell.targets[0].distance:",
        ),
        (
            OAK.replace(r#"bearing = 90"#, "bearing = 90\ncolour = \"red\""),
            "unknown field `colour`",
        ),
        (
            OAK.replace(r#"lean = "4 deg""#, r#"lean = "75 deg""#),
            "tree: tree:",
        ),
        ("[tree\n".to_string(), "oak.toml:"),
    ];
    for (text, want) in cases {
        let err = job::parse(&text, "oak.toml").unwrap_err().to_string();
        assert!(err.contains(want), "{want:?} not in {err:?}");
    }
}

#[test]
fn reading_from_disk() {
    let dir = std::env::temp_dir().join(format!("notchwright-job-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("oak.toml");
    std::fs::write(&path, OAK).unwrap();
    assert_eq!(job::read(&path).unwrap().name, "Oak by the barn");
    let missing = job::read(&dir.join("none.toml")).unwrap_err().to_string();
    assert!(missing.contains("none.toml"), "{missing}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn syntax_errors_give_the_line_and_column() {
    let text = "name = \"x\"\n[tree]\nspecies = \"ash\"\ndbh = 400 mm\n";
    let err = job::parse(text, "ash.toml").unwrap_err().to_string();
    assert!(err.starts_with("ash.toml:4:"), "{err}");
    let unknown =
        "[tree]\nspecies = \"ash\"\ndbh = \"400 mm\"\nheight = \"15 m\"\ncolour = \"green\"\n";
    let err = job::parse(unknown, "ash.toml").unwrap_err().to_string();
    assert!(
        err.starts_with("ash.toml:5:1:") && err.contains("unknown field `colour`"),
        "{err}"
    );
    let wrong = "[tree]\nspecies = 7\n";
    let err = job::parse(wrong, "a.toml").unwrap_err().to_string();
    assert!(err.starts_with("a.toml:2:11:"), "{err}");
}

#[test]
fn positions_count_characters_not_bytes() {
    assert_eq!(job::position("ab\ncd", 0), (1, 1));
    assert_eq!(job::position("ab\ncd", 4), (2, 2));
    // a two byte letter counts as one column, and an offset inside it falls back to it
    assert_eq!(job::position("é=1\nx", 2), (1, 2));
    assert_eq!(job::position("é=1\nx", 3), (1, 3));
    assert_eq!(job::position("é=1\nx", 1), (1, 1));
    assert_eq!(job::position("ab", 99), (1, 3));
}

#[test]
fn a_leaning_tree_sighted_from_one_side() {
    let base = OAK.replace(
        r#"height = "21 m""#,
        "sighting = { distance = \"25 m\", top = \"40 deg\", base = \"-5 deg\" }",
    );
    let upright = job::parse(&base, "oak.toml").unwrap().tree.stem.height;
    let towards = base.replace(
        "base = \"-5 deg\" }",
        "base = \"-5 deg\", leaning = \"towards\" }",
    );
    let away = base.replace(
        "base = \"-5 deg\" }",
        "base = \"-5 deg\", leaning = \"away\" }",
    );
    let t = job::parse(&towards, "oak.toml").unwrap().tree.stem.height;
    let a = job::parse(&away, "oak.toml").unwrap().tree.stem.height;
    // leaning towards the clinometer the top sights high, so its stem is shorter than the
    // upright reading; leaning away, longer
    assert!(t < upright && a > upright, "{t} {upright} {a}");
    let bad = base.replace(
        "base = \"-5 deg\" }",
        "base = \"-5 deg\", leaning = \"sideways\" }",
    );
    assert!(job::parse(&bad, "oak.toml")
        .unwrap_err()
        .to_string()
        .contains("tree.sighting.leaning"));
}

#[test]
fn crowns_spread_by_their_kind() {
    let oak = job::parse(OAK, "oak.toml").unwrap();
    let f = oak.fell.as_ref().unwrap();
    assert!(
        (f.zone.reach - (21.0 + 0.4 * 21.0 / 2.0)).abs() < 1e-9,
        "{}",
        f.zone.reach
    );
    let pine = job::parse(
        &OAK.replace(r#"species = "Oak""#, r#"species = "scots pine""#),
        "pine.toml",
    )
    .unwrap();
    let p = pine.fell.as_ref().unwrap();
    assert!(
        (p.zone.reach - (21.0 + 0.25 * 21.0 / 2.0)).abs() < 1e-9,
        "{}",
        p.zone.reach
    );
    assert!(job::crown_spread(&pine.tree) < job::crown_spread(&oak.tree));
}
