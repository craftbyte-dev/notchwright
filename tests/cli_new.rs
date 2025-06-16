mod common;

use common::{job_file, run};
use notchwright::cli;

#[test]
fn a_new_job_reads_back() {
    let r = run(&[
        "new",
        "--name",
        "Lime \"by\" the church",
        "--species",
        "lime",
        "--dbh",
        "26in",
        "--height",
        "70ft",
        "--bearing",
        "135",
        "--rig",
        "15m",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let j = notchwright::job::parse(&r.out, "new.toml").unwrap();
    assert_eq!(j.name, "Lime \"by\" the church");
    assert_eq!(j.tree.species.name, "lime");
    assert!((j.tree.stem.height - 21.336).abs() < 1e-9);
    assert_eq!(j.fell.unwrap().bearing, 135.0);
    assert_eq!(j.rig.unwrap().takedown.point, 15.0);
    // commented lines show what else may be given
    assert!(r.out.contains("# lean = \"3 deg\""), "{}", r.out);
}

#[test]
fn just_the_tree() {
    let r = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "600mm",
        "--height",
        "18m",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(!r.out.contains("[fell]") && !r.out.contains("[rig]"));
}

#[test]
fn mistakes_are_caught_before_writing() {
    let r = run(&[
        "new",
        "--species",
        "sycamor",
        "--dbh",
        "600mm",
        "--height",
        "18m",
    ]);
    assert_eq!(r.code, cli::FAILED);
    assert!(r.err.contains("did you mean \"sycamore\""), "{}", r.err);
    let r = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "thick",
        "--height",
        "18m",
    ]);
    assert_eq!(r.code, cli::FAILED);
}

#[test]
fn writing_a_new_file() {
    let existing = job_file("new-existing.toml", "already here");
    let r = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "600mm",
        "--height",
        "18m",
        "-o",
        existing.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::FAILED);
    assert!(r.err.contains("is there already"), "{}", r.err);
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "already here");
    let fresh = existing.with_file_name("new-fresh.toml");
    let _ = std::fs::remove_file(&fresh);
    let w = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "600mm",
        "--height",
        "18m",
        "-o",
        fresh.to_str().unwrap(),
    ]);
    assert_eq!(w.code, cli::OK, "{}", w.err);
    assert!(notchwright::job::read(&fresh).is_ok());
}

#[test]
fn a_new_job_for_a_crane() {
    let r = run(&[
        "new",
        "--species",
        "douglas fir",
        "--dbh",
        "700mm",
        "--height",
        "25m",
        "--crane",
        "6:12, 12:6, 18:3.5",
        "--radius",
        "10m",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let j = notchwright::job::parse(&r.out, "new.toml").unwrap();
    let c = j.crane.unwrap();
    assert_eq!((c.radius, c.rigging, c.pieces.len()), (10.0, 150.0, 3));
    // with a rig the crane takes the rig's pieces, so gives no cuts of its own
    let both = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "600mm",
        "--height",
        "18m",
        "--rig",
        "14m",
        "--crane",
        "6:12",
        "--radius",
        "5m",
    ]);
    let j = notchwright::job::parse(&both.out, "new.toml").unwrap();
    assert_eq!(j.crane.unwrap().pieces, j.rig.unwrap().pieces);
    // a chart with no radius is refused before anything is written
    assert_eq!(
        run(&[
            "new",
            "--species",
            "oak",
            "--dbh",
            "600mm",
            "--height",
            "18m",
            "--crane",
            "6:12"
        ])
        .code,
        cli::USAGE
    );
    // and the commented options all read when they are taken out of their comments
    let full = run(&[
        "new",
        "--species",
        "oak",
        "--dbh",
        "600mm",
        "--height",
        "18m",
        "--bearing",
        "90",
        "--rig",
        "14m",
    ]);
    let uncommented = full.out.replace("# ", "");
    assert!(
        notchwright::job::parse(&uncommented, "full.toml").is_ok(),
        "{uncommented}"
    );
}
