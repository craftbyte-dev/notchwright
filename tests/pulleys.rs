use notchwright::pulleys::{self, End, Part, System};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn the_named_systems_count_their_legs() {
    for (name, ideal) in [
        ("1:1", 1.0),
        ("2:1", 2.0),
        ("3:1", 3.0),
        ("4:1", 4.0),
        ("5:1", 5.0),
        ("6:1", 6.0),
    ] {
        let s = System::parse(name).unwrap();
        assert_eq!(s.ideal(), ideal, "{name} {}", s.code());
    }
    // the hauler holding the rope tied to the load
    assert_eq!(System::parse("L").unwrap().ideal(), 1.0);
}

#[test]
fn friction_takes_its_share() {
    let z = System::parse("MFL").unwrap();
    assert_eq!(z.parts, vec![Part::Moving, Part::Fixed]);
    assert_eq!(z.end, End::Load);
    // a Z rig on sheaves of 90%: 1 + 0.9 + 0.81
    assert!(close(z.advantage(0.9).unwrap(), 2.71));
    // a two to one: the hauler's leg and the one after the moving sheave
    assert!(close(
        System::parse("2:1").unwrap().advantage(0.9).unwrap(),
        1.9
    ));
    // a fixed redirect costs a little and gains nothing
    assert!(close(
        System::parse("1:1").unwrap().advantage(0.9).unwrap(),
        0.9
    ));
    // carabiners as sheaves at 50% leave a Z rig at less than two
    assert!(z.advantage(0.5).unwrap() < 2.0);
}

#[test]
fn hauling_a_load() {
    let s = System::parse("5:1").unwrap();
    let pull = s.haul(4.0, 0.9).unwrap();
    assert!(close(pull * s.advantage(0.9).unwrap(), 4.0));
    assert!(pull > 4.0 / 5.0);
    assert!(s.haul(-1.0, 0.9).is_err());
    assert!(s.advantage(1.1).is_err() && s.advantage(0.0).is_err());
}

#[test]
fn systems_on_systems() {
    let z = System::parse("3:1").unwrap();
    assert!(close(pulleys::compound(&[&z, &z], 1.0).unwrap(), 9.0));
    assert!(close(
        pulleys::compound(&[&z, &z], 0.9).unwrap(),
        2.71 * 2.71
    ));
    assert!(pulleys::compound(&[], 0.9).is_err());
}

#[test]
fn reading_and_writing_codes() {
    assert_eq!(System::parse(" m f m a ").unwrap().code(), "MFMA");
    assert_eq!(System::parse("4:1").unwrap().code(), "MFMA");
    for bad in ["", "MFX", "MFQ", "A", "7:1", "XL"] {
        let err = System::parse(bad).unwrap_err();
        assert!(err.to_string().starts_with("pulleys: "), "{bad}: {err}");
    }
}

#[test]
fn any_text_is_refused_without_a_panic() {
    for text in ["MFé", "é", "MF\u{2192}L", "\u{1F333}A", "ML\u{301}"] {
        assert!(System::parse(text).is_err(), "{text}");
    }
}
