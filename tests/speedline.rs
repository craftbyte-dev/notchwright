use notchwright::rope;
use notchwright::speedline::Line;
use notchwright::units::weight;

fn line(pretension: f64) -> Line {
    Line {
        rope: rope::lookup("db16").unwrap(),
        span: 30.0,
        fall: 10.0,
        pretension,
    }
}

#[test]
fn the_piece_hangs_where_the_line_holds_it() {
    let l = line(1.0);
    let s = l.sag(60.0, 0.5).unwrap();
    let c = l.chord();
    let half = c / 2.0;
    // the two halves pulling along their slopes hold the part of the weight square to the
    // chord
    let held = 2.0 * s.tension * s.sag / half.hypot(s.sag);
    let w = weight(60.0) * 30.0 / c;
    assert!((held - w).abs() < 1e-9 * w, "{held} {w}");
    // and the tension is the pretension and the stretch
    let stretch = 2.0 * half.hypot(s.sag) - c;
    let t = 1.0 + l.rope.stiffness() * stretch / c;
    assert!((s.tension - t).abs() < 1e-9 * t);
    assert!(s.tension > 1.0 && s.sag > 0.0);
}

#[test]
fn tighter_lines_sag_less_and_pull_harder() {
    let slack = line(0.5).sag(60.0, 0.5).unwrap();
    let tight = line(4.0).sag(60.0, 0.5).unwrap();
    assert!(tight.sag < slack.sag);
    assert!(tight.tension > slack.tension);
    // a heavier piece sags it more and pulls harder
    let heavy = line(0.5).sag(150.0, 0.5).unwrap();
    assert!(heavy.sag > slack.sag && heavy.tension > slack.tension);
}

#[test]
fn the_worst_place_is_near_the_middle() {
    let l = line(1.0);
    let worst = l.worst(80.0).unwrap();
    assert!((worst.at - 0.5).abs() <= 0.05 + 1e-12, "{}", worst.at);
    let near_end = l.sag(80.0, 0.1).unwrap();
    assert!(worst.tension >= near_end.tension);
    assert!(near_end.sag < worst.sag);
}

#[test]
fn lines_that_cannot_be_strung() {
    assert!(line(1.0).sag(0.0, 0.5).is_err());
    assert!(line(1.0).sag(60.0, 1.0).is_err());
    assert!(line(-1.0).sag(60.0, 0.5).is_err());
    let flat = Line {
        span: 0.0,
        ..line(1.0)
    };
    let err = flat.sag(60.0, 0.5).unwrap_err();
    assert!(err.to_string().starts_with("speedline: "), "{err}");
}
