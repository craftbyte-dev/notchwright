use notchwright::units::{self, Kind};
use notchwright::Error;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn lengths() {
    for (text, want) in [
        ("18", 18.0),
        ("18 m", 18.0),
        ("450mm", 0.45),
        ("45 cm", 0.45),
        ("60ft", 18.288),
        ("14 in", 0.3556),
        ("12ft 6in", 3.81),
        ("12' 6\"", 3.81),
        ("12 FT 6 IN", 3.81),
        ("-2ft 6in", -0.762),
        ("1.5e1 m", 15.0),
    ] {
        let got = units::parse(text, Kind::Length).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(close(got, want), "{text}: {got}, want {want}");
    }
}

#[test]
fn masses_forces_and_angles() {
    let cases = [
        ("850 kg", Kind::Mass, 850.0),
        ("1.2 t", Kind::Mass, 1200.0),
        ("100 lb", Kind::Mass, 45.359237),
        ("32 kN", Kind::Force, 32.0),
        ("500 N", Kind::Force, 0.5),
        (
            "7200 lbf",
            Kind::Force,
            7200.0 * 0.45359237 * 9.80665 / 1000.0,
        ),
        ("1 tf", Kind::Force, 9.80665),
        ("35 deg", Kind::Angle, 35.0),
        ("100%", Kind::Angle, 45.0),
        ("0%", Kind::Angle, 0.0),
    ];
    for (text, kind, want) in cases {
        let got = units::parse(text, kind).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(close(got, want), "{text}: {got}, want {want}");
    }
    let rad = units::parse("1 rad", Kind::Angle).unwrap();
    assert!(close(rad, 57.29577951308232));
}

#[test]
fn refusals_say_what_was_wanted() {
    for (text, kind) in [
        ("", Kind::Length),
        ("tall", Kind::Length),
        ("12 kg", Kind::Length),
        ("12ft 6", Kind::Length),
        ("12ft -6in", Kind::Length),
        ("ft in", Kind::Length),
        ("inft", Kind::Length),
        ("1e400", Kind::Mass),
        ("3 kN", Kind::Mass),
        ("40 lb", Kind::Force),
        ("50%", Kind::Force),
        ("--3", Kind::Angle),
    ] {
        let err = units::parse(text, kind).expect_err(text);
        match &err {
            Error::Unit { text: t, kind: k } => assert_eq!((t.as_str(), *k), (text, kind)),
            other => panic!("{other:?}"),
        }
        assert!(err.to_string().contains("is not a"), "{err}");
    }
}

#[test]
fn writing_quantities() {
    assert_eq!(units::metres(18.284), "18.28 m");
    assert_eq!(units::metres(-0.001), "0.00 m");
    assert_eq!(units::millimetres(0.0456), "46 mm");
    assert_eq!(units::kilograms(849.6), "850 kg");
    assert_eq!(units::kilonewtons(-0.04), "0.0 kN");
    assert_eq!(units::degrees(70.04), "70.0 deg");
    assert!(close(units::weight(1000.0), 9.80665));
}

#[test]
fn errors_name_the_kind() {
    let err = units::parse("tall", Kind::Length).unwrap_err();
    assert_eq!(err.to_string(), "\"tall\" is not a length");
    assert_eq!(Kind::Force.to_string(), "force");
    assert_eq!(Kind::Mass.to_string(), "mass");
    assert_eq!(Kind::Angle.to_string(), "angle");
}

#[test]
fn converting() {
    let (v, k) = units::convert("60ft", "m").unwrap();
    assert!(close(v, 18.288) && k == Kind::Length);
    let (v, _) = units::convert("2 t", "lb").unwrap();
    assert!(close(v, 2000.0 / 0.45359237));
    let (v, k) = units::convert("32 kN", "lbf").unwrap();
    assert!(close(v, 32.0 / (0.45359237 * 9.80665 / 1000.0)) && k == Kind::Force);
    let (v, _) = units::convert("100%", "deg").unwrap();
    assert!(close(v, 45.0));
    // a bare number has no kind to go by, and units must be of one kind
    assert!(units::convert("60", "m").is_err());
    assert!(units::convert("60ft", "kg").is_err());
    assert!(units::convert("60ft", "").is_err());
    assert_eq!(units::kind_of("3 kN"), Some(Kind::Force));
    assert_eq!(units::kind_of("tall"), None);
}

#[test]
fn heights_from_shadows() {
    assert!(close(units::from_shadows(15.0, 1.0, 0.75).unwrap(), 20.0));
    assert!(units::from_shadows(15.0, 1.0, 0.0).is_none());
    assert!(units::from_shadows(-15.0, 1.0, 0.5).is_none());
}
