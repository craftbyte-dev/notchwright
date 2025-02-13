use notchwright::volume::{self, Measured};
use std::f64::consts::PI;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-12)
}

#[test]
fn a_cylinder_is_the_same_every_way() {
    let v = PI * 0.25 * 0.25 * 3.0;
    assert!(close(volume::huber(0.5, 3.0), v, 1e-12));
    assert!(close(volume::smalian(0.5, 0.5, 3.0), v, 1e-12));
    assert!(close(volume::newton(0.5, 0.5, 0.5, 3.0), v, 1e-12));
    assert!(close(volume::frustum(0.5, 0.5, 3.0), v, 1e-12));
}

#[test]
fn a_cone_frustum() {
    // 600 mm tapering to 300 mm over 4 m, measured 450 mm in the middle
    let exact = volume::frustum(0.3, 0.6, 4.0);
    assert!(close(exact, PI * 4.0 / 12.0 * (0.09 + 0.18 + 0.36), 1e-12));
    // Newton's is exact for a cone; Huber's is low and Smalian's high
    assert!(close(volume::newton(0.3, 0.45, 0.6, 4.0), exact, 1e-12));
    assert!(volume::huber(0.45, 4.0) < exact);
    assert!(volume::smalian(0.3, 0.6, 4.0) > exact);
    // and the error of Huber's is half that of Smalian's, the other way
    let h = exact - volume::huber(0.45, 4.0);
    let s = volume::smalian(0.3, 0.6, 4.0) - exact;
    assert!(close(s, 2.0 * h, 1e-9), "{h} {s}");
}

#[test]
fn the_best_formula_for_the_measurements() {
    let ends = Measured::Ends {
        small: 0.3,
        large: 0.6,
    };
    assert!(close(
        volume::log(ends, 4.0),
        volume::frustum(0.3, 0.6, 4.0),
        1e-12
    ));
    let middle = Measured::Middle { diameter: 0.45 };
    assert!(close(
        volume::log(middle, 4.0),
        volume::huber(0.45, 4.0),
        1e-12
    ));
    let all = Measured::EndsAndMiddle {
        small: 0.3,
        middle: 0.47,
        large: 0.6,
    };
    assert!(close(
        volume::log(all, 4.0),
        volume::newton(0.3, 0.47, 0.6, 4.0),
        1e-12
    ));
}

#[test]
fn girth_and_hollows() {
    // a tape reads 1.885 m round a 600 mm stem
    assert!(close(volume::diameter_from_girth(0.6 * PI), 0.6, 1e-12));
    let solid = volume::huber(0.6, 2.0);
    let rotten = volume::hollow(solid, 0.3, 2.0);
    // a cavity half the diameter takes a quarter of the wood
    assert!(close(rotten, solid * 0.75, 1e-12));
    assert_eq!(volume::hollow(solid, 0.8, 2.0), 0.0);
    assert_eq!(volume::area(0.0), 0.0);
}
