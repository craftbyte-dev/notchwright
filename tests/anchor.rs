use notchwright::anchor::{self, Leg};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

fn leg(tension: f64, angle: f64) -> Leg {
    Leg { tension, angle }
}

#[test]
fn two_legs_straight_down() {
    let r = anchor::resultant(&[leg(6.0, 0.0), leg(5.4, 0.0)]).unwrap();
    assert!(close(r.force, 11.4));
    assert!(close(r.angle, 0.0) && close(r.side, 0.0) && close(r.down, 11.4));
}

#[test]
fn legs_spread_apart() {
    // the piece swung out 30 degrees one way, the fall leg straight down the stem
    let r = anchor::resultant(&[leg(6.0, 30.0), leg(6.0, 0.0)]).unwrap();
    assert!(close(r.force, 6.0 * anchor::multiplier(30.0).unwrap()));
    // equal legs pull along the line half way between them
    assert!(close(r.angle, 15.0));
    assert!(close(r.side, 3.0));
    // legs opposite each other cancel
    let level = anchor::resultant(&[leg(4.0, 90.0), leg(4.0, -90.0)]).unwrap();
    assert!(level.force < 1e-9);
    // a single leg is itself
    let one = anchor::resultant(&[leg(3.0, -20.0)]).unwrap();
    assert!(close(one.force, 3.0) && close(one.angle, -20.0));
}

#[test]
fn the_riggers_multipliers() {
    assert!(close(anchor::multiplier(0.0).unwrap(), 2.0));
    assert!(close(anchor::multiplier(90.0).unwrap(), 2f64.sqrt()));
    assert!(close(anchor::multiplier(120.0).unwrap(), 1.0));
    assert!(anchor::multiplier(180.0).unwrap().abs() < 1e-12);
    assert!(anchor::multiplier(200.0).is_err());
}

#[test]
fn legs_that_cannot_be() {
    assert!(anchor::resultant(&[]).is_err());
    assert!(anchor::resultant(&[leg(-1.0, 0.0)]).is_err());
    assert!(anchor::resultant(&[leg(1.0, 270.0)]).is_err());
    let err = anchor::resultant(&[leg(f64::NAN, 0.0)]).unwrap_err();
    assert!(err.to_string().starts_with("rigging point: "), "{err}");
}
