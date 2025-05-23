mod common;

use common::run;
use notchwright::cli;

#[test]
fn the_rope_table() {
    let r = run(&["ropes"]);
    assert_eq!(r.code, cli::OK);
    assert_eq!(r.out.lines().count(), 2 + notchwright::rope::ALL.len());
    let db16 = r.out.lines().find(|l| l.starts_with("db16")).unwrap();
    for want in ["57.0 kN", "11.4 kN", "5.7 kN", "1.5%", "0.18"] {
        assert!(db16.contains(want), "{want} not in {db16}");
    }
}

#[test]
fn the_knot_table() {
    let r = run(&["knots"]);
    assert_eq!(r.code, cli::OK);
    assert!(
        r.out
            .lines()
            .any(|l| l.starts_with("bowline") && l.ends_with("60%")),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("a pin  4 times the rope    75%"),
        "{}",
        r.out
    );
}

#[test]
fn one_catch() {
    let r = run(&[
        "shock", "--mass", "60kg", "--drop", "0.5m", "--length", "20m",
    ]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .contains("60 kg falling 0.50 m onto 20.00 m of 16 mm double braid polyester"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("within the rope's 5.7 kN at 10:1"),
        "{}",
        r.out
    );
    let hard = run(&[
        "shock", "--mass", "200kg", "--drop", "2m", "--length", "15m", "--rope", "hm12",
    ]);
    assert_eq!(hard.code, cli::FINDINGS);
    assert!(hard.out.contains("over the rope's 10.0 kN"), "{}", hard.out);
    let bad = run(&[
        "shock", "--mass", "heavy", "--drop", "2m", "--length", "15m",
    ]);
    assert_eq!(bad.code, cli::FAILED);
    let rope = run(&[
        "shock", "--mass", "20kg", "--drop", "2m", "--length", "15m", "--rope", "twine",
    ]);
    assert!(rope.err.contains("no rope \"twine\""), "{}", rope.err);
}

#[test]
fn converting_and_shadows() {
    let r = run(&["convert", "60ft", "--to", "m"]);
    assert_eq!(
        (r.code, r.out.trim()),
        (cli::OK, "60ft is 18.288 m (length)")
    );
    let f = run(&["convert", "7200lbf", "--to", "kN"]);
    assert!(f.out.contains("is 32.0272 kN (force)"), "{}", f.out);
    assert_eq!(run(&["convert", "60", "--to", "m"]).code, cli::FAILED);
    let s = run(&["shadow", "--shadow", "15m", "--stick-shadow", "75cm"]);
    assert_eq!(s.code, cli::OK, "{}", s.err);
    assert!(
        s.out.contains("height 20.00 m") && s.out.contains("the sun is 53.1 deg up"),
        "{}",
        s.out
    );
    assert_eq!(
        run(&["shadow", "--shadow", "15m", "--stick-shadow", "0m"]).code,
        cli::FAILED
    );
}

#[test]
fn the_tables_as_json() {
    let r = run(&["ropes", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(v.as_array().unwrap().len(), notchwright::rope::ALL.len());
    assert_eq!(v[2]["id"], "db16");
    assert!((v[2]["stiffness"].as_f64().unwrap() - 380.0).abs() < 1e-9);
    let s = run(&["species", "--json", "ash"]);
    let v: serde_json::Value = serde_json::from_str(&s.out).unwrap();
    assert_eq!(v[0]["name"], "ash");
    assert_eq!(v[0]["splits"], true);
    let all = run(&["species", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&all.out).unwrap();
    assert_eq!(v.as_array().unwrap().len(), notchwright::species::ALL.len());
}
