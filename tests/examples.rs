//! Every example job runs through the commands it is written for and says what its
//! comment says it will, so the examples the README points to always work.

mod common;

use common::run;
use notchwright::cli;
use std::path::PathBuf;

fn example(name: &str) -> String {
    let p: PathBuf = [env!("CARGO_MANIFEST_DIR"), "examples", name]
        .iter()
        .collect();
    p.to_str().unwrap().to_string()
}

#[test]
fn every_example_reads() {
    let dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), "examples"].iter().collect();
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .map(|p| p.to_str().unwrap().to_string())
        .collect();
    files.sort();
    assert_eq!(files.len(), 4, "{files:?}");
    let mut args = vec!["check"];
    args.extend(files.iter().map(String::as_str));
    let r = run(&args);
    assert_ne!(r.code, cli::FAILED, "{}{}", r.out, r.err);
    for f in &files {
        assert!(
            notchwright::job::read(std::path::Path::new(f)).is_ok(),
            "{f}"
        );
    }
}

#[test]
fn the_oak_wants_a_pull_line() {
    let r = run(&["fell", &example("oak-by-the-barn.toml")]);
    assert_eq!(r.code, cli::FINDINGS, "{}", r.out);
    assert!(r.out.contains("behind the hinge"), "{}", r.out);
    assert!(
        r.out.contains("pull it over with a line instead"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("a line tied 10.00 m up to an anchor 38.00 m off"),
        "{}",
        r.out
    );
    // the shed is off the line and the gate beyond the reach
    assert!(!r.out.contains("in the way"), "{}", r.out);
}

#[test]
fn the_ash_comes_down_within_the_rig() {
    let r = run(&["rig", &example("ash-over-the-drive.toml")]);
    assert_eq!(r.code, cli::OK, "{}", r.out);
    assert!(r.out.contains("every piece is within the rig"), "{}", r.out);
    assert!(
        r.out.contains("moving the block down to 10.00 m"),
        "{}",
        r.out
    );
    assert!(r.out.contains("[road limb, "), "{}", r.out);
    let report = run(&["report", &example("ash-over-the-drive.toml")]);
    assert!(report.out.contains("## Takedown"), "{}", report.out);
}

#[test]
fn the_fir_is_picked_by_crane() {
    let r = run(&["picks", &example("fir-in-the-garden.toml")]);
    assert_eq!(r.code, cli::OK, "{}", r.out);
    assert!(r.out.contains("every pick is routine"), "{}", r.out);
}

#[test]
fn the_birch_wants_a_bore_cut() {
    let r = run(&["fell", &example("birch-on-the-bank.toml")]);
    assert_eq!(r.code, cli::FINDINGS, "{}", r.out);
    assert!(
        r.out.contains("bore the back cut behind the hinge"),
        "{}",
        r.out
    );
    assert!(r.out.contains("humboldt notch"), "{}", r.out);
    let svg = run(&["draw", "--notch", &example("birch-on-the-bank.toml")]);
    assert!(svg.out.starts_with("<svg"));
}

#[test]
fn the_check_says_what_the_felling_plan_says() {
    for name in ["oak-by-the-barn.toml", "birch-on-the-bank.toml"] {
        let fell = run(&["fell", &example(name)]);
        let check = run(&["check", &example(name)]);
        assert_eq!(fell.code, check.code, "{name}");
        for note in fell.out.lines().filter_map(|l| l.strip_prefix("note: ")) {
            assert!(
                check.out.contains(note),
                "{name}: {note:?} not in\n{}",
                check.out
            );
        }
        let json = run(&["fell", "--json", &example(name)]);
        assert_eq!(json.code, fell.code, "{name}");
    }
}

#[test]
fn the_fir_sheet_lists_its_picks() {
    let r = run(&["report", &example("fir-in-the-garden.toml")]);
    assert_eq!(r.code, cli::OK, "{}", r.out);
    assert!(r.out.contains("## Crane picks\n"), "{}", r.out);
    assert!(r.out.contains("Picked at 13.00 m, landed at 21.00 m, with 180 kg of rigging and 20% on each guessed weight."), "{}", r.out);
    assert_eq!(r.out.matches(" | routine |").count(), 6, "{}", r.out);
}
