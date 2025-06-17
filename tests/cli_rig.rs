mod common;

use common::{job_file, run};
use notchwright::cli;

const ASH: &str = r#"
name = "Ash over the drive"

[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"

[rig]
rope = "db16"
knots = ["running bowline"]
point = "12 m"
slack = "0.2 m"
cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]
"#;

#[test]
fn a_takedown_with_pieces_too_heavy() {
    let path = job_file("ash-rig.toml", ASH);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}{}", r.out, r.err);
    for want in [
        "16 mm double braid polyester, 34.2 kN as rigged at its weakest, the running bowline, keeping 60%",
        "carrying 3.4 kN at 10:1",
        "through a block at 90% at 12.00 m, 3 wraps on the device at 1.00 m",
        "the rigging point takes up to",
        "each piece tied at its balance",
        "the spar is stressed to 2% of what it may take at worst",
        "cut it to 3 kg or less; or let it fall no more than 2.40 m",
        "cut it to 67 kg or less; as it is, it is too heavy to catch on this rope even on a tight line",
    ] {
        assert!(r.out.contains(want), "{want:?} not in\n{}", r.out);
    }
    // one row a piece, and a mark on every one that fails
    let rows: Vec<_> = r
        .out
        .lines()
        .filter(|l| l.starts_with(' ') && l.trim_start().starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    assert_eq!(rows.len(), 4, "{}", r.out);
    assert_eq!(rows.iter().filter(|l| l.ends_with('!')).count(), 4);
}

#[test]
fn small_pieces_on_a_stronger_rig() {
    let light = ASH
        .replace(
            r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#,
            r#"cuts = ["17 m", "16.4 m", "15.9 m"]"#,
        )
        .replace(
            r#"knots = ["running bowline"]"#,
            r#"knots = ["eye splice"]"#,
        )
        .replace(r#"point = "12 m""#, "point = \"17.5 m\"\nfactor = 5");
    let path = job_file("ash-light.toml", &light);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    assert!(r.out.contains("every piece is within the rig"), "{}", r.out);
}

#[test]
fn advice_for_a_hand_that_cannot_hold() {
    let one = ASH
        .replace(
            r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#,
            r#"cuts = ["16.9 m"]"#,
        )
        .replace(
            r#"point = "12 m""#,
            "point = \"17.5 m\"\nwraps = 0\nfactor = 5\nhand = \"0.05 kN\"",
        );
    let path = job_file("ash-hand.toml", &one);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}", r.out);
    assert!(r.out.contains("take another wrap"), "{}", r.out);
}

