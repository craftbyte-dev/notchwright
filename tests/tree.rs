use notchwright::species;
use notchwright::stem::{Form, Profile};
use notchwright::tree::{self, Tree};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn beech() -> Tree {
    let stem = Profile::taper(0.6, 22.0, Form::Paraboloid).unwrap();
    Tree::new(species::lookup("beech").unwrap(), stem)
}

#[test]
fn an_upright_tree_balances_over_its_stump() {
    let t = beech();
    assert!(close(t.crown, 2.0 / 3.0, 1e-12));
    assert!(close(t.mass(), t.stem_mass() * 5.0 / 3.0, 1e-12));
    let b = t.balance(90.0).unwrap();
    assert!(close(b.forward, 0.0, 1e-12) && close(b.side, 0.0, 1e-12));
    // the crown pulls the centre of gravity above the stem's own
    let stem_only = t.stem.centre(0.0, 22.0);
    assert!(b.height > stem_only, "{} {stem_only}", b.height);
    assert!(close(b.mass, t.mass(), 1e-12));
}

#[test]
fn lean_carries_the_weight_over() {
    let mut t = beech();
    t.lean = 5.0;
    t.lean_bearing = 180.0;
    let h = t.balance(180.0).unwrap().height;
    // felled the way it leans, the weight is forward of the stump
    let along = t.balance(180.0).unwrap();
    assert!(close(along.forward, h * 5f64.to_radians().tan(), 1e-9));
    assert!(close(along.side, 0.0, 1e-9));
    // felled against its lean it is a back leaner
    let against = t.balance(0.0).unwrap();
    assert!(close(against.forward, -along.forward, 1e-9));
    // felled across it the lean is all to one side: due west of a southward lean, the
    // lean is to the left looking west
    let across = t.balance(270.0).unwrap();
    assert!(close(across.forward, 0.0, 1e-9));
    assert!(close(across.side, -along.forward, 1e-9), "{across:?}");
}

#[test]
fn a_heavy_sided_crown() {
    let mut t = beech();
    t.crown_offset = 2.0;
    t.crown_bearing = 90.0;
    let b = t.balance(90.0).unwrap();
    let crown_share = t.crown_mass() / t.mass();
    assert!(close(b.forward, 2.0 * crown_share, 1e-9));
    // a conifer of the same stem has less crown to throw its weight about
    let mut pine = Tree::new(species::lookup("scots pine").unwrap(), t.stem.clone());
    pine.crown_offset = 2.0;
    pine.crown_bearing = 90.0;
    assert!(pine.balance(90.0).unwrap().forward < b.forward);
}

#[test]
fn splitting_lean_along_a_fall_line() {
    let (f, s) = tree::components(4.0, 0.0, 0.0);
    assert!(close(f, 4.0, 1e-12) && close(s, 0.0, 1e-12));
    let (f, s) = tree::components(4.0, 90.0, 0.0);
    assert!(close(f, 0.0, 1e-9) && close(s, 4.0, 1e-9));
    let (f, s) = tree::components(4.0, 180.0, 0.0);
    assert!(close(f, -4.0, 1e-9) && close(s, 0.0, 1e-9));
    // at 45 degrees off, the reach splits evenly
    let (f, s) = tree::components(10.0, 45.0, 0.0);
    assert!(close(f, s, 1e-12));
    let reach = (f.to_radians().tan().powi(2) + s.to_radians().tan().powi(2)).sqrt();
    assert!(close(reach, 10f64.to_radians().tan(), 1e-12));
    // bearings wrap round the compass
    let (f, _) = tree::components(4.0, 350.0, 10.0);
    assert!(close(f, tree::components(4.0, 0.0, 20.0).0, 1e-12));
}

#[test]
fn lean_from_a_plumb_line() {
    assert!(close(
        tree::lean_from_plumb(1.0, 10.0).unwrap(),
        5.710593137499643,
        1e-12
    ));
    assert!(close(
        tree::lean_from_plumb(-1.0, 10.0).unwrap(),
        5.710593137499643,
        1e-12
    ));
    assert!(tree::lean_from_plumb(1.0, 0.0).is_err());
}

#[test]
fn trees_that_cannot_be_balanced() {
    let mut t = beech();
    t.crown_base = 30.0;
    assert!(t.balance(0.0).is_err());
    let mut t = beech();
    t.lean = 70.0;
    let err = t.balance(0.0).unwrap_err();
    assert!(err.to_string().starts_with("tree: "), "{err}");
    let mut t = beech();
    t.crown = -0.1;
    assert!(t.balance(0.0).is_err());
}
