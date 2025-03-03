use notchwright::rope::{self, DYNAMIC, STATIC};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn looking_up_ropes() {
    let r = rope::lookup("DB16").unwrap();
    assert_eq!(r.name, "16 mm double braid polyester");
    assert_eq!(
        rope::lookup("16 mm double braid polyester").unwrap().id,
        "db16"
    );
    let err = rope::lookup("washing line").unwrap_err();
    assert!(err.to_string().starts_with("rope: no rope"), "{err}");
    assert!(err.to_string().contains("db12"), "{err}");
}

#[test]
fn the_catalogue_is_sound() {
    let mut ids = std::collections::HashSet::new();
    for r in rope::ALL {
        assert!(ids.insert(r.id), "{} twice", r.id);
        assert!(r.mbs > 0.0 && r.stretch > 0.0 && r.mass > 0.0, "{}", r.id);
        assert!(
            r.name.starts_with(&format!("{} mm", r.diameter)),
            "{}",
            r.name
        );
    }
    // within a kind, a thicker rope is stronger and heavier
    let braid: Vec<_> = rope::ALL
        .iter()
        .filter(|r| r.id.starts_with("db"))
        .collect();
    assert!(braid
        .windows(2)
        .all(|w| w[1].mbs > w[0].mbs && w[1].mass > w[0].mass));
}

#[test]
fn stiffness_and_stretch() {
    let poly = rope::lookup("db12").unwrap();
    // 3.2 kN stretches it a one and a half per cent
    assert!(close(poly.stiffness(), 3.2 / 0.015));
    // nylon of a like strength stretches four times as far, hmpe hardly at all
    let nylon = rope::lookup("ny13").unwrap();
    let hmpe = rope::lookup("hm12").unwrap();
    assert!(nylon.stiffness() < poly.stiffness() && hmpe.stiffness() > 10.0 * poly.stiffness());
}

#[test]
fn working_load_limits() {
    let r = rope::lookup("db16").unwrap();
    assert!(close(r.wll(STATIC, 1.0).unwrap(), 57.0 / 5.0));
    assert!(close(r.wll(DYNAMIC, 1.0).unwrap(), 5.7));
    // a rope worn to four fifths of its strength
    assert!(close(r.wll(DYNAMIC, 0.8).unwrap(), 4.56));
    for (f, c) in [(0.5, 1.0), (f64::NAN, 1.0), (5.0, 0.0), (5.0, 1.2)] {
        assert!(r.wll(f, c).is_err(), "{f} {c}");
    }
}

#[test]
fn the_lightest_rope_for_a_load() {
    // 4 kN caught after a fall wants 40 kN of rope: the lightest is the hmpe, though it is
    // too stiff to catch anything, which the shock load will show
    assert_eq!(rope::lightest_for(4.0, DYNAMIC).unwrap().id, "hm12");
    // past the hmpe's ten kN only the thickest braid will do, and past that nothing
    assert_eq!(rope::lightest_for(10.5, DYNAMIC).unwrap().id, "db22");
    assert!(rope::lightest_for(11.5, DYNAMIC).is_none());
    // a hundred kN at a factor of one is still within the hmpe
    assert_eq!(rope::lightest_for(100.0, 1.0).unwrap().id, "hm12");
}
