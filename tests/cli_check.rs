mod common;

use common::{job_file, run};
use notchwright::cli;

const CLEAR: &str = r#"
name = "Birch by the gate"
[tree]
species = "birch"
dbh = "300 mm"
height = "14 m"
[fell]
bearing = 180
"#;

const SHED: &str = r#"
name = "Oak by the shed"
[tree]
species = "english oak"
dbh = "720 mm"
height = "21 m"
[fell]
bearing = 90
targets = [{ name = "shed", bearing = 92, distance = "12 m", width = "3 m" }]
"#;

#[test]
fn checking_jobs() {
    let clear = job_file("check-clear.toml", CLEAR);
    let shed = job_file("check-shed.toml", SHED);
    let r = run(&["check", clear.to_str().unwrap(), shed.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}{}", r.out, r.err);
    assert!(
        r.out.contains("Birch by the gate, silver birch, to fell"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("  shed is in the way of the fall"),
        "{}",
        r.out
    );
    let quiet = run(&[
        "check",
        "--quiet",
        clear.to_str().unwrap(),
        shed.to_str().unwrap(),
    ]);
    assert!(
        !quiet.out.contains("Birch") && quiet.out.contains("Oak by the shed"),
        "{}",
        quiet.out
    );
    let ok = run(&["check", clear.to_str().unwrap()]);
    assert_eq!(ok.code, cli::OK);
}

#[test]
fn a_rig_that_cannot_take_its_pieces() {
    let text = format!(
        "{CLEAR}[rig]\nrope = \"db12\"\npoint = \"10 m\"\ncuts = [\"12 m\", \"8 m\", \"5 m\"]\n"
    );
    let path = job_file("check-rig.toml", &text);
    let r = run(&["check", path.to_str().unwrap()]);
    assert!(
        r.out.contains("pieces are more than the rig can take"),
        "{}",
        r.out
    );
    assert!(r.out.contains("to fell and rig"), "{}", r.out);
}

#[test]
fn broken_files_are_named() {
    let clear = job_file("check-good.toml", CLEAR);
    let bad = job_file("check-bad.toml", "[tree]\nspecies = \"oak\"\n");
    let r = run(&[
        "check",
        clear.to_str().unwrap(),
        bad.to_str().unwrap(),
        "missing.toml",
    ]);
    assert_eq!(r.code, cli::FAILED);
    assert!(
        r.out
            .contains("check-bad.toml: tree: give a height or a sighting"),
        "{}",
        r.out
    );
    assert!(r.out.contains("missing.toml: missing.toml"), "{}", r.out);
    assert_eq!(run(&["check"]).code, cli::FAILED);
}

#[test]
fn checking_as_json() {
    let clear = job_file("json-clear.toml", CLEAR);
    let shed = job_file("json-shed.toml", SHED);
    let bad = job_file("json-bad.toml", "[tree]\nspecies = 7\n");
    let r = run(&[
        "check",
        "--json",
        clear.to_str().unwrap(),
        shed.to_str().unwrap(),
        bad.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::FAILED);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    let all = v.as_array().unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0]["name"], "Birch by the gate");
    assert_eq!(all[0]["notes"], serde_json::json!([]));
    assert_eq!(all[1]["notes"][0], "shed is in the way of the fall");
    assert!(
        all[2]["error"]
            .as_str()
            .unwrap()
            .contains("json-bad.toml:2:11:"),
        "{}",
        all[2]["error"]
    );
    assert!(all[2]["name"].is_null());
    let ok = run(&["check", "--json", clear.to_str().unwrap()]);
    assert_eq!(ok.code, cli::OK);
}
