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
