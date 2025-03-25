use notchwright::cli;

pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub fn run(args: &[&str]) -> Ran {
    let mut argv = vec!["notchwright".to_string()];
    argv.extend(args.iter().map(|s| s.to_string()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = cli::run(&argv, &mut out, &mut err);
    Ran {
        code,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
    }
}

#[test]
fn height_from_a_sighting() {
    let r = run(&[
        "height",
        "--distance",
        "20m",
        "--top",
        "45deg",
        "--base",
        "-5deg",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains("horizontal distance 20.00 m"), "{}", r.out);
    assert!(r.out.contains("height 21.75 m"), "{}", r.out);
    // a percentage dial on a slope
    let s = run(&[
        "height",
        "--distance",
        "60ft",
        "--top",
        "80%",
        "--base",
        "-10%",
        "--slope",
        "5deg",
    ]);
    assert_eq!(s.code, cli::OK, "{}", s.err);
    assert!(s.out.contains("height 16.40 m"), "{}", s.out);
}

#[test]
fn a_leaning_stem() {
    let r = run(&[
        "height",
        "--distance",
        "20m",
        "--top",
        "45deg",
        "--base",
        "-5deg",
        "--lean",
        "8deg",
    ]);
    assert!(r.out.contains("leaning 8.0 deg towards you"), "{}", r.out);
    let away = run(&[
        "height",
        "--distance",
        "20m",
        "--top",
        "45deg",
        "--base",
        "-5deg",
        "--lean",
        "8deg",
        "--away",
    ]);
    assert!(away.out.contains("away"), "{}", away.out);
    // leaning away, the same sighting is a longer stem
    let len = |s: &str| -> f64 {
        let l = s.lines().find(|l| l.starts_with("stem length")).unwrap();
        l.split_whitespace().nth(2).unwrap().parse().unwrap()
    };
    assert!(len(&away.out) > len(&r.out));
}

#[test]
fn the_species_table() {
    let all = run(&["species"]);
    assert_eq!(all.code, cli::OK);
    assert_eq!(all.out.lines().count(), 2 + notchwright::species::ALL.len());
    let one = run(&["species", "leylandii"]);
    assert!(
        one.out.contains("leyland cypress") && one.out.lines().count() == 3,
        "{}",
        one.out
    );
    let bad = run(&["species", "sycamor"]);
    assert_eq!(bad.code, cli::FAILED);
    assert!(bad.err.contains("did you mean \"sycamore\""), "{}", bad.err);
}

#[test]
fn usage_and_failures() {
    let none = run(&[]);
    assert_eq!(none.code, cli::USAGE);
    assert!(none.err.contains("Usage"), "{}", none.err);
    let help = run(&["--help"]);
    assert_eq!(help.code, cli::OK);
    assert!(
        help.out.contains("height") && help.out.contains("species"),
        "{}",
        help.out
    );
    let version = run(&["--version"]);
    assert_eq!(
        (version.code, version.out.trim()),
        (cli::OK, "notchwright 0.1.0")
    );
    let missing = run(&["height", "--distance", "20m"]);
    assert_eq!(missing.code, cli::USAGE);
    let bad = run(&[
        "height",
        "--distance",
        "far",
        "--top",
        "45deg",
        "--base",
        "-5deg",
    ]);
    assert_eq!(bad.code, cli::FAILED);
    assert!(
        bad.err.starts_with("notchwright: \"far\" is not a length"),
        "{}",
        bad.err
    );
    let below = run(&[
        "height",
        "--distance",
        "20m",
        "--top",
        "-10deg",
        "--base",
        "-5deg",
    ]);
    assert_eq!(below.code, cli::FAILED);
    assert!(below.err.contains("sighting:"), "{}", below.err);
}
