use notchwright::knots::{self, Rigged};
use notchwright::rope;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn looking_up_knots() {
    assert_eq!(knots::lookup("Bowline").unwrap().efficiency, 0.6);
    assert_eq!(
        knots::lookup("figure-eight on a bight").unwrap().efficiency,
        0.8
    );
    let err = knots::lookup("granny").unwrap_err();
    assert!(err.to_string().starts_with("knot: no knot"), "{err}");
    // strongest first, every one weaker than a straight rope
    assert!(knots::ALL
        .windows(2)
        .all(|w| w[0].efficiency >= w[1].efficiency));
    assert!(knots::ALL
        .iter()
        .all(|k| k.efficiency > 0.0 && k.efficiency < 1.0));
}

#[test]
fn bending_over_a_pin() {
    assert!(close(knots::bend(1.0).unwrap(), 0.5));
    assert!(close(knots::bend(4.0).unwrap(), 0.75));
    assert!(close(knots::bend(16.0).unwrap(), 0.875));
    // a bigger pin always keeps more
    assert!(knots::bend(10.0).unwrap() > knots::bend(8.0).unwrap());
    assert!(knots::bend(0.5).is_err());
}

#[test]
fn a_rope_as_rigged() {
    let r = rope::lookup("db16").unwrap();
    let bowline = knots::lookup("bowline").unwrap();
    let splice = knots::lookup("eye splice").unwrap();
    let rigged = Rigged {
        rope: r,
        ends: vec![splice, bowline],
        pin_ratio: Some(10.0),
    };
    // the bowline at 60% is weaker than the bend over a ten to one block at 84%
    assert!(close(rigged.strength().unwrap(), 57.0 * 0.6));
    assert_eq!(rigged.weakest().unwrap(), "the bowline, keeping 60%");
    // spliced both ends, the block is the weakest place
    let spliced = Rigged {
        rope: r,
        ends: vec![splice, splice],
        pin_ratio: Some(4.0),
    };
    assert!(close(spliced.strength().unwrap(), 57.0 * 0.75));
    assert_eq!(
        spliced.weakest().unwrap(),
        "the bend over a pin, keeping 75%"
    );
    let bare = Rigged {
        rope: r,
        ends: vec![],
        pin_ratio: None,
    };
    assert!(close(bare.strength().unwrap(), 57.0));
    assert_eq!(bare.weakest().unwrap(), "the rope itself");
    let pinned = Rigged {
        ends: vec![],
        pin_ratio: Some(9.0),
        ..bare.clone()
    };
    assert_eq!(
        pinned.weakest().unwrap(),
        "the bend over a pin, keeping 83%"
    );
    let bad = Rigged {
        pin_ratio: Some(0.2),
        ..bare
    };
    assert!(bad.strength().is_err() && bad.weakest().is_err());
}