#[test]
fn a_job_with_no_rig() {
    let path = job_file(
        "birch-rig.toml",
        "[tree]\nspecies = \"birch\"\ndbh = \"300 mm\"\nheight = \"14 m\"\n",
    );
    let r = run(&["rig", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FAILED);
    assert!(r.err.contains("has no [rig] section"), "{}", r.err);
}

#[test]
fn drawing_the_takedown() {
    let path = job_file("ash-draw.toml", ASH);
    let r = run(&["draw", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.starts_with("<svg") && r.out.matches("class=\"cut\"").count() == 4,
        "{}",
        r.out
    );
    let file = path.with_extension("svg");
    let w = run(&[
        "draw",
        path.to_str().unwrap(),
        "-o",
        file.to_str().unwrap(),
        "--width",
        "300",
    ]);
    assert_eq!(w.code, cli::OK, "{}", w.err);
    assert!(w.out.starts_with("wrote "), "{}", w.out);
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .contains("width=\"300\""));
    assert_eq!(
        run(&["draw", path.to_str().unwrap(), "--width", "10"]).code,
        cli::FAILED
    );
    let nowhere = path
        .parent()
        .unwrap()
        .join("no")
        .join("such")
        .join("place.svg");
    assert_eq!(
        run(&[
            "draw",
            path.to_str().unwrap(),
            "-o",
            nowhere.to_str().unwrap()
        ])
        .code,
        cli::FAILED
    );
}

#[test]
fn planning_the_cuts() {
    let strong = ASH.replace(
        r#"knots = ["running bowline"]"#,
        "knots = [\"eye splice\"]\nfactor = 5",
    );
    let path = job_file("ash-plan.toml", &strong);
    let r = run(&["plan", path.to_str().unwrap(), "--down-to", "9m"]);
    assert!(
        r.code == cli::OK || r.code == cli::FINDINGS,
        "{}{}",
        r.out,
        r.err
    );
    let line = r
        .out
        .lines()
        .find(|l| l.starts_with("cuts = ["))
        .expect("a cuts line");
    // the line pastes straight back into the job
    let pasted = strong.replace(r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#, line);
    let j = notchwright::job::parse(&pasted, "ash.toml").unwrap();
    let steps = notchwright::report::rig(&j).unwrap().steps;
    let planned = r.out.lines().filter(|l| l.contains(" peak ")).count();
    assert_eq!(steps.len(), planned);
    assert!(
        steps.iter().all(|s| s.ok),
        "{:?}",
        steps.iter().map(|s| &s.problems).collect::<Vec<_>>()
    );
    let bare = job_file(
        "ash-noplan.toml",
        "[tree]\nspecies = \"ash\"\ndbh = \"300 mm\"\nheight = \"12 m\"\n",
    );
    assert_eq!(run(&["plan", bare.to_str().unwrap()]).code, cli::FAILED);
}

#[test]
fn limbs_come_off_first() {
    let limbed = ASH.replace(
        r#"cuts = ["15.5 m", "13 m", "10.5 m", "8 m"]"#,
        "cuts = [\"15.5 m\", \"13 m\"]\nlimbs = [{ name = \"road limb\", height = \"10 m\", diameter = \"200 mm\", length = \"5 m\", rise = \"20 deg\", piece_length = \"1.5 m\" }]",
    );
    let path = job_file("ash-limbs.toml", &limbed);
    let j = notchwright::job::read(&path).unwrap();
    let r = notchwright::report::rig(&j).unwrap();
    let limb_steps: Vec<_> = r.steps.iter().filter(|s| s.label == "road limb").collect();
    // 5 m in pieces of 1.5 from the tip, the half metre left at the stem going with the
    // piece before it: three, then the stem's two
    assert_eq!(limb_steps.len(), 3);
    assert_eq!(r.steps.len(), 5);
    assert!(r.steps[..3].iter().all(|s| s.label == "road limb"));
    assert!(r.steps[3..]
        .iter()
        .all(|s| s.label == "stem" && s.reach == 0.0));
    // a limb piece hangs out from the stem and pulls the rigging point sideways
    assert!(limb_steps.iter().all(|s| s.reach > 0.0));
    let text = run(&["rig", path.to_str().unwrap()]);
    assert!(text.out.contains("[road limb, "), "{}", text.out);
    let csv = run(&["rig", "--csv", path.to_str().unwrap()]);
    assert!(
        csv.out.lines().next().unwrap().contains(",piece of,"),
        "{}",
        csv.out
    );
    assert!(
        csv.out.lines().nth(1).unwrap().contains(",road limb,"),
        "{}",
        csv.out
    );
    let bad = limbed.replace(r#"diameter = "200 mm""#, r#"diameter = "0 mm""#);
    let err = notchwright::job::parse(&bad, "ash.toml")
        .unwrap_err()
        .to_string();
    assert!(err.contains("rig.limbs[0]: limb: road limb"), "{err}");
}

#[test]
fn re_rigging_is_shown() {
    let text = ASH.replace(
        r#"point = "12 m""#,
        "point = \"16 m\"\nlower_points = [\"9 m\", \"12 m\"]",
    );
    let path = job_file("ash-rerig.toml", &text);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out
            .contains("moving the block down to 12.00 m then 9.00 m"),
        "{}",
        r.out
    );
    let csv = run(&["rig", "--csv", path.to_str().unwrap()]);
    let last: Vec<&str> = csv
        .out
        .lines()
        .map(|l| l.rsplit(',').next().unwrap())
        .collect();
    assert_eq!(
        last,
        ["point m", "16.00", "16.00", "16.00", "12.00"],
        "{}",
        csv.out
    );
}

#[test]
fn a_worn_rope() {
    let worn = ASH.replace(r#"point = "12 m""#, "point = \"12 m\"\ncondition = 0.75");
    let path = job_file("ash-worn.toml", &worn);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out
            .contains("carrying 2.6 kN at 10:1, the rope at 75% of new"),
        "{}",
        r.out
    );
}

#[test]
fn the_marked_limits_are_shown() {
    let rated = ASH.replace(
        r#"point = "12 m""#,
        "point = \"12 m\"\nblock_wll = \"30 kN\"\ndevice_wll = \"20 kN\"",
    );
    let path = job_file("ash-rated.toml", &rated);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out
            .contains("the block marked 30.0 kN, the device marked 20.0 kN"),
        "{}",
        r.out
    );
}

#[test]
fn the_rope_it_takes() {
    let path = job_file("ash-rope-length.toml", ASH);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out
            .contains("lowering from the top point takes 26.20 m of rope"),
        "{}",
        r.out
    );
    let given = ASH.replace(
        r#"point = "12 m""#,
        "point = \"12 m\"\nrope_length = \"30 m\"",
    );
    let path = job_file("ash-rope-given.toml", &given);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out.contains("30.00 m of rope for the 26.20 m it takes"),
        "{}",
        r.out
    );
}

#[test]
fn each_rigging_point_s_worst() {
    let text = ASH.replace(
        r#"point = "12 m""#,
        "point = \"16 m\"\nlower_points = [\"11 m\"]",
    );
    let path = job_file("ash-per-point.toml", &text);
    let r = run(&["rig", path.to_str().unwrap()]);
    assert!(
        r.out.contains("the rigging point at 16.00 m takes up to"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("the rigging point at 11.00 m takes up to"),
        "{}",
        r.out
    );
    let j = notchwright::job::read(&path).unwrap();
    let rep = notchwright::report::rig(&j).unwrap();
    let per = notchwright::report::worst_by_point(&rep);
    assert_eq!(per.len(), 2);
    assert_eq!(per[0].0, 16.0);
    assert_eq!(per.iter().map(|p| p.1).fold(0.0, f64::max), rep.worst_point);
}
