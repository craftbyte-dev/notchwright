use notchwright::notch::{Kind, Plan, Rules};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn an_open_face_notch() {
    let p = Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap();
    assert!(close(p.depth, 0.15));
    assert!(close(p.hinge, 0.06));
    assert!(close(p.back_cut, 0.39));
    // the back cut comes in level with the apex
    assert_eq!(p.step, 0.0);
    assert_eq!(p.closes_at(), 80.0);
    assert!(close(p.top_cut, 0.15 / 55f64.to_radians().cos()));
    assert!(close(p.bottom_cut, 0.15 / 25f64.to_radians().cos()));
    assert!(close(
        p.opening,
        0.15 * (55f64.to_radians().tan() + 25f64.to_radians().tan())
    ));
    // at a quarter of the diameter the apex is a chord of 0.866 of it
    assert!(close(p.hinge_length, 0.6 * 0.75f64.sqrt()));
    assert!(p.warnings().is_empty(), "{:?}", p.warnings());
}

#[test]
fn conventional_and_humboldt() {
    let c = Plan::new(Kind::Conventional, 0.5, Rules::default()).unwrap();
    assert_eq!((c.top, c.bottom, c.closes_at()), (45.0, 0.0, 45.0));
    assert!(close(c.step, 0.05));
    // a level cut is as long as the notch is deep
    assert!(close(c.bottom_cut, c.depth));
    let h = Plan::new(Kind::Humboldt, 0.5, Rules::default()).unwrap();
    assert!(close(h.top_cut, h.depth));
    assert!(close(h.opening, c.opening));
    // a closing angle of 45 is no fault in these notches
    assert!(c.warnings().is_empty() && h.warnings().is_empty());
}

#[test]
fn hinge_length_grows_with_the_depth() {
    let shallow = Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            depth: 0.2,
            ..Rules::default()
        },
    )
    .unwrap();
    let deep = Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            depth: 0.33,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(deep.hinge_length > shallow.hinge_length);
    // half way in, the hinge is the whole diameter
    let half = Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            depth: 0.5,
            hinge: 0.1,
            step: 0.1,
        },
    )
    .unwrap();
    assert!(close(half.hinge_length, 0.6));
}

#[test]
fn warnings_for_odd_notches() {
    let shallow = Plan::new(
        Kind::Conventional,
        0.6,
        Rules {
            depth: 0.1,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(shallow.warnings()[0].contains("shallow"));
    let deep = Plan::new(
        Kind::Conventional,
        0.6,
        Rules {
            depth: 0.4,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(deep.warnings()[0].contains("past a third"));
    let thin = Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            hinge: 0.03,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(thin.warnings()[0].contains("may break"));
    let fat = Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            hinge: 0.2,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(fat.warnings()[0].contains("hard to break"));
    let narrow = Plan::with_angles(Kind::OpenFace, 0.6, Rules::default(), 45.0, 15.0).unwrap();
    let w = narrow.warnings();
    assert_eq!(w.len(), 1);
    assert!(w[0].contains("closing at 60 degrees"), "{w:?}");
}

#[test]
fn plans_that_cannot_be_cut() {
    let r = Rules::default();
    assert!(Plan::new(Kind::OpenFace, 0.0, r).is_err());
    assert!(Plan::new(Kind::OpenFace, 0.6, Rules { depth: 1.2, ..r }).is_err());
    assert!(Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            depth: 0.6,
            hinge: 0.5,
            step: 0.1
        }
    )
    .is_err());
    assert!(Plan::new(
        Kind::OpenFace,
        0.6,
        Rules {
            hinge: f64::NAN,
            ..r
        }
    )
    .is_err());
    assert!(Plan::with_angles(Kind::OpenFace, 0.6, r, 90.0, 10.0).is_err());
    assert!(Plan::with_angles(Kind::OpenFace, 0.6, r, 0.0, 0.0).is_err());
    let err = Plan::new(Kind::OpenFace, -1.0, r).unwrap_err();
    assert!(err.to_string().starts_with("notch: "), "{err}");
}

#[test]
fn naming_the_kinds() {
    for (text, kind) in [
        ("open face", Kind::OpenFace),
        ("Open-Face", Kind::OpenFace),
        ("open", Kind::OpenFace),
        ("conventional", Kind::Conventional),
        ("HUMBOLDT", Kind::Humboldt),
    ] {
        assert_eq!(Kind::parse(text).unwrap(), kind);
    }
    assert!(Kind::parse("dutchman").is_err());
    for k in [Kind::OpenFace, Kind::Conventional, Kind::Humboldt] {
        assert_eq!(Kind::parse(k.name()).unwrap(), k);
    }
}

#[test]
fn the_back_cut_for_a_forward_lean() {
    use notchwright::notch::{self, BackCut};
    let p = Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap();
    let at = |deg: f64| 10.0 * deg.to_radians().tan();
    // the weight 10 m up, three degrees forward
    assert_eq!(notch::back_cut(&p, at(3.0), 10.0, false), BackCut::Straight);
    // past ten degrees, bore and leave a strap a tenth of the diameter
    assert_eq!(
        notch::back_cut(&p, at(12.0), 10.0, false),
        BackCut::BoreAndStrap { strap: 0.06 }
    );
    // wood that splits wants it from five degrees
    assert_eq!(notch::back_cut(&p, at(7.0), 10.0, false), BackCut::Straight);
    assert!(matches!(
        notch::back_cut(&p, at(7.0), 10.0, true),
        BackCut::BoreAndStrap { .. }
    ));
    // a back leaner never wants a strap
    assert_eq!(notch::back_cut(&p, -0.5, 10.0, true), BackCut::Straight);
}

#[test]
fn which_woods_split() {
    use notchwright::species;
    assert!(species::lookup("ash").unwrap().splits());
    assert!(species::lookup("eucalyptus").unwrap().splits());
    assert!(!species::lookup("scots pine").unwrap().splits());
    assert!(!species::lookup("willow").unwrap().splits());
}

#[test]
fn a_hinge_tapered_for_a_side_lean() {
    use notchwright::notch;
    let p = Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap();
    // no side lean, no taper
    assert_eq!(notch::tapered_hinge(&p, 0.0), (0.06, 0.06));
    // weight 60 mm off a 600 mm stem: a fifth thicker one side and thinner the other
    let (thick, thin) = notch::tapered_hinge(&p, -0.06);
    assert!(close(thick, 0.072) && close(thin, 0.048));
    // the taper stops at half as thick again
    let (thick, thin) = notch::tapered_hinge(&p, 1.0);
    assert!(close(thick, 0.09) && close(thin, 0.03));
    // the two sides together are the hinge's thickness twice over
    let (a, b) = notch::tapered_hinge(&p, 0.1);
    assert!(close(a + b, 0.12));
}
