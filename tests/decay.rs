use notchwright::decay::{self, Section};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12 * b.abs().max(1.0)
}

#[test]
fn shells_and_losses() {
    let s = Section::new(0.8, 0.4).unwrap();
    assert!(close(s.shell(), 0.2));
    assert!(close(s.t_over_r(), 0.5));
    // a cavity half the diameter takes an eighth of the strength
    assert!(close(s.loss(), 0.125));
    assert!(!s.likely_to_fail());
    let sound = Section::new(0.8, 0.0).unwrap();
    assert_eq!((sound.loss(), sound.t_over_r()), (0.0, 1.0));
}

#[test]
fn mattheck_s_line() {
    let at = decay::limit_cavity(0.8);
    assert!(close(at, 0.56));
    let s = Section::new(0.8, at).unwrap();
    assert!(close(s.t_over_r(), decay::MATTHECK));
    assert!(!s.likely_to_fail());
    assert!(Section::new(0.8, at + 0.01).unwrap().likely_to_fail());
    // at that line the stem has lost a third of its strength
    assert!(close(s.loss(), 0.343));
}

#[test]
fn a_hinge_in_the_rot() {
    // a 600 mm stem with a 150 mm notch and a 60 mm hinge: the hinge's back is 90 mm from
    // the centre, so a cavity wider than 180 mm reaches it
    let small = Section::new(0.6, 0.15).unwrap();
    assert!(!small.hinge_in_rot(0.15, 0.06));
    let big = Section::new(0.6, 0.2).unwrap();
    assert!(big.hinge_in_rot(0.15, 0.06));
}

#[test]
fn sections_that_cannot_be() {
    for (d, c) in [(0.0, 0.0), (0.5, 0.5), (0.5, -0.1), (0.5, f64::NAN)] {
        assert!(Section::new(d, c).is_err(), "{d} {c}");
    }
    let err = Section::new(0.5, 0.6).unwrap_err();
    assert!(err.to_string().starts_with("decay: "), "{err}");
}
