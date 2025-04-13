use notchwright::rope;
use notchwright::shock;
use notchwright::units::weight;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

#[test]
fn a_piece_let_go_on_a_tight_line_pulls_twice_its_weight() {
    let r = rope::lookup("db16").unwrap();
    let c = shock::catch(100.0, 0.0, r, 20.0).unwrap();
    assert!(close(c.factor, 2.0, 1e-12));
    assert!(close(c.peak, 2.0 * weight(100.0), 1e-12));
    assert_eq!(c.fall_factor, 0.0);
}

#[test]
fn the_shock_formula() {
    let r = rope::lookup("db16").unwrap();
    // 150 kg dropping 2 m onto 25 m of rope
    let c = shock::catch(150.0, 2.0, r, 25.0).unwrap();
    let w = weight(150.0);
    let k = 0.1 * 57.0 / 0.015 / 25.0;
    let want = w * (1.0 + (1.0 + 2.0 * k * 2.0 / w).sqrt());
    assert!(close(c.peak, want, 1e-12));
    assert!(close(c.stretch, want / k, 1e-12));
    assert!(close(c.fall_factor, 0.08, 1e-12));
    // the energy of the fall is all in the stretched rope, less the weight's own fall
    let stored = 0.5 * k * c.stretch * c.stretch;
    assert!(close(stored, w * (2.0 + c.stretch), 1e-9));
}

#[test]
fn what_softens_a_catch() {
    let poly = rope::lookup("db16").unwrap();
    let base = shock::catch(150.0, 2.0, poly, 25.0).unwrap().peak;
    // more rope in use, a smaller fall factor
    assert!(shock::catch(150.0, 2.0, poly, 50.0).unwrap().peak < base);
    // a shorter drop
    assert!(shock::catch(150.0, 1.0, poly, 25.0).unwrap().peak < base);
    // a stretchier rope: nylon catches gently, hmpe brutally
    let nylon = rope::lookup("ny16").unwrap();
    let hmpe = rope::lookup("hm12").unwrap();
    assert!(shock::catch(150.0, 2.0, nylon, 25.0).unwrap().peak < base);
    assert!(shock::catch(150.0, 2.0, hmpe, 25.0).unwrap().peak > 2.0 * base);
    // the same fall factor gives the same peak on any length
    let a = shock::catch(150.0, 1.0, poly, 10.0).unwrap().peak;
    let b = shock::catch(150.0, 3.0, poly, 30.0).unwrap().peak;
    assert!(close(a, b, 1e-12));
}

#[test]
fn drops_above_and_below_the_block() {
    assert_eq!(shock::drop(1.5, 0.3), 3.3);
    assert_eq!(shock::drop(-2.0, 0.3), 0.3);
    assert_eq!(shock::drop(0.0, -1.0), 0.0);
}

#[test]
fn the_heaviest_piece_for_a_limit() {
    let r = rope::lookup("db16").unwrap();
    let m = shock::heaviest(5.7, 1.0, r, 20.0).unwrap();
    let c = shock::catch(m, 1.0, r, 20.0).unwrap();
    assert!(close(c.peak, 5.7, 1e-9), "{m} kg peaks at {}", c.peak);
    // with no drop, half the limit's weight
    let still = shock::heaviest(5.7, 0.0, r, 20.0).unwrap();
    assert!(close(weight(still), 5.7 / 2.0, 1e-12));
    assert!(shock::heaviest(0.0, 1.0, r, 20.0).is_err());
}

#[test]
fn catches_that_cannot_be() {
    let r = rope::lookup("db16").unwrap();
    for (m, d, l) in [
        (0.0, 1.0, 10.0),
        (100.0, -1.0, 10.0),
        (100.0, 1.0, 0.0),
        (f64::NAN, 1.0, 10.0),
    ] {
        assert!(shock::catch(m, d, r, l).is_err(), "{m} {d} {l}");
    }
    let err = shock::catch(0.0, 1.0, r, 10.0).unwrap_err();
    assert!(err.to_string().starts_with("shock: "), "{err}");
}

#[test]
fn letting_it_run() {
    let r = rope::lookup("db16").unwrap();
    let held = shock::catch(150.0, 2.0, r, 25.0).unwrap();
    // a slip above the elastic peak never comes into it
    let tight = shock::let_run(150.0, 2.0, r, 25.0, held.peak + 1.0).unwrap();
    assert_eq!((tight.catch, tight.run), (held, 0.0));
    // a slip under it caps the peak and the line runs
    let run = shock::let_run(150.0, 2.0, r, 25.0, 6.0).unwrap();
    assert_eq!(run.catch.peak, 6.0);
    assert!(run.run > 0.0);
    // the energy balances: the fall and the run against the stretched rope and the slip
    let w = weight(150.0);
    let k = r.stiffness() / 25.0;
    let x = run.catch.stretch;
    let given = w * (2.0 + x + run.run);
    let taken = 0.5 * k * x * x + 6.0 * run.run;
    assert!(close(given, taken, 1e-9), "{given} {taken}");
    // a lower slip runs further
    assert!(shock::let_run(150.0, 2.0, r, 25.0, 4.0).unwrap().run > run.run);
    // a slip under the piece's weight cannot stop it
    let err = shock::let_run(150.0, 2.0, r, 25.0, 1.0).unwrap_err();
    assert!(err.to_string().contains("run away"), "{err}");
}
