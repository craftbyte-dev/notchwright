use notchwright::job;
use notchwright::takedown;

const ASH: &str = r#"
name = "Ash over the drive"

[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"

[rig]
rope = "db16"
knots = ["running bowline", "eye splice"]
point = "12 m"
device = "1 m"
slack = "0.2 m"
cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]
"#;

#[test]
fn reading_the_rig() {
    let j = job::parse(ASH, "ash.toml").unwrap();
    let r = j.rig.unwrap();
    assert_eq!(r.pieces.len(), 4);
    assert_eq!((r.pieces[0].from, r.pieces[0].to), (15.5, 18.0));
    assert_eq!(
        (r.takedown.point, r.takedown.device, r.takedown.slack),
        (12.0, 1.0, 0.2)
    );
    assert_eq!(r.takedown.setup.rigged.ends.len(), 2);
    assert_eq!(r.takedown.setup.factor, 10.0);
}

#[test]
fn checking_each_piece() {
    let j = job::parse(ASH, "ash.toml").unwrap();
    let r = j.rig.clone().unwrap();
    let steps = r.takedown.steps(&r.pieces).unwrap();
    // the top piece is tied 4 m above the block and falls twice that and the slack
    let top = &steps[0];
    assert!((top.drop - (2.0 * (top.tie - 12.0) + 0.2)).abs() < 1e-12);
    assert!((top.rope - (11.0 + (top.tie - 12.0))).abs() < 1e-12);
    // a piece below the block falls only the slack
    let low = &steps[3];
    assert!(low.tie < 12.0);
    assert_eq!(low.drop, 0.2);
    // the higher a piece is tied above the block the harder it is caught: the 9 kg top,
    // falling over eight metres, at some seventy times its weight; the pieces hung below
    // the block at under five
    let factors: Vec<f64> = steps.iter().map(|s| s.check.catch.factor).collect();
    assert!(factors.windows(2).all(|w| w[0] > w[1]), "{factors:?}");
    assert!(factors[0] > 50.0 && factors[3] < 5.0, "{factors:?}");
    // even so, the lower pieces are too heavy for this rope at ten to one through a
    // running bowline, and every step says which knot limits it
    let fails = takedown::failures(&steps);
    assert_eq!(fails.len(), 4);
    assert!(fails
        .iter()
        .all(|s| s.check.problems[0].contains("running bowline")));
    // a short piece hung below the block is within it
    let short = notchwright::pieces::piece(&j.tree.stem, j.tree.species, j.tree.moisture, 8.0, 8.3);
    let ok = r.takedown.step(&short).unwrap();
    assert!(
        ok.check.ok(),
        "{} kg peaks at {}",
        short.mass,
        ok.check.catch.peak
    );
    let worst = takedown::worst_point(&steps);
    assert!(steps.iter().all(|s| s.check.point.force <= worst));
    assert!(worst > 0.0);
}

#[test]
fn even_pieces_down_to_a_height() {
    let even = ASH.replace(
        r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#,
        "piece_length = \"2 m\"\ndown_to = \"6 m\"",
    );
    let r = job::parse(&even, "ash.toml").unwrap().rig.unwrap();
    assert_eq!(r.pieces.len(), 6);
    assert_eq!(r.pieces.last().unwrap().from, 6.0);
    // the default stops two metres above the device
    let default = ASH.replace(
        r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#,
        "piece_length = \"2.5 m\"",
    );
    let r = job::parse(&default, "ash.toml").unwrap().rig.unwrap();
    assert_eq!(r.pieces.last().unwrap().from, 3.0);
}

#[test]
fn a_crotch_instead_of_a_block() {
    let crotch = ASH.replace(
        r#"point = "12 m""#,
        "point = \"12 m\"\nredirect = \"crotch\"\ncrotch_angle = \"150 deg\"",
    );
    let r = job::parse(&crotch, "ash.toml").unwrap().rig.unwrap();
    let block = job::parse(ASH, "ash.toml").unwrap().rig.unwrap();
    let s = r.takedown.steps(&r.pieces).unwrap();
    let b = block.takedown.steps(&block.pieces).unwrap();
    // the crotch holds more back, so the fall leg and the rigging point carry less
    assert!(s[0].check.tensions.fall < b[0].check.tensions.fall);
    assert!(s[0].check.point.force < b[0].check.point.force);
}

