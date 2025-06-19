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

#[test]
fn a_back_leaner_wants_wedges() {
    let back = OAK.replace("lean_bearing = 100", "lean_bearing = 270");
    let path = job_file("oak-back.toml", &back);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(r.out.contains("behind the hinge: lift"), "{}", r.out);
    assert!(r.out.contains("wedge"), "{}", r.out);
    // the same tree leaning the way it falls goes on its own
    let path = job_file("oak-fwd.toml", OAK);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(r.out.contains("goes on its own"), "{}", r.out);
}

#[test]
fn a_hard_back_lean_and_a_pull_line() {
    let hard = OAK
        .replace("lean_bearing = 100", "lean_bearing = 270")
        .replace(r#"lean = "3 deg""#, r#"lean = "8 deg""#);
    let text = format!("{hard}pull = {{ at = \"10 m\", anchor = \"20 m\" }}\n");
    let path = job_file("oak-pull.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}", r.out);
    assert!(r.out.contains("more than two wedges stacked"), "{}", r.out);
    assert!(
        r.out
            .contains("a line tied 10.00 m up to an anchor 20.00 m off pulls"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("inside a tree length and a half"),
        "{}",
        r.out
    );
}

#[test]
fn a_side_lean_tapers_the_hinge() {
    // leaning south while felled east is a lean to the right
    let side = OAK.replace("lean_bearing = 100", "lean_bearing = 180");
    let path = job_file("oak-side.toml", &side);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS);
    assert!(
        r.out
            .contains("to the right of the line; taper the hinge from 112 mm on the left to 37 mm on the right"),
        "{}",
        r.out
    );
}

#[test]
fn a_heavy_forward_lean_wants_a_bore_cut() {
    let ash = OAK
        .replace("english oak", "ash")
        .replace(r#"lean = "3 deg""#, r#"lean = "6 deg""#)
        .replace("lean_bearing = 100", "lean_bearing = 90");
    let path = job_file("ash-forward.toml", &ash);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}", r.out);
    assert!(
        r.out
            .contains("bore the back cut behind the hinge and leave a"),
        "{}",
        r.out
    );
    assert!(r.out.contains("strap at the back to cut last"), "{}", r.out);
    let json = run(&["fell", "--json", path.to_str().unwrap()]);
    let v: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert!(v["strap"].as_f64().unwrap() > 0.0);
    // the original oak, leaning a little, wants a straight back cut
    let plain = job_file("oak-straight.toml", OAK);
    let v: serde_json::Value =
        serde_json::from_str(&run(&["fell", "--json", plain.to_str().unwrap()]).out).unwrap();
    assert!(v["strap"].is_null());
}

#[test]
fn drawing_the_notch() {
    let path = job_file("oak-notch.toml", OAK);
    let r = run(&["draw", "--notch", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains("<title>open face notch</title>"),
        "{}",
        r.out
    );
    let bare = job_file(
        "ash-nonotch.toml",
        "[tree]\nspecies = \"ash\"\ndbh = \"300 mm\"\nheight = \"12 m\"\n",
    );
    let r = run(&["draw", "--notch", bare.to_str().unwrap()]);
    assert_eq!(r.code, cli::FAILED);
    assert!(r.err.contains("no [fell] section"), "{}", r.err);
}

#[test]
fn which_way_it_would_go_on_its_own() {
    // leaning to 100 it would go east by south
    let path = job_file("oak-natural.toml", OAK);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(
        r.out.contains("on its own it would go towards 100 E"),
        "{}",
        r.out
    );
    // with a heavy crown to the north as well, its weight swings round towards it
    let crowned = OAK.replace(
        "lean_bearing = 100",
        "lean_bearing = 100\ncrown_offset = \"3 m\"\ncrown_bearing = 0",
    );
    let path = job_file("oak-natural-crown.toml", &crowned);
    let j = notchwright::job::read(&path).unwrap();
    let n = notchwright::report::natural_fall(&j).unwrap().unwrap();
    assert!(n < 100.0 && n > 0.0, "{n}");
    // an upright tree with an even crown has no way of its own
    let upright = OAK.replace(r#"lean = "3 deg""#, r#"lean = "0 deg""#);
    let path = job_file("oak-natural-none.toml", &upright);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(!r.out.contains("on its own"), "{}", r.out);
}

#[test]
fn a_hollow_stem() {
    let hollow = OAK.replace(
        r#"height = "21 m""#,
        "height = \"21 m\"\ncavity = \"600 mm\"",
    );
    let path = job_file("oak-hollow.toml", &hollow);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS);
    assert!(
        r.out
            .contains("the sound shell is 0.20 of the radius at the cut, under 0.3"),
        "{}",
        r.out
    );
    assert!(r.out.contains("the hinge runs into the rot"), "{}", r.out);
    let check = run(&["check", path.to_str().unwrap()]);
    assert!(
        check.out.contains("the hinge runs into the rot"),
        "{}",
        check.out
    );
    let sound = OAK.replace(
        r#"height = "21 m""#,
        "height = \"21 m\"\ncavity = \"150 mm\"",
    );
    let path = job_file("oak-sound.toml", &sound);
    assert!(!run(&["fell", path.to_str().unwrap()]).out.contains("rot"));
}

#[test]
fn the_decay_calculator() {
    let r = run(&["decay", "--diameter", "800mm", "--cavity", "400mm"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains("sound shell 200 mm")
            && r.out.contains("t/R 0.50")
            && r.out.contains("12.5% of its bending strength lost"),
        "{}",
        r.out
    );
    assert!(r.out.contains("a cavity up to 560 mm"), "{}", r.out);
    let bad = run(&["decay", "--diameter", "800mm", "--cavity", "650mm"]);
    assert_eq!(bad.code, cli::FINDINGS);
    assert!(bad.out.contains("likely to fail"), "{}", bad.out);
}

#[test]
fn drawing_the_zone_from_the_command_line() {
    let path = job_file("oak-zone.toml", OAK);
    let r = run(&["draw", "--zone", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains("felling zone</title>"), "{}", r.out);
    assert_eq!(
        run(&["draw", "--zone", "--notch", path.to_str().unwrap()]).code,
        cli::USAGE
    );
}

#[test]
fn a_blocked_escape_route() {
    let text = format!("{OAK}targets = [{{ name = \"log pile\", bearing = 225, distance = \"4 m\", width = \"2 m\" }}]\n");
    let path = job_file("oak-escape.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS);
    assert!(
        r.out
            .contains("note: the escape route towards 225 is blocked by the log pile 4.00 m off"),
        "{}",
        r.out
    );
    let c = run(&["check", path.to_str().unwrap()]);
    assert!(c.out.contains("blocked by the log pile"), "{}", c.out);
}

#[test]
fn a_longer_escape_wanted() {
    let text = format!("{OAK}escape_clear = \"10 m\"\ntargets = [{{ name = \"bench\", bearing = 315, distance = \"8 m\" }}]\n");
    let path = job_file("oak-escape-far.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(
        r.out.contains("blocked by the bench 8.00 m off"),
        "{}",
        r.out
    );
    let near = text.replace("escape_clear = \"10 m\"", "escape_clear = \"5 m\"");
    let path = job_file("oak-escape-near.toml", &near);
    assert!(!run(&["fell", path.to_str().unwrap()])
        .out
        .contains("blocked"));
}

#[test]
fn drawing_the_stump_from_the_command_line() {
    let path = job_file("oak-stump.toml", OAK);
    let r = run(&["draw", "--stump", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains("notch from above</title>"), "{}", r.out);
    assert_eq!(
        run(&["draw", "--stump", "--zone", path.to_str().unwrap()]).code,
        cli::USAGE
    );
}

#[test]
fn felled_down_a_bank() {
    let text = OAK.replace("bearing = 90", "bearing = 90\nslope = \"18 deg\"");
    let path = job_file("oak-slope.toml", &text);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS);
    assert!(
        r.out
            .contains("note: felled 18 deg downhill the stem may slide or roll"),
        "{}",
        r.out
    );
    assert!(
        !r.out.contains("everyone else stays 42.00 m off"),
        "{}",
        r.out
    );
    let up = OAK.replace("bearing = 90", "bearing = 90\nslope = \"-14 deg\"");
    let path = job_file("oak-uphill.toml", &up);
    assert!(run(&["check", path.to_str().unwrap()])
        .out
        .contains("kick back off the stump"));
    let cliff = OAK.replace("bearing = 90", "bearing = 90\nslope = \"70 deg\"");
    assert!(notchwright::job::parse(&cliff, "oak.toml")
        .unwrap_err()
        .to_string()
        .contains("fell.slope"));
}

#[test]
fn the_crown_it_was_worked_out_with() {
    let path = job_file("oak-spread.toml", OAK);
    let r = run(&["fell", path.to_str().unwrap()]);
    assert!(
        r.out.contains("with a crown taken as 8.40 m across"),
        "{}",
        r.out
    );
    let given = OAK.replace("bearing = 90", "bearing = 90\ncrown_spread = \"12 m\"");
    let path = job_file("oak-spread-given.toml", &given);
    let v: serde_json::Value =
        serde_json::from_str(&run(&["fell", "--json", path.to_str().unwrap()]).out).unwrap();
    assert_eq!(v["zone"]["crown_spread"], 12.0);
    assert_eq!(v["zone"]["reach"], 27.0);
}
