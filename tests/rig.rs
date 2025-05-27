use notchwright::friction::{Device, Redirect, ALUMINIUM};
use notchwright::knots::{self, Rigged};
use notchwright::rig::Setup;
use notchwright::{rope, shock};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn setup() -> Setup {
    Setup {
        rigged: Rigged {
            rope: rope::lookup("db16").unwrap(),
            ends: vec![knots::lookup("running bowline").unwrap()],
            pin_ratio: Some(10.0),
        },
        length: 30.0,
        redirect: Redirect::Block { efficiency: 0.9 },
        device: Device {
            wraps: 3.0,
            friction: ALUMINIUM,
        },
        load_angle: 0.0,
        fall_angle: 0.0,
        factor: rope::DYNAMIC,
        hand: 0.3,
        let_run: false,
        condition: 1.0,
        block_wll: None,
        device_wll: None,
    }
}

#[test]
fn a_piece_the_rig_can_take() {
    let s = setup();
    // 57 kN at 60% for the running bowline, over ten
    assert!(close(s.limit().unwrap(), 3.42, 1e-12));
    let c = s.check(50.0, 0.3).unwrap();
    assert!(c.ok(), "{:?}", c.problems);
    // the rigging point carries the load leg and the fall leg, a little less
    assert!(close(c.tensions.fall, c.catch.peak * 0.9, 1e-12));
    assert!(close(c.point.force, c.catch.peak * 1.9, 1e-12));
}

#[test]
fn a_piece_too_heavy() {
    let s = setup();
    let c = s.check(250.0, 1.5).unwrap();
    assert!(!c.ok());
    assert!(
        c.problems[0].contains("over the 3.4 kN it may carry"),
        "{:?}",
        c.problems
    );
    assert!(
        c.problems[0].contains("running bowline"),
        "{:?}",
        c.problems
    );
}

#[test]
fn not_enough_wraps() {
    let mut s = setup();
    s.device.wraps = 1.0;
    let c = s.check(50.0, 0.3).unwrap();
    assert_eq!(c.problems.len(), 1);
    assert!(
        c.problems[0].contains("take another wrap"),
        "{:?}",
        c.problems
    );
}

#[test]
fn how_heavy_and_how_far() {
    let s = setup();
    let m = s.heaviest(1.0).unwrap();
    let c = s.check(m, 1.0).unwrap();
    assert!(close(c.catch.peak, s.limit().unwrap(), 1e-9));
    // the longest drop for that piece is the drop it was found at
    let d = s.longest_drop(m).unwrap().unwrap();
    assert!(close(d, 1.0, 1e-6), "{d}");
    // a lighter piece may fall further
    assert!(s.longest_drop(m / 2.0).unwrap().unwrap() > 1.0);
    // a piece pulling more than the limit on a tight line may not be dropped at all
    let too_heavy = 3.42 / 2.0 / notchwright::units::weight(1.0) * 1.01;
    assert_eq!(s.longest_drop(too_heavy).unwrap(), None);
    // tied above the block the drop is twice as far up and the slack
    assert!(close(shock::drop(0.5, 0.0), 1.0, 1e-12));
}

#[test]
fn rigs_that_cannot_be_checked() {
    let mut s = setup();
    s.factor = 0.5;
    let err = s.check(50.0, 0.3).unwrap_err();
    assert!(err.to_string().starts_with("rig: "), "{err}");
    let mut s = setup();
    s.rigged.pin_ratio = Some(0.5);
    assert!(s.check(50.0, 0.3).is_err());
    assert!(setup().check(0.0, 0.3).is_err());
}

#[test]
fn a_worn_rope_carries_less() {
    let mut s = setup();
    let new = s.limit().unwrap();
    s.condition = 0.8;
    assert!(close(s.limit().unwrap(), new * 0.8, 1e-12));
    for bad in [0.0, 1.2, f64::NAN] {
        s.condition = bad;
        assert!(s.limit().is_err(), "{bad}");
    }
}

#[test]
fn the_block_and_the_device_have_their_limits() {
    let mut s = setup();
    let c = s.check(50.0, 0.3).unwrap();
    assert!(c.ok());
    s.block_wll = Some(c.point.force * 0.9);
    s.device_wll = Some(c.tensions.fall * 0.9);
    let over = s.check(50.0, 0.3).unwrap();
    assert_eq!(over.problems.len(), 2, "{:?}", over.problems);
    assert!(over.problems[0].starts_with("the block takes"));
    assert!(over.problems[1].starts_with("the lowering device takes"));
    s.block_wll = Some(c.point.force * 1.1);
    s.device_wll = Some(c.tensions.fall * 1.1);
    assert!(s.check(50.0, 0.3).unwrap().ok());
}
