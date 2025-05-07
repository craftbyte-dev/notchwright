mod common;

use common::{job_file, run};
use notchwright::cli;
use serde_json::Value;

const OAK: &str = r#"
name = "Oak by the barn"

[tree]
species = "english oak"
dbh = "720 mm"
height = "21 m"
lean = "3 deg"
lean_bearing = 270

[fell]
bearing = 90
targets = [{ name = "shed", bearing = 95, distance = "12 m", width = "3 m" }]

[rig]
rope = "db16"
point = "14 m"
cuts = ["18 m", "16 m"]
"#;

fn json(args: &[&str]) -> (i32, Value) {
    let r = run(args);
    let v = serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("{e}\n{}{}", r.out, r.err));
    (r.code, v)
}

#[test]
fn the_felling_plan_as_json() {
    let path = job_file("oak-json.toml", OAK);
    let (code, v) = json(&["fell", "--json", path.to_str().unwrap()]);
    assert_eq!(code, cli::FINDINGS);
    assert_eq!(v["name"], "Oak by the barn");
    assert_eq!(v["notch"]["kind"], "open face");
    assert_eq!(v["notch"]["closes_at"], 80.0);
    assert_eq!(v["zone"]["escape"], serde_json::json!([225.0, 315.0]));
    assert_eq!(v["in_the_way"], serde_json::json!(["shed"]));
    // leaning back it needs lifting
    assert!(v["tipping"]["behind"].as_f64().unwrap() > 0.0);
    assert!(v["tipping"]["wedges"].as_u64().unwrap() >= 1);
    // the same figures the text gives
    let j = notchwright::job::read(&path).unwrap();
    let plan = &j.fell.as_ref().unwrap().plan;
    assert_eq!(v["notch"]["hinge"].as_f64().unwrap(), plan.hinge);
    assert_eq!(v["diameter"].as_f64().unwrap(), plan.diameter);
}

#[test]
fn the_weights_as_json() {
    let path = job_file("oak-json-weigh.toml", OAK);
    let (code, v) = json(&["weigh", "--json", path.to_str().unwrap()]);
    assert_eq!(code, cli::OK);
    let j = notchwright::job::read(&path).unwrap();
    assert_eq!(v["mass"].as_f64().unwrap(), j.tree.mass());
    assert!(v["forward"].as_f64().unwrap() < 0.0);
    let ps = v["pieces"].as_array().unwrap();
    assert_eq!(ps.len(), 2);
    assert_eq!(ps[0]["from"], 18.0);
    let sum: f64 = ps.iter().map(|p| p["mass"].as_f64().unwrap()).sum();
    assert!((sum - v["pieces_mass"].as_f64().unwrap()).abs() < 1e-9);
    // a tree with no fall line or rig has nothing forward and no pieces
    let bare = job_file(
        "birch-json.toml",
        "[tree]\nspecies = \"birch\"\ndbh = \"300 mm\"\nheight = \"14 m\"\n",
    );
    let (_, b) = json(&["weigh", "--json", bare.to_str().unwrap()]);
    assert!(b["forward"].is_null() && b["pieces_mass"].is_null());
    assert_eq!(b["pieces"], serde_json::json!([]));
}

#[test]
fn the_takedown_as_json_and_csv() {
    let path = job_file("oak-json-rig.toml", OAK);
    let (code, v) = json(&["rig", "--json", path.to_str().unwrap()]);
    let steps = v["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2);
    let fails = steps.iter().filter(|s| s["ok"] == false).count();
    assert_eq!(v["failures"].as_u64().unwrap() as usize, fails);
    assert_eq!(code, if fails == 0 { cli::OK } else { cli::FINDINGS });
    assert_eq!(v["rope"], "16 mm double braid polyester");
    let worst = steps
        .iter()
        .map(|s| s["point"].as_f64().unwrap())
        .fold(0.0, f64::max);
    assert_eq!(v["worst_point"].as_f64().unwrap(), worst);
    let csv = run(&["rig", "--csv", path.to_str().unwrap()]);
    let lines: Vec<_> = csv.out.lines().collect();
    assert_eq!(lines.len(), 3, "{}", csv.out);
    assert!(
        lines[0].starts_with("from m,to m,mass kg,tie m,drop m"),
        "{}",
        lines[0]
    );
    assert!(lines[1].starts_with("18.00,21.00,"), "{}", lines[1]);
    let both = run(&["rig", "--csv", "--json", path.to_str().unwrap()]);
    assert_eq!(both.code, cli::USAGE);
}

#[test]
fn csv_cells_are_quoted_when_they_must_be() {
    use notchwright::report::csv;
    let rows = vec![
        vec!["a".to_string(), "b, c".to_string()],
        vec!["say \"hi\"".to_string(), "two\nlines".to_string()],
    ];
    assert_eq!(
        csv(&rows),
        "a,\"b, c\"\n\"say \"\"hi\"\"\",\"two\nlines\"\n"
    );
}

#[test]
fn the_text_and_the_json_agree() {
    let path = job_file("oak-agree.toml", OAK);
    let (_, v) = json(&["rig", "--json", path.to_str().unwrap()]);
    let text = run(&["rig", path.to_str().unwrap()]).out;
    for s in v["steps"].as_array().unwrap() {
        if s["ok"] == false {
            let advice = s["advice"].as_str().unwrap();
            assert!(
                !advice.is_empty() && text.contains(advice),
                "{advice:?} not in\n{text}"
            );
        } else {
            assert_eq!(s["advice"], "");
        }
    }
    assert!(text.contains(v["redirect"].as_str().unwrap()), "{text}");
}

#[test]
fn the_tie_is_reported() {
    let butt = OAK.replace(
        r#"point = "14 m""#,
        "point = \"14 m\"\ntie = \"butt\"\ntie_above = \"400 mm\"",
    );
    let path = job_file("oak-json-tie.toml", &butt);
    let (_, v) = json(&["rig", "--json", path.to_str().unwrap()]);
    assert_eq!(v["tie"], "400 mm above the butt");
    let text = run(&["rig", path.to_str().unwrap()]);
    assert!(
        text.out.contains("each piece tied 400 mm above the butt"),
        "{}",
        text.out
    );
}
