use notchwright::friction::{self, Device, Redirect, ALUMINIUM, BARK};
use std::f64::consts::PI;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn the_capstan_equation() {
    assert_eq!(friction::capstan(0.3, 0.0).unwrap(), 1.0);
    assert!(close(
        friction::capstan(0.25, PI).unwrap(),
        (0.25 * PI).exp()
    ));
    // three wraps on aluminium hold over a hundred times the tail
    let d = Device {
        wraps: 3.0,
        friction: ALUMINIUM,
    };
    assert!(close(d.ratio().unwrap(), (0.25 * 6.0 * PI).exp()));
    assert!(d.ratio().unwrap() > 100.0);
    for (mu, wrap) in [
        (-0.1, 1.0),
        (2.0, 1.0),
        (0.3, -1.0),
        (0.3, f64::NAN),
        (0.3, 1000.0),
    ] {
        assert!(friction::capstan(mu, wrap).is_err(), "{mu} {wrap}");
    }
}

#[test]
fn a_block_and_a_crotch() {
    let block = Redirect::Block { efficiency: 0.9 };
    assert!(close(block.ratio().unwrap(), 1.0 / 0.9));
    let crotch = Redirect::Crotch {
        friction: BARK,
        angle: 180.0,
    };
    assert!(close(crotch.ratio().unwrap(), (0.4 * PI).exp()));
    // a crotch holds back more than a block
    assert!(crotch.ratio().unwrap() > block.ratio().unwrap());
    assert!(Redirect::Block { efficiency: 1.2 }.ratio().is_err());
    assert!(Redirect::Block { efficiency: 0.0 }.ratio().is_err());
}

#[test]
fn what_the_ground_worker_holds() {
    let t = friction::tensions(
        8.0,
        Redirect::Block { efficiency: 0.9 },
        Device {
            wraps: 2.0,
            friction: ALUMINIUM,
        },
    )
    .unwrap();
    assert!(close(t.fall, 7.2));
    assert!(close(t.hold, 7.2 / (0.25 * 4.0 * PI).exp()));
    assert!(t.hold < 0.4, "{}", t.hold);
    assert!(friction::tensions(
        -1.0,
        Redirect::Block { efficiency: 0.9 },
        Device {
            wraps: 1.0,
            friction: 0.25
        }
    )
    .is_err());
}

#[test]
fn how_many_wraps() {
    let block = Redirect::Block { efficiency: 0.9 };
    // 8 kN through a block down to a quarter of a kN in a hand
    assert_eq!(
        friction::wraps_needed(8.0, 0.25, block, ALUMINIUM).unwrap(),
        Some(3)
    );
    // the friction of a crotch saves a wrap
    let crotch = Redirect::Crotch {
        friction: BARK,
        angle: 180.0,
    };
    assert_eq!(
        friction::wraps_needed(8.0, 0.25, crotch, ALUMINIUM).unwrap(),
        Some(2)
    );
    // a load already light enough needs none
    assert_eq!(
        friction::wraps_needed(0.2, 0.25, block, ALUMINIUM).unwrap(),
        Some(0)
    );
    // with no friction at all, no wraps will do
    assert_eq!(friction::wraps_needed(8.0, 0.25, block, 0.0).unwrap(), None);
    assert!(friction::wraps_needed(8.0, 0.0, block, ALUMINIUM).is_err());
}
