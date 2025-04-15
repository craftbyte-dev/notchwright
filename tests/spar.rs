use notchwright::spar;
use notchwright::species;
use notchwright::stem::{Form, Profile};
use std::f64::consts::PI;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-12)
}

#[test]
fn stress_in_a_section() {
    // 2 kN m on a 200 mm section: 2 / (pi 0.2^3 / 32) kPa
    let s = spar::stress(0.2, 0.0, 2.0, 0.0);
    assert!(close(s, 2.0 / (PI * 0.008 / 32.0) / 1000.0, 1e-12));
    // a squeeze adds its own share
    let both = spar::stress(0.2, 0.0, 2.0, 10.0);
    assert!(close(both - s, 10.0 / (PI * 0.01) / 1000.0, 1e-9));
    // hollow to half its diameter a section loses a sixteenth of its bending strength
    assert!(close(
        spar::stress(0.2, 0.5, 2.0, 0.0),
        s / (1.0 - 0.0625),
        1e-12
    ));
    assert!(spar::stress(0.2, 1.0, 2.0, 0.0).is_infinite());
}

#[test]
fn a_parallel_stem_is_worst_at_the_ground() {
    // a stem of even diameter up to the point bends most where the lever is longest
    let stem = Profile::measured(&[(0.0, 0.4), (12.0, 0.4)], 15.0).unwrap();
    let oak = species::lookup("oak").unwrap();
    let s = spar::check(&stem, oak, 10.0, 3.0, 0.0, 0.0, spar::FACTOR).unwrap();
    assert_eq!(s.height, 0.0);
    assert!(close(s.stress, spar::stress(0.4, 0.0, 30.0, 0.0), 1e-12));
    assert!(close(s.allowed, 59.0 / 3.0, 1e-12));
}

#[test]
fn a_slender_top_is_worst_high_up() {
    // a cone tapering hard to its top: the lever shortens slower than the section thins
    let stem = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    let ash = species::lookup("ash").unwrap();
    let s = spar::check(&stem, ash, 16.0, 5.0, 0.0, 0.0, spar::FACTOR).unwrap();
    // the stress (16 - z) / (20 - z)^3 is greatest six metres below the top, at 14 m
    assert!((s.height - 14.0).abs() < 0.1, "{}", s.height);
    // a pull that overloads it, and a lighter one that does not
    assert!(s.ratio() > 1.0, "{}", s.ratio());
    let light = spar::check(&stem, ash, 16.0, 2.0, 0.0, 0.0, spar::FACTOR).unwrap();
    assert!(
        light.ratio() < 1.0 && light.ratio() < s.ratio(),
        "{}",
        light.ratio()
    );
    // rigging lower on the same stem is easier on it
    let lower = spar::check(&stem, ash, 10.0, 5.0, 0.0, 0.0, spar::FACTOR).unwrap();
    assert!(lower.ratio() < s.ratio());
}

#[test]
fn rot_weakens_a_spar() {
    let stem = Profile::taper(0.6, 22.0, Form::Paraboloid).unwrap();
    let beech = species::lookup("beech").unwrap();
    let sound = spar::check(&stem, beech, 14.0, 2.0, 5.0, 0.0, spar::FACTOR).unwrap();
    let rotten = spar::check(&stem, beech, 14.0, 2.0, 5.0, 0.7, spar::FACTOR).unwrap();
    assert!(rotten.ratio() > sound.ratio() * 1.3);
}

#[test]
fn spars_that_cannot_be_checked() {
    let stem = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    let ash = species::lookup("ash").unwrap();
    for (point, hollow, factor) in [
        (0.0, 0.0, 3.0),
        (25.0, 0.0, 3.0),
        (10.0, 1.0, 3.0),
        (10.0, 0.0, 0.5),
    ] {
        assert!(spar::check(&stem, ash, point, 1.0, 0.0, hollow, factor).is_err());
    }
    let err = spar::check(&stem, ash, 30.0, 1.0, 0.0, 0.0, 3.0).unwrap_err();
    assert!(err.to_string().starts_with("spar: "), "{err}");
}
