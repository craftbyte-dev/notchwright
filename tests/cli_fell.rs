mod common;

use common::{job_file, run};
use notchwright::cli;

const OAK: &str = r#"
name = "Oak by the barn"

[tree]
species = "english oak"
dbh = "720 mm"
height = "21 m"
lean = "3 deg"
lean_bearing = 100

[fell]
bearing = 90
notch = "open face"
"#;

#[test]
fn a_clear_felling() {
    let path = job_file("oak.toml", OAK);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    for want in [
        "Oak by the barn",
        "fell towards 090 E",
        "open face notch, closing at 80 deg",
        "hinge ",
        "back cut ",
        "level with the apex",
        "everyone else stays 42.00 m off",
        "escape routes towards 225 SW and 315 NW",
    ] {
        assert!(r.out.contains(want), "{want:?} not in\n{}", r.out);
    }
}

#[test]
fn something_in_the_way() {
    let text = format!("{OAK}targets = [{{ name = \"shed\", bearing = 95, distance = \"12 m\", width = \"3 m\" }}]\n");
    let path = job_file("oak-shed.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}{}", r.out, r.err);
    assert!(
        r.out.contains("in the way: shed at 095 E, 12.00 m"),
        "{}",
        r.out
    );
    assert!(r.out.contains("misses them"), "{}", r.out);
    // hemmed in both sides, no line will do
    let boxed = format!(
        "{OAK}targets = [{{ name = \"house\", bearing = 60, distance = \"10 m\", width = \"30 m\" }}, {{ name = \"barn\", bearing = 120, distance = \"10 m\", width = \"30 m\" }}, {{ name = \"wall\", bearing = 90, distance = \"10 m\", width = \"4 m\" }}]\n"
    );
    let path = job_file("oak-boxed.toml", &boxed);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS);
    assert!(r.out.contains("rig it down instead"), "{}", r.out);
}

#[test]
fn a_conventional_notch_with_warnings() {
    let text = OAK.replace("open face", "conventional");
    let path = job_file("oak-conv.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(r.out.contains("above the apex"), "{}", r.out);
    assert_eq!(r.code, cli::OK, "{}", r.out);
}

#[test]
fn jobs_that_cannot_be_felled() {
    let path = job_file(
        "ash.toml",
        "[tree]\nspecies = \"ash\"\ndbh = \"400 mm\"\nheight = \"15 m\"\n",
    );
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FAILED);
    assert!(r.err.contains("has no [fell] section"), "{}", r.err);
    let missing = run(&["fell", "no-such-job.toml"]);
    assert_eq!(missing.code, cli::FAILED);
    assert!(missing.err.contains("no-such-job.toml"), "{}", missing.err);
}

#[test]
fn compass_points() {
    use notchwright::cli::compass;
    assert_eq!(compass(0.0), "000 N");
    assert_eq!(compass(359.6), "000 N");
    assert_eq!(compass(44.0), "044 NE");
    assert_eq!(compass(-90.0), "270 W");
    assert_eq!(compass(202.4), "202 S");
    assert_eq!(compass(202.6), "203 SW");
}
