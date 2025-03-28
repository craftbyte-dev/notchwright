mod common;

use common::{job_file, run};
use notchwright::cli;

const ASH: &str = r#"
name = "Ash over the drive"

[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"
lean = "4 deg"
lean_bearing = 270

[fell]
bearing = 90

[rig]
rope = "db16"
point = "12 m"
piece_length = "2.5 m"
down_to = "6 m"
"#;

#[test]
fn weighing_a_tree() {
    let path = job_file("ash-weigh.toml", ASH);
    let r = run(&["weigh", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    let j = notchwright::job::read(&path).unwrap();
    let mass = format!("tree   {:>9}", notchwright::units::kilograms(j.tree.mass()));
    assert!(r.out.contains(&mass), "{mass:?} not in\n{}", r.out);
    assert!(
        r.out.contains("crown ") && r.out.contains("(67% of the stem)"),
        "{}",
        r.out
    );
    // leaning west and felled east, its weight is behind the stump
    assert!(
        r.out.contains("behind the stump on a fall to 090 E"),
        "{}",
        r.out
    );
}

#[test]
fn weighing_the_pieces() {
    let path = job_file("ash-pieces.toml", ASH);
    let r = run(&["weigh", path.to_str().unwrap()]);
    let j = notchwright::job::read(&path).unwrap();
    let n = j.rig.as_ref().unwrap().pieces.len();
    assert!(r.out.contains(&format!("{n} pieces, ")), "{}", r.out);
    assert!(
        r.out.contains("the heaviest") && r.out.contains("from 6 m"),
        "{}",
        r.out
    );
    // one line for each piece under the heading
    let rows = r
        .out
        .lines()
        .skip_while(|l| !l.contains("balance"))
        .skip(1)
        .take_while(|l| !l.contains("pieces,"))
        .count();
    assert_eq!(rows, n);
}

#[test]
fn a_tree_with_nothing_planned() {
    let path = job_file(
        "birch.toml",
        "[tree]\nspecies = \"birch\"\ndbh = \"300 mm\"\nheight = \"14 m\"\n",
    );
    let r = run(&["weigh", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains("centre of gravity") && !r.out.contains("stump on a fall"),
        "{}",
        r.out
    );
    assert!(!r.out.contains("pieces,"), "{}", r.out);
}
