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

#[test]
fn picks_as_json_and_csv() {
    let path = job_file("oak-crane-json.toml", OAK);
    let j = run(&["picks", "--json", path.to_str().unwrap()]);
    assert_eq!(j.code, cli::FINDINGS);
    let v: serde_json::Value = serde_json::from_str(&j.out).unwrap();
    let all = v.as_array().unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(all[0]["grade"], "routine");
    assert!(all[0]["landed"].is_null());
    let c = run(&["picks", "--csv", path.to_str().unwrap()]);
    let lines: Vec<&str> = c.out.lines().collect();
    assert_eq!(
        lines[0],
        "from m,to m,mass kg,pick t,picked %,landed %,grade,sling"
    );
    assert_eq!(lines.len(), 5);
    assert!(
        lines[1].starts_with("16.00,20.00,") && lines[1].ends_with(",,routine,violet"),
        "{}",
        lines[1]
    );
    assert_eq!(
        run(&["picks", "--json", "--csv", path.to_str().unwrap()]).code,
        cli::USAGE
    );
}

#[test]
fn a_sling_for_each_pick() {
    let path = job_file("oak-crane-slings.toml", OAK);
    let j = notchwright::job::read(&path).unwrap();
    let picks = notchwright::report::picks(&j).unwrap();
    // the 70 kg top in a violet; the 1.4 t butt log choked wants a green
    assert_eq!(picks[0].sling, Some("violet"));
    assert_eq!(picks[3].sling, Some("green"));
    let r = run(&["picks", path.to_str().unwrap()]);
    assert!(
        r.out.contains("violet sling") && r.out.contains("green sling"),
        "{}",
        r.out
    );
}
