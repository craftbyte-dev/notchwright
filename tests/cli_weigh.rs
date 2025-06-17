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

#[test]
fn weighing_the_limbs() {
    let limbed = ASH.replace(
        r#"down_to = "6 m""#,
        "down_to = \"6 m\"\nlimbs = [{ name = \"road limb\", height = \"10 m\", diameter = \"200 mm\", length = \"4 m\", piece_length = \"2 m\" }]",
    );
    let path = job_file("ash-weigh-limbs.toml", &limbed);
    let r = run(&["weigh", path.to_str().unwrap()]);
    assert!(r.out.contains("out on the road limb, "), "{}", r.out);
    assert!(r.out.contains("2 limb pieces, "), "{}", r.out);
    let json = run(&["weigh", "--json", path.to_str().unwrap()]);
    let v: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    let total: f64 = v["limbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l[1]["mass"].as_f64().unwrap())
        .sum();
    assert!((total - v["limbs_mass"].as_f64().unwrap()).abs() < 1e-9);
    let plain = job_file("ash-weigh-nolimbs.toml", ASH);
    let v: serde_json::Value =
        serde_json::from_str(&run(&["weigh", "--json", plain.to_str().unwrap()]).out).unwrap();
    assert!(v["limbs_mass"].is_null());
}

#[test]
fn the_pieces_as_csv() {
    let limbed = ASH.replace(
        r#"down_to = "6 m""#,
        "down_to = \"6 m\"\nlimbs = [{ name = \"road limb\", height = \"10 m\", diameter = \"200 mm\", length = \"4 m\", piece_length = \"2 m\" }]",
    );
    let path = job_file("ash-weigh-csv.toml", &limbed);
    let r = run(&["weigh", "--csv", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "piece of,from m,to m,butt mm,tip mm,volume m3,mass kg,balance m"
    );
    assert!(lines[1].starts_with("stem,"), "{}", lines[1]);
    assert!(lines.last().unwrap().starts_with("road limb,"), "{}", r.out);
    let j = notchwright::job::read(&path).unwrap();
    let rig = j.rig.unwrap();
    assert_eq!(lines.len(), 1 + rig.pieces.len() + rig.limbs.len());
}
