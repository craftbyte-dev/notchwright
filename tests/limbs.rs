use notchwright::limbs::{self, Limb};
use notchwright::species::{self, Moisture};
use notchwright::volume;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-12)
}

fn limb(rise: f64) -> Limb {
    Limb {
        name: "the long one over the road".into(),
        height: 9.0,
        diameter: 0.3,
        length: 7.0,
        rise,
    }
}

#[test]
fn the_centre_of_a_frustum() {
    // a cylinder balances in its middle, a cone a quarter of the way from its base
    assert!(close(limbs::frustum_centre(0.3, 0.3, 2.0), 1.0, 1e-12));
    assert!(close(limbs::frustum_centre(0.3, 0.0, 2.0), 0.5, 1e-12));
    assert!(close(limbs::frustum_centre(0.0, 0.0, 2.0), 1.0, 1e-12));
}

#[test]
fn cutting_a_level_limb() {
    let oak = species::lookup("oak").unwrap();
    let ps = limb(0.0).cut(oak, Moisture::Green, 2.0).unwrap();
    // 7 m in pieces of 2 from the tip: 5 to 7, 3 to 5, 1 to 3, and 0 to 1 at the stem
    assert_eq!(ps.len(), 4);
    let reaches: Vec<f64> = ps.iter().map(|p| p.reach).collect();
    assert!(reaches.windows(2).all(|w| w[0] > w[1]), "{reaches:?}");
    // a level limb's pieces all hang at its height
    assert!(ps
        .iter()
        .all(|p| p.piece.from == 9.0 && p.piece.to == 9.0 && p.piece.centre == 9.0));
    // and add up to the whole cone
    let total: f64 = ps.iter().map(|p| p.piece.volume).sum();
    assert!(close(total, volume::frustum(0.0, 0.3, 7.0), 1e-12));
    assert!(close(
        ps.iter().map(|p| p.piece.mass).sum::<f64>(),
        total * 1070.0,
        1e-12
    ));
    // the tip piece is lightest, the piece at the stem heaviest for its length
    assert!(ps[0].piece.mass < ps[1].piece.mass);
    assert_eq!(ps[0].limb, "the long one over the road");
}

#[test]
fn a_rising_limb() {
    let ash = species::lookup("ash").unwrap();
    let ps = limb(30.0).cut(ash, Moisture::Green, 3.5).unwrap();
    assert_eq!(ps.len(), 2);
    let tip = &ps[0].piece;
    assert!(close(tip.to, 9.0 + 7.0 * 0.5, 1e-12) && close(tip.from, 9.0 + 3.5 * 0.5, 1e-12));
    // its centre stands up the limb, and out from the stem at the cosine
    let along = 3.5 + limbs::frustum_centre(0.15, 0.0, 3.5);
    assert!(close(ps[0].reach, along * 30f64.to_radians().cos(), 1e-12));
    assert!(close(tip.centre, 9.0 + along * 0.5, 1e-12));
}

#[test]
fn limbs_that_cannot_be_cut() {
    let ash = species::lookup("ash").unwrap();
    for l in [
        Limb {
            diameter: 0.0,
            ..limb(0.0)
        },
        Limb {
            length: -1.0,
            ..limb(0.0)
        },
        Limb {
            rise: 95.0,
            ..limb(0.0)
        },
        Limb {
            height: 0.0,
            ..limb(0.0)
        },
    ] {
        assert!(l.cut(ash, Moisture::Green, 2.0).is_err(), "{l:?}");
    }
    let err = limb(0.0).cut(ash, Moisture::Green, 0.0).unwrap_err();
    assert!(err.to_string().starts_with("limb: the long one"), "{err}");
}

#[test]
fn a_stub_at_the_stem_goes_with_the_piece_before() {
    let ash = species::lookup("ash").unwrap();
    // 5 m in pieces of 1.2 would leave 0.2 m at the stem
    let l = Limb {
        length: 5.0,
        ..limb(0.0)
    };
    let ps = l.cut(ash, Moisture::Green, 1.2).unwrap();
    assert_eq!(ps.len(), 4);
    let inner = &ps[3];
    assert!(close(
        inner.piece.volume,
        volume::frustum(l.diameter_at(1.4), 0.3, 1.4),
        1e-12
    ));
    let total: f64 = ps.iter().map(|p| p.piece.volume).sum();
    assert!(close(total, volume::frustum(0.0, 0.3, 5.0), 1e-12));
}

#[test]
fn each_piece_knows_where_it_was_cut() {
    let ash = species::lookup("ash").unwrap();
    let ps = limb(0.0).cut(ash, Moisture::Green, 2.0).unwrap();
    let ends: Vec<(f64, f64)> = ps.iter().map(|p| (p.near, p.far)).collect();
    assert_eq!(ends, vec![(5.0, 7.0), (3.0, 5.0), (1.0, 3.0), (0.0, 1.0)]);
}
