use notchwright::stem::{Form, Profile, BREAST_HEIGHT};
use notchwright::volume;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-12)
}

#[test]
fn a_cone_tapers_straight() {
    let p = Profile::taper(0.6, 21.3, Form::Cone).unwrap();
    assert!(close(p.diameter(BREAST_HEIGHT), 0.6, 1e-12));
    // half way from breast height to the top it is half as thick
    assert!(close(p.diameter(11.3), 0.3, 1e-12));
    assert_eq!(p.diameter(21.3), 0.0);
    assert_eq!(p.diameter(30.0), 0.0);
    // a cone's volume is a third of its base area times its height
    let base = p.diameter(0.0);
    assert!(close(p.total(), volume::area(base) * 21.3 / 3.0, 1e-9));
    // and its centre of gravity a quarter of the way up
    assert!(close(p.centre(0.0, 21.3), 21.3 / 4.0, 1e-6));
}

#[test]
fn shapes_from_full_to_hollow_sided() {
    let cone = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    let para = Profile::taper(0.5, 20.0, Form::Paraboloid).unwrap();
    let neil = Profile::taper(0.5, 20.0, Form::Neiloid).unwrap();
    // the same at breast height, fuller or thinner above it
    for p in [&cone, &para, &neil] {
        assert!(close(p.diameter(BREAST_HEIGHT), 0.5, 1e-12));
    }
    assert!(para.diameter(12.0) > cone.diameter(12.0));
    assert!(neil.diameter(12.0) < cone.diameter(12.0));
    assert!(para.total() > cone.total() && cone.total() > neil.total());
    // an exponent of one is a cone
    let one = Profile::taper(0.5, 20.0, Form::Exponent(1.0)).unwrap();
    assert!(close(one.total(), cone.total(), 1e-12));
    // a paraboloid holds half its base cylinder: Simpson's rule has it nearly exactly
    let base = para.diameter(0.0);
    assert!(close(para.total(), volume::area(base) * 20.0 / 2.0, 1e-3));
}

#[test]
fn a_measured_stem() {
    let p = Profile::measured(&[(6.0, 0.4), (1.3, 0.55), (12.0, 0.25)], 18.0).unwrap();
    assert_eq!(p.diameter(0.0), 0.55);
    assert!(close(p.diameter(3.65), 0.475, 1e-12));
    assert!(close(p.diameter(15.0), 0.125, 1e-12));
    // between two measurements the piece is a frustum
    let piece = p.volume(6.0, 12.0);
    assert!(close(piece, volume::frustum(0.25, 0.4, 6.0), 1e-9));
    // the pieces add up to the stem
    let sum = p.volume(0.0, 6.0) + p.volume(6.0, 12.0) + p.volume(12.0, 18.0);
    assert!(close(sum, p.total(), 1e-9));
    // and the centre of a piece lies below its middle, where it is thicker
    let c = p.centre(6.0, 12.0);
    assert!(c > 6.0 && c < 9.0, "{c}");
    assert_eq!(p.volume(12.0, 6.0), 0.0);
    assert_eq!(p.centre(20.0, 25.0), 22.5);
}

#[test]
fn stems_that_cannot_be() {
    assert!(Profile::taper(0.0, 20.0, Form::Cone).is_err());
    assert!(Profile::taper(0.5, 1.0, Form::Cone).is_err());
    assert!(Profile::taper(0.5, 20.0, Form::Exponent(0.0)).is_err());
    assert!(Profile::taper(0.5, 20.0, Form::Exponent(f64::NAN)).is_err());
    assert!(Profile::measured(&[], 10.0).is_err());
    assert!(Profile::measured(&[(2.0, 0.3), (2.0, 0.2)], 10.0).is_err());
    assert!(Profile::measured(&[(12.0, 0.3)], 10.0).is_err());
    let err = Profile::measured(&[(2.0, -0.3)], 10.0).unwrap_err();
    assert!(err.to_string().contains("-0.3"), "{err}");
}

#[test]
fn errors_say_which_part_failed() {
    use notchwright::Error;
    let err = Profile::taper(0.0, 20.0, Form::Cone).unwrap_err();
    assert!(matches!(err, Error::Stem(_)));
    assert!(err.to_string().starts_with("stem: "), "{err}");
    let cut = notchwright::pieces::cut(
        &Profile::taper(0.5, 20.0, Form::Cone).unwrap(),
        notchwright::species::lookup("ash").unwrap(),
        notchwright::species::Moisture::Green,
        &[],
    )
    .unwrap_err();
    assert!(matches!(cut, Error::Cut(_)) && cut.to_string().starts_with("cutting: "));
    let sight = notchwright::height::Sighting {
        distance: 0.0,
        slope: 0.0,
        top: 10.0,
        base: 0.0,
    }
    .height()
    .unwrap_err();
    assert!(matches!(sight, Error::Sighting(_)) && sight.to_string().starts_with("sighting: "));
}
