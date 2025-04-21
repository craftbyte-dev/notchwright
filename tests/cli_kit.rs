mod common;

use common::run;
use notchwright::cli;

#[test]
fn a_pulley_system() {
    let r = run(&["pulley", "3:1", "--load", "4kN"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains("3:1 (MFL): 3 to 1 with no friction"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("2.71 to 1 through sheaves at 90%"),
        "{}",
        r.out
    );
    assert!(r.out.contains("3 m of rope pulled through"), "{}", r.out);
    assert!(
        r.out.contains("holding 4.0 kN takes a pull of 1.5 kN"),
        "{}",
        r.out
    );
    let carabiners = run(&["pulley", "MFMA", "--efficiency", "0.5"]);
    assert!(
        carabiners.out.contains("1.88 to 1 through sheaves at 50%"),
        "{}",
        carabiners.out
    );
    let bad = run(&["pulley", "7:1"]);
    assert_eq!(bad.code, cli::FAILED);
    assert!(bad.err.contains("pulleys:"), "{}", bad.err);
}

#[test]
fn choosing_a_sling() {
    let r = run(&["sling", "--load", "1.5t"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out
            .contains("the lightest sling is green, 1.6 t in this hitch"),
        "{}",
        r.out
    );
    let basket = run(&[
        "sling", "--load", "1500kg", "--hitch", "basket", "--angle", "20",
    ]);
    assert!(basket.out.contains("violet"), "{}", basket.out);
    let vertical = run(&["sling", "--load", "2.5t", "--hitch", "vertical"]);
    assert!(vertical.out.contains("yellow, 3.0 t"), "{}", vertical.out);
    let heavy = run(&[
        "sling", "--load", "9t", "--hitch", "choker", "--angle", "130",
    ]);
    assert_eq!(heavy.code, cli::FINDINGS);
    assert!(heavy.out.contains("no single sling"), "{}", heavy.out);
    for bad in [
        vec!["sling", "--load", "1t", "--hitch", "lasso"],
        vec![
            "sling", "--load", "1t", "--hitch", "vertical", "--angle", "10",
        ],
        vec![
            "sling", "--load", "1t", "--hitch", "basket", "--angle", "70",
        ],
    ] {
        assert_eq!(run(&bad).code, cli::FAILED, "{bad:?}");
    }
}

const CHART: &str = "3:12, 6:7.5, 10:4, 14:2.5";

#[test]
fn a_crane_pick() {
    let r = run(&["crane", "--chart", CHART, "--mass", "2t", "--radius", "8m"]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .contains("picked at 8.00 m: 2.55 t against 4.0 t on the chart, 64%; routine"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("the pick is the piece with 20% on its weight and 150 kg of rigging"),
        "{}",
        r.out
    );
    // landed further out the same pick is critical
    let land = run(&[
        "crane", "--chart", CHART, "--mass", "2t", "--radius", "8m", "--land", "12m",
    ]);
    assert_eq!(land.code, cli::FINDINGS);
    assert!(
        land.out.contains(
            "landed at 12.00 m: 2.55 t against 2.5 t on the chart, 102%; not to be lifted"
        ),
        "{}",
        land.out
    );
    let far = run(&[
        "crane", "--chart", CHART, "--mass", "500kg", "--radius", "16m",
    ]);
    assert!(
        far.out.contains("beyond the chart's 14.00 m"),
        "{}",
        far.out
    );
    let critical = run(&[
        "crane", "--chart", CHART, "--mass", "2.4t", "--radius", "8m",
    ]);
    assert!(critical.out.contains("a critical lift"), "{}", critical.out);
    let bad = run(&[
        "crane",
        "--chart",
        "3:12, 6:13",
        "--mass",
        "1t",
        "--radius",
        "4m",
    ]);
    assert_eq!(bad.code, cli::FAILED);
    assert!(bad.err.contains("crane: the chart rises"), "{}", bad.err);
}

#[test]
fn a_speedline() {
    let r = run(&[
        "speedline",
        "--span",
        "30m",
        "--fall",
        "10m",
        "--mass",
        "60kg",
    ]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .contains("31.62 m of 16 mm double braid polyester from 10.00 m up, 30.00 m across"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("60 kg at its worst, 50% of the way down:"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("within the rope's 11.4 kN at 5:1"),
        "{}",
        r.out
    );
    let heavy = run(&[
        "speedline",
        "--span",
        "30m",
        "--fall",
        "10m",
        "--mass",
        "400kg",
        "--pretension",
        "5kN",
        "--rope",
        "db12",
    ]);
    assert_eq!(heavy.code, cli::FINDINGS, "{}", heavy.out);
    assert!(
        heavy.out.contains("over the rope's 6.4 kN at 5:1"),
        "{}",
        heavy.out
    );
    let bad = run(&[
        "speedline",
        "--span",
        "0m",
        "--fall",
        "10m",
        "--mass",
        "60kg",
    ]);
    assert_eq!(bad.code, cli::FAILED);
}
