mod common;

use common::{job_file, run};
use notchwright::cli;

const OAK: &str = r#"
name = "Oak over the conservatory"

[tree]
species = "english oak"
dbh = "800 mm"
height = "20 m"

[crane]
chart = "4:6, 8:3, 12:2, 16:1.2"
radius = "11 m"
cuts = ["16 m", "12 m", "8 m", "4 m"]
"#;

#[test]
fn grading_every_pick() {
    let path = job_file("oak-crane.toml", OAK);
    let r = run(&["picks", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}{}", r.out, r.err);
    let j = notchwright::job::read(&path).unwrap();
    let picks = notchwright::report::picks(&j).unwrap();
    assert_eq!(picks.len(), 4);
    // the top is light; the butt log is the heaviest pick and the hardest on the crane
    assert_eq!(picks[0].grade, "routine");
    assert!(picks[3].tonnes > picks[0].tonnes && picks[3].grade != "routine");
    assert!(r.out.contains("picks are not routine"), "{}", r.out);
    // the check and the sheet say so too
    let c = run(&["check", path.to_str().unwrap()]);
    assert!(
        c.out.contains("the crane pick of 4.0 to 8.0 m is"),
        "{}",
        c.out
    );
}

#[test]
fn picks_landed_further_out() {
    let land = OAK
        .replace(
            r#"radius = "11 m""#,
            "radius = \"6 m\"\nland = \"15 m\"\ncuts = [\"17 m\", \"15 m\"]",
        )
        .replace(r#"cuts = ["16 m", "12 m", "8 m", "4 m"]"#, "");
    let path = job_file("oak-crane-land.toml", &land);
    let r = run(&["picks", path.to_str().unwrap()]);
    let j = notchwright::job::read(&path).unwrap();
    let picks = notchwright::report::picks(&j).unwrap();
    for p in &picks {
        assert!(p.landed.unwrap() > p.picked.unwrap(), "{p:?}");
    }
    assert!(r.out.contains('%'), "{}", r.out);
}

#[test]
fn pieces_from_the_rig() {
    let text = OAK
        .replace(r#"cuts = ["16 m", "12 m", "8 m", "4 m"]"#, "")
        .replace(
            "[crane]",
            "[rig]\nrope = \"db16\"\npoint = \"14 m\"\ncuts = [\"17 m\", \"15 m\"]\n\n[crane]",
        );
    let j = notchwright::job::parse(&text, "oak.toml").unwrap();
    assert_eq!(j.crane.unwrap().pieces.len(), 2);
    let none = OAK.replace(r#"cuts = ["16 m", "12 m", "8 m", "4 m"]"#, "");
    let err = notchwright::job::parse(&none, "oak.toml").unwrap_err();
    assert!(
        err.to_string().contains("give the cuts, or a [rig]"),
        "{err}"
    );
    let bare = job_file(
        "ash-nocrane.toml",
        "[tree]\nspecies = \"ash\"\ndbh = \"300 mm\"\nheight = \"12 m\"\n",
    );
    assert!(run(&["picks", bare.to_str().unwrap()])
        .err
        .contains("no [crane] section"));
}