#[test]
fn rig_mistakes_name_the_field() {
    let cases = [
        (
            ASH.replace(r#"rope = "db16""#, r#"rope = "string""#),
            "rig.rope: rope: no rope",
        ),
        (
            ASH.replace(r#""eye splice""#, r#""granny""#),
            "rig.knots: knot:",
        ),
        (
            ASH.replace(
                r#"point = "12 m""#,
                "point = \"12 m\"\nredirect = \"pulley\"",
            ),
            "rig.redirect",
        ),
        (
            ASH.replace(r#"point = "12 m""#, r#"point = "0.5 m""#),
            "rig: rig: a rigging point",
        ),
        (ASH.replace(r#""13 m""#, r#""30 m""#), "rig.cuts: cutting:"),
        (
            ASH.replace(r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#, ""),
            "give the cuts or a piece_length",
        ),
        (
            ASH.replace(r#"cuts = ["#, "piece_length = \"2 m\"\ncuts = ["),
            "not both",
        ),
        (ASH.replace(r#""8 m""#, r#""low""#), "rig.cuts[3]:"),
    ];
    for (text, want) in cases {
        let err = job::parse(&text, "ash.toml").unwrap_err().to_string();
        assert!(err.contains(want), "{want:?} not in {err:?}");
    }
}

#[test]
fn a_piece_below_the_device_cannot_be_lowered() {
    let j = job::parse(ASH, "ash.toml").unwrap();
    let r = j.rig.unwrap();
    let mut low = r.pieces[3].clone();
    low.from = 0.2;
    low.to = 0.8;
    assert!(r.takedown.step(&low).is_err());
}

#[test]
fn letting_heavy_pieces_run() {
    let held = job::parse(ASH, "ash.toml").unwrap().rig.unwrap();
    let run = ASH.replace(r#"slack = "0.2 m""#, "slack = \"0.2 m\"\nlet_run = true");
    let r = job::parse(&run, "ash.toml").unwrap().rig.unwrap();
    let slip = r.takedown.setup.slip().unwrap();
    let a = held.takedown.steps(&held.pieces).unwrap();
    let b = r.takedown.steps(&r.pieces).unwrap();
    for (h, l) in a.iter().zip(&b) {
        // letting it run never makes a catch harder, and caps it at the slip
        assert!(l.check.catch.peak <= h.check.catch.peak + 1e-12);
        assert!(l.check.catch.peak <= slip.max(h.check.catch.peak) + 1e-12);
        if h.check.catch.peak > slip {
            assert!(
                l.check.run > 0.0 && l.lowest < h.lowest,
                "{} {}",
                l.check.run,
                l.lowest
            );
        }
    }
}

#[test]
fn a_piece_that_reaches_the_ground() {
    let low = r#"
[tree]
species = "ash"
dbh = "300 mm"
height = "6 m"

[rig]
rope = "db16"
point = "2.5 m"
slack = "0.2 m"
cuts = ["2.6 m"]
"#;
    let r = job::parse(low, "low.toml").unwrap().rig.unwrap();
    let s = &r.takedown.steps(&r.pieces).unwrap()[0];
    assert!(
        s.check
            .problems
            .iter()
            .any(|p| p.contains("will hit before the line stops it")),
        "{:?}",
        s.check.problems
    );
    // tied high on a tall spar the same piece swings clear
    let high = low
        .replace(r#"height = "6 m""#, r#"height = "16 m""#)
        .replace(r#"point = "2.5 m""#, r#"point = "12 m""#)
        .replace(r#"cuts = ["2.6 m"]"#, r#"cuts = ["12.6 m"]"#);
    let r = job::parse(&high, "high.toml").unwrap().rig.unwrap();
    let s = &r.takedown.steps(&r.pieces).unwrap()[0];
    assert!(
        !s.check.problems.iter().any(|p| p.contains("will hit")),
        "{:?}",
        s.check.problems
    );
    assert!(s.lowest > 0.0);
}

#[test]
fn the_spar_below_the_rigging_point() {
    let r = job::parse(ASH, "ash.toml").unwrap().rig.unwrap();
    let straight = r.takedown.steps(&r.pieces).unwrap();
    // hanging straight down the stem the legs pull down it, not across it
    for s in &straight {
        let sp = s.spar.unwrap();
        assert!(
            s.check.point.side.abs() < 1e-9 && sp.ratio() < 0.2,
            "{}",
            sp.ratio()
        );
    }
    // pieces taken off a limb four metres out swing their leg over and bend the spar
    let out = ASH.replace(r#"slack = "0.2 m""#, "slack = \"0.2 m\"\nreach = \"4 m\"");
    let r = job::parse(&out, "ash.toml").unwrap().rig.unwrap();
    let swung = r.takedown.steps(&r.pieces).unwrap();
    for (a, b) in straight.iter().zip(&swung) {
        assert!(b.check.point.side > 0.0);
        assert!(b.spar.unwrap().ratio() > a.spar.unwrap().ratio());
    }
    // and rot in the stem makes it worse still
    let rotten = out.replace(r#"reach = "4 m""#, "reach = \"4 m\"\nrot = 0.8");
    let mut r = job::parse(&rotten, "ash.toml").unwrap().rig.unwrap();
    let weak = r.takedown.steps(&r.pieces).unwrap();
    for (a, b) in swung.iter().zip(&weak) {
        assert!(b.spar.unwrap().ratio() > a.spar.unwrap().ratio());
    }
    // the worst of it, the 48 kg piece dropped from above the block, is under two thirds
    // of what the rotten spar may take at a factor of three; at a factor of six it is over
    let worst = weak
        .iter()
        .map(|s| s.spar.unwrap().ratio())
        .fold(0.0, f64::max);
    assert!(worst > 0.5 && worst < 1.0, "{worst}");
    let says = |steps: &[notchwright::takedown::Step]| {
        steps.iter().any(|s| {
            s.check
                .problems
                .iter()
                .any(|p| p.contains("the spar is stressed to"))
        })
    };
    assert!(!says(&weak));
    r.takedown.spar.as_mut().unwrap().factor = 6.0;
    assert!(says(&r.takedown.steps(&r.pieces).unwrap()));
}

#[test]
fn planning_the_cuts() {
    let j = job::parse(ASH, "ash.toml").unwrap();
    let mut r = j.rig.clone().unwrap();
    r.takedown.setup.factor = 5.0;
    let t = &j.tree;
    let plan = takedown::plan(&r.takedown, &t.stem, t.species, t.moisture, 0.5, 3.0, 8.0).unwrap();
    // every planned piece is within the rig and the plan runs top down
    assert!(!plan.steps.is_empty());
    assert!(plan.steps.iter().all(|s| s.check.ok()));
    assert!(plan.cuts.windows(2).all(|w| w[0] > w[1]));
    // pieces the rig takes at their longest are as long as allowed, the rest shorter
    for s in &plan.steps {
        assert!(s.piece.length() <= 3.0 + 1e-9 && s.piece.length() >= 0.5 - 1e-9);
    }
    match plan.stuck {
        None => assert!((plan.cuts.last().unwrap() - 8.0).abs() < 1e-9),
        Some(h) => assert!(h > 8.0),
    }
    // a weaker rig takes shorter pieces, so needs more of them, or gets stuck sooner
    let mut weak = r.clone();
    weak.takedown.setup.factor = 10.0;
    let weaker = takedown::plan(
        &weak.takedown,
        &t.stem,
        t.species,
        t.moisture,
        0.5,
        3.0,
        8.0,
    )
    .unwrap();
    assert!(
        weaker.steps.len() > plan.steps.len()
            || weaker.stuck.unwrap_or(0.0) > plan.stuck.unwrap_or(0.0)
    );
    assert!(takedown::plan(&r.takedown, &t.stem, t.species, t.moisture, 2.0, 1.0, 8.0).is_err());
}

#[test]
fn tying_at_the_butt() {
    let balance = job::parse(ASH, "ash.toml").unwrap().rig.unwrap();
    let butt = ASH.replace(r#"slack = "0.2 m""#, "slack = \"0.2 m\"\ntie = \"butt\"");
    let r = job::parse(&butt, "ash.toml").unwrap().rig.unwrap();
    assert_eq!(
        r.takedown.tie,
        notchwright::takedown::Tie::Butt { above: 0.3 }
    );
    let a = balance.takedown.steps(&balance.pieces).unwrap();
    let b = r.takedown.steps(&r.pieces).unwrap();
    // tied low on the piece it falls less from above the block, and is caught softer
    assert!((b[0].tie - (r.pieces[0].from + 0.3)).abs() < 1e-12);
    assert!(b[0].drop < a[0].drop && b[0].check.catch.peak < a[0].check.catch.peak);
    let custom = butt.replace("tie = \"butt\"", "tie = \"butt\"\ntie_above = \"0.5 m\"");
    let c = job::parse(&custom, "ash.toml").unwrap().rig.unwrap();
    assert_eq!(
        c.takedown.tie,
        notchwright::takedown::Tie::Butt { above: 0.5 }
    );
    let bad = ASH.replace(r#"slack = "0.2 m""#, "slack = \"0.2 m\"\ntie = \"tip\"");
    assert!(job::parse(&bad, "ash.toml")
        .unwrap_err()
        .to_string()
        .contains("rig.tie"));
}

#[test]
fn moving_the_rigging_point_down() {
    let tall = ASH.replace(
        r#"point = "12 m""#,
        "point = \"16 m\"\nlower_points = [\"11 m\"]",
    );
    let r = job::parse(&tall, "ash.toml").unwrap().rig.unwrap();
    let steps = r.takedown.steps(&r.pieces).unwrap();
    // the top two pieces hang below 16 m; the two below 11 m are lowered from there
    let points: Vec<f64> = steps.iter().map(|s| s.point).collect();
    assert_eq!(points, vec![16.0, 16.0, 16.0, 11.0], "{points:?}");
    // so the lowest piece hangs below its block, falling only the slack
    assert_eq!(steps[3].drop, 0.2);
    // a piece above every point is lowered from the top one
    let top = notchwright::pieces::piece(
        &r.takedown.spar.as_ref().unwrap().stem,
        notchwright::species::lookup("ash").unwrap(),
        notchwright::species::Moisture::Green,
        17.0,
        18.0,
    );
    assert_eq!(r.takedown.point_for(&top), 16.0);
    for bad in ["[\"20 m\"]", "[\"0.5 m\"]"] {
        let t = ASH.replace(
            r#"point = "12 m""#,
            &format!("point = \"16 m\"\nlower_points = {bad}"),
        );
        assert!(job::parse(&t, "ash.toml")
            .unwrap_err()
            .to_string()
            .contains("rig.lower_points[0]"));
    }
}

#[test]
fn ratings_from_the_job() {
    let rated = ASH.replace(
        r#"slack = "0.2 m""#,
        "slack = \"0.2 m\"\nblock_wll = \"10 kN\"\ndevice_wll = \"8 kN\"",
    );
    let r = job::parse(&rated, "ash.toml").unwrap().rig.unwrap();
    assert_eq!(r.takedown.setup.block_wll, Some(10.0));
    let steps = r.takedown.steps(&r.pieces).unwrap();
    // the second piece, dropped from above the block, puts 21 kN on it
    assert!(steps[1]
        .check
        .problems
        .iter()
        .any(|p| p.contains("over the 10.0 kN marked on it")));
    let bad = ASH.replace(
        r#"slack = "0.2 m""#,
        "slack = \"0.2 m\"\nblock_wll = \"strong\"",
    );
    assert!(job::parse(&bad, "ash.toml")
        .unwrap_err()
        .to_string()
        .contains("rig.block_wll"));
}

#[test]
fn enough_rope_to_reach_the_ground() {
    let r = job::parse(ASH, "ash.toml").unwrap().rig.unwrap();
    // 11 m up to the block, 12 m down, and 2 m of tail and 1.2 m for three wraps
    assert!((r.takedown.rope_needed(12.0) - 26.2).abs() < 1e-12);
    let short = ASH.replace(
        r#"slack = "0.2 m""#,
        "slack = \"0.2 m\"\nrope_length = \"25 m\"",
    );
    let r = job::parse(&short, "ash.toml").unwrap().rig.unwrap();
    let steps = r.takedown.steps(&r.pieces).unwrap();
    assert!(steps.iter().all(|s| s
        .check
        .problems
        .iter()
        .any(|p| p.contains("the rope is 1.2 m short"))));
    let long = short.replace(r#"rope_length = "25 m""#, r#"rope_length = "45 m""#);
    let r = job::parse(&long, "ash.toml").unwrap().rig.unwrap();
    let steps = r.takedown.steps(&r.pieces).unwrap();
    assert!(!steps
        .iter()
        .any(|s| s.check.problems.iter().any(|p| p.contains("short"))));
}
