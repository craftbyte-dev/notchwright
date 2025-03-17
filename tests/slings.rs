use notchwright::slings::{self, Hitch};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn colours() {
    assert_eq!(slings::lookup("Violet").unwrap().tonnes, 1.0);
    assert_eq!(slings::lookup("gray").unwrap().tonnes, 4.0);
    assert_eq!(slings::lookup("orange").unwrap().tonnes, 10.0);
    let err = slings::lookup("pink").unwrap_err();
    assert!(err.to_string().starts_with("sling: no sling"), "{err}");
    // each colour carries more than the one before
    assert!(slings::COLOURS
        .windows(2)
        .all(|w| w[1].tonnes > w[0].tonnes));
}

#[test]
fn hitches() {
    let green = slings::lookup("green").unwrap();
    assert_eq!(green.limit(Hitch::Vertical).unwrap(), 2.0);
    assert!(close(
        green.limit(Hitch::Choker { angle: 150.0 }).unwrap(),
        1.6
    ));
    assert!(close(
        green.limit(Hitch::Choker { angle: 100.0 }).unwrap(),
        1.4
    ));
    assert!(close(
        green.limit(Hitch::Choker { angle: 70.0 }).unwrap(),
        1.2
    ));
    assert!(close(
        green.limit(Hitch::Choker { angle: 30.0 }).unwrap(),
        1.0
    ));
    // a basket with upright legs takes twice, at 45 degrees 1.41 times
    assert!(close(
        green.limit(Hitch::Basket { angle: 0.0 }).unwrap(),
        4.0
    ));
    assert!(close(
        green.limit(Hitch::Basket { angle: 45.0 }).unwrap(),
        2.0 * 2f64.sqrt()
    ));
    assert!(green.limit(Hitch::Basket { angle: 65.0 }).is_err());
    assert!(green.limit(Hitch::Choker { angle: -5.0 }).is_err());
}

#[test]
fn bridles() {
    assert!(close(slings::bridle_leg(2.0, 0.0).unwrap(), 1.0));
    assert!(close(slings::bridle_leg(2.0, 60.0).unwrap(), 2.0));
    assert!(slings::bridle_leg(2.0, 90.0).is_err());
}

#[test]
fn the_lightest_sling() {
    // a 1.5 t log choked: violet takes 0.8, green 1.6
    let s = slings::lightest(1.5, Hitch::Choker { angle: 130.0 })
        .unwrap()
        .unwrap();
    assert_eq!(s.colour, "green");
    // in a basket a violet does
    let b = slings::lightest(1.5, Hitch::Basket { angle: 10.0 })
        .unwrap()
        .unwrap();
    assert_eq!(b.colour, "violet");
    // choked, the orange takes eight tonnes, and past that nothing will
    assert!(slings::lightest(9.0, Hitch::Choker { angle: 130.0 })
        .unwrap()
        .is_none());
}
