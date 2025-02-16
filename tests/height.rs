use notchwright::height::{self, Sighting};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

fn level(distance: f64, top: f64, base: f64) -> Sighting {
    Sighting {
        distance,
        slope: 0.0,
        top,
        base,
    }
}

#[test]
fn on_level_ground() {
    // 20 m back, the top at 45 degrees and the base 5 degrees below the eye
    let s = level(20.0, 45.0, -5.0);
    let want = 20.0 * (1.0 + 5f64.to_radians().tan());
    assert!(close(s.height().unwrap(), want));
    // a percentage dial: 100% to the top and -8% to the base
    let pct = level(
        20.0,
        notchwright::units::parse("100%", notchwright::Kind::Angle).unwrap(),
        notchwright::units::parse("-8%", notchwright::Kind::Angle).unwrap(),
    );
    assert!(close(pct.height().unwrap(), 20.0 * 1.08));
}

#[test]
fn on_a_slope() {
    // 25 m measured up a 20 degree bank: 23.49 m across
    let s = Sighting {
        distance: 25.0,
        slope: 20.0,
        top: 40.0,
        base: 10.0,
    };
    let across = 25.0 * 20f64.to_radians().cos();
    assert!(close(s.horizontal(), across));
    let want = across * (40f64.to_radians().tan() - 10f64.to_radians().tan());
    assert!(close(s.height().unwrap(), want));
    // a tree above the eye still has both angles positive
    assert!(s.height().unwrap() > 0.0);
}

#[test]
fn a_leaning_stem() {
    let s = level(20.0, 45.0, -5.0);
    let upright = s.stem_length(0.0, true).unwrap();
    assert!(close(upright, s.height().unwrap()));
    // a tree of 10 m stem leaning 10 degrees towards us from 20 m: its top is 1.74 m
    // nearer and 9.85 m up, which reads as a top angle of atan(9.85 / 18.26)
    let lean: f64 = 10.0;
    let up = 10.0 * lean.to_radians().cos();
    let near = 20.0 - 10.0 * lean.to_radians().sin();
    let leaning = level(20.0, (up / near).atan().to_degrees(), 0.0);
    assert!(close(leaning.stem_length(lean, true).unwrap(), 10.0));
    // reading it as upright overstates the height
    assert!(leaning.height().unwrap() > up);
    // the same lean away from us
    let far = 20.0 + 10.0 * lean.to_radians().sin();
    let away = level(20.0, (up / far).atan().to_degrees(), 0.0);
    assert!(close(away.stem_length(lean, false).unwrap(), 10.0));
}

#[test]
fn sightings_that_cannot_be() {
    for s in [
        level(0.0, 40.0, -5.0),
        level(f64::INFINITY, 40.0, -5.0),
        level(20.0, 90.0, -5.0),
        level(20.0, 10.0, 10.0),
        level(20.0, -5.0, 10.0),
        Sighting {
            distance: 20.0,
            slope: -95.0,
            top: 30.0,
            base: 0.0,
        },
    ] {
        assert!(s.height().is_err(), "{s:?}");
    }
    let s = level(20.0, 45.0, -5.0);
    let err = s.stem_length(95.0, true).unwrap_err();
    assert!(err.to_string().contains("lean"), "{err}");
    // sighting along a stem leaning hard away from us
    assert!(level(5.0, 60.0, 0.0).stem_length(80.0, false).is_err());
}

#[test]
fn where_to_stand() {
    assert!(close(height::stand_back(18.0, 45.0), 18.0));
    assert!(close(height::stand_back(18.0, 30.0), 18.0 * 3f64.sqrt()));
}
