use notchwright::notch::{Kind, Plan, Rules};
use notchwright::tree::Balance;
use notchwright::units::weight;
use notchwright::wedge;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn plan() -> Plan {
    Plan::new(Kind::OpenFace, 0.6, Rules::default()).unwrap()
}

fn leaning_back(by: f64) -> Balance {
    Balance {
        mass: 3000.0,
        height: 9.0,
        forward: -by,
        side: 0.0,
    }
}

#[test]
fn where_the_hinge_and_wedges_sit() {
    let p = plan();
    // 300 mm radius less a 150 mm notch and half a 60 mm hinge
    assert!(close(wedge::hinge_forward(&p), 0.12, 1e-12));
    // half the hinge and four fifths of a 390 mm back cut
    assert!(close(wedge::wedge_lever(&p), 0.03 + 0.312, 1e-12));
}

#[test]
fn a_back_leaner_needs_lifting() {
    let p = plan();
    let l = wedge::wedges(&leaning_back(0.3), &p, 0.03).unwrap();
    // the weight is 0.3 m behind the stem and the hinge 0.12 m in front of it
    assert!(close(l.behind, 0.42, 1e-12));
    let angle = (0.42f64 / 9.0).atan();
    assert!(close(l.angle, angle.to_degrees(), 1e-12));
    assert!(close(l.lift, 0.342 * angle.tan(), 1e-12));
    assert!(close(l.force, weight(3000.0) * 0.42 / 0.342, 1e-12));
    // 16 mm of lift is one 30 mm wedge
    assert_eq!(l.wedges, 1);
    // a hard back lean takes a stack of them
    let hard = wedge::wedges(&leaning_back(1.5), &p, 0.03).unwrap();
    assert!(hard.wedges >= 2 && hard.lift > l.lift && hard.force > l.force);
}

#[test]
fn a_tree_already_over_its_hinge() {
    let p = plan();
    let forward = Balance {
        forward: 0.5,
        ..leaning_back(0.0)
    };
    let l = wedge::wedges(&forward, &p, 0.03).unwrap();
    assert!(l.behind < 0.0);
    assert_eq!((l.lift, l.force, l.wedges), (0.0, 0.0, 0));
    // just upright, the weight is still behind a hinge cut in front of the centre
    let upright = wedge::wedges(&leaning_back(0.0), &p, 0.03).unwrap();
    assert!(upright.behind > 0.0 && upright.wedges == 1);
}

#[test]
fn a_lean_the_notch_cannot_take() {
    // a conventional notch closes at 45 degrees; a short heavy-topped stub leaning hard
    // back must turn further than that
    let p = Plan::new(Kind::Conventional, 0.6, Rules::default()).unwrap();
    let stub = Balance {
        mass: 500.0,
        height: 0.5,
        forward: -1.0,
        side: 0.0,
    };
    let err = wedge::wedges(&stub, &p, 0.03).unwrap_err();
    assert!(err.to_string().contains("past the 45"), "{err}");
    assert!(wedge::wedges(&leaning_back(0.3), &plan(), 0.0).is_err());
}

#[test]
fn pulling_from_in_front() {
    let p = plan();
    let b = leaning_back(0.3);
    // tied 8 m up to an anchor 30 m off
    let line = wedge::pull(&b, &p, 8.0, 30.0, 18.0, 1.0).unwrap();
    let angle = (8.0f64 / 30.0).atan();
    assert!(close(line.angle, angle.to_degrees(), 1e-12));
    assert!(close(
        line.tension,
        weight(3000.0) * 0.42 / (8.0 * angle.cos()),
        1e-12
    ));
    assert!(line.clear);
    // tying higher needs less pull; a margin of two doubles it
    let higher = wedge::pull(&b, &p, 12.0, 30.0, 18.0, 1.0).unwrap();
    assert!(higher.tension < line.tension);
    let safer = wedge::pull(&b, &p, 8.0, 30.0, 18.0, 2.0).unwrap();
    assert!(close(safer.tension, 2.0 * line.tension, 1e-12));
    // an anchor inside a tree length and a half is in the way of the fall
    assert!(!wedge::pull(&b, &p, 8.0, 20.0, 18.0, 1.0).unwrap().clear);
    for (at, d, m) in [(0.0, 30.0, 1.0), (8.0, 0.0, 1.0), (8.0, 30.0, 0.5)] {
        assert!(wedge::pull(&b, &p, at, d, 18.0, m).is_err());
    }
}
