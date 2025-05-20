use notchwright::pieces;
use notchwright::species::{self, Moisture};
use notchwright::stem::{Form, Profile};
use notchwright::volume;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-12)
}

fn ash() -> &'static species::Species {
    species::lookup("ash").unwrap()
}

#[test]
fn cutting_a_measured_stem() {
    let stem = Profile::measured(&[(1.3, 0.6), (8.0, 0.4), (14.0, 0.2)], 18.0).unwrap();
    let ps = pieces::cut(&stem, ash(), Moisture::Green, &[8.0, 14.0, 2.0]).unwrap();
    // the top comes down first
    assert_eq!(ps.len(), 3);
    assert_eq!((ps[0].from, ps[0].to), (14.0, 18.0));
    assert_eq!((ps[2].from, ps[2].to), (2.0, 8.0));
    let mid = &ps[1];
    assert!(close(mid.volume, volume::frustum(0.2, 0.4, 6.0), 1e-9));
    assert!(close(mid.mass, mid.volume * 860.0, 1e-12));
    assert_eq!((mid.butt, mid.tip), (0.4, 0.2));
    assert_eq!(mid.length(), 6.0);
    // a piece balances nearer its thicker butt
    assert!(mid.balance() < 3.0 && mid.balance() > 0.0);
    assert!(close(
        pieces::total(&ps),
        stem.volume(2.0, 18.0) * 860.0,
        1e-9
    ));
    assert_eq!(pieces::heaviest(&ps).unwrap().from, 2.0);
}

#[test]
fn seasoned_wood_weighs_less() {
    let stem = Profile::taper(0.5, 20.0, Form::Paraboloid).unwrap();
    let green = pieces::piece(&stem, ash(), Moisture::Green, 4.0, 8.0);
    let dry = pieces::piece(&stem, ash(), Moisture::Seasoned, 4.0, 8.0);
    assert_eq!(green.volume, dry.volume);
    assert!(close(green.mass / dry.mass, 860.0 / 710.0, 1e-12));
}

#[test]
fn even_lengths_down_to_a_height() {
    let stem = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    let ps = pieces::even(&stem, ash(), Moisture::Green, 3.0, 5.0).unwrap();
    // 20 to 17, 17 to 14, 14 to 11, 11 to 8, 8 to 5
    let spans: Vec<_> = ps.iter().map(|p| (p.from, p.to)).collect();
    assert_eq!(
        spans,
        vec![
            (17.0, 20.0),
            (14.0, 17.0),
            (11.0, 14.0),
            (8.0, 11.0),
            (5.0, 8.0)
        ]
    );
    // pieces of the same length grow heavier down the stem
    assert!(ps.windows(2).all(|w| w[1].mass > w[0].mass));
    // a length that does not go evenly leaves a short last piece
    let odd = pieces::even(&stem, ash(), Moisture::Green, 4.0, 5.0).unwrap();
    let last = odd.last().unwrap();
    assert_eq!((last.from, last.to), (5.0, 8.0));
    assert!(close(
        pieces::total(&odd),
        stem.volume(5.0, 20.0) * 860.0,
        1e-9
    ));
}

#[test]
fn cuts_that_cannot_be_made() {
    let stem = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    for hs in [vec![], vec![25.0], vec![-1.0], vec![5.0, 5.0], vec![20.0]] {
        assert!(
            pieces::cut(&stem, ash(), Moisture::Green, &hs).is_err(),
            "{hs:?}"
        );
    }
    assert!(pieces::even(&stem, ash(), Moisture::Green, 0.0, 5.0).is_err());
    let err = pieces::cut(&stem, ash(), Moisture::Green, &[21.0]).unwrap_err();
    assert!(err.to_string().contains("21 m"), "{err}");
    assert!(pieces::heaviest(&[]).is_none());
}

#[test]
fn a_short_last_piece_goes_with_the_one_above() {
    let stem = Profile::taper(0.5, 20.0, Form::Cone).unwrap();
    // 20 m down to 5 m in pieces of 3.5: 16.5, 13, 9.5, 6, then a metre would be left
    let ps = pieces::even(&stem, ash(), Moisture::Green, 3.5, 5.0).unwrap();
    let spans: Vec<_> = ps.iter().map(|p| (p.from, p.to)).collect();
    assert_eq!(spans.last(), Some(&(5.0, 9.5)), "{spans:?}");
    assert_eq!(ps.len(), 4);
    // two metres left of four is half, and is kept as its own piece
    let half = pieces::even(&stem, ash(), Moisture::Green, 4.0, 2.0).unwrap();
    assert_eq!(half.last().map(|p| (p.from, p.to)), Some((2.0, 4.0)));
}
