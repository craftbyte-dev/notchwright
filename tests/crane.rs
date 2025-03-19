use notchwright::crane::{self, Chart, Grade};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

fn chart() -> Chart {
    Chart::parse("3:12, 6:7.5, 10:4, 14:2.5").unwrap()
}

#[test]
fn reading_a_chart() {
    let c = chart();
    assert_eq!(c.capacity(3.0), Some(12.0));
    // between two radii the chart is read at the further
    assert_eq!(c.capacity(6.5), Some(4.0));
    assert_eq!(c.capacity(1.0), Some(12.0));
    assert_eq!(c.capacity(14.0), Some(2.5));
    assert_eq!(c.capacity(14.5), None);
    assert_eq!(c.reach(), 14.0);
}

#[test]
fn charts_that_cannot_be() {
    for bad in ["", "3:12, 3:10", "3:12, 6:13", "3:-1", "x:2", "3-12", "0:5"] {
        let err = Chart::parse(bad).unwrap_err();
        assert!(err.to_string().starts_with("crane: "), "{bad}: {err}");
    }
    // the order written does not matter
    assert_eq!(Chart::parse("10:4, 3:12").unwrap().capacity(5.0), Some(4.0));
}

#[test]
fn grading_picks() {
    let c = chart();
    // a 2.4 t piece with 150 kg of rigging and a fifth on for the guess, at 8 m
    let p = crane::pick(&c, 2400.0, 150.0, 0.2, 8.0).unwrap();
    assert!(close(p.tonnes, 3.03));
    assert_eq!(p.capacity, Some(4.0));
    assert!(close(p.percent.unwrap(), 75.75));
    assert_eq!(p.grade, Grade::Critical);
    assert_eq!(
        crane::pick(&c, 2000.0, 150.0, 0.2, 8.0).unwrap().grade,
        Grade::Routine
    );
    assert_eq!(
        crane::pick(&c, 3500.0, 150.0, 0.2, 8.0).unwrap().grade,
        Grade::Refused
    );
    let far = crane::pick(&c, 500.0, 100.0, 0.0, 20.0).unwrap();
    assert_eq!(
        (far.capacity, far.percent, far.grade),
        (None, None, Grade::Refused)
    );
    assert!(Grade::Routine < Grade::Critical && Grade::Critical < Grade::Refused);
    for (m, r, g) in [(0.0, 0.0, 0.0), (100.0, -1.0, 0.0), (100.0, 0.0, -0.1)] {
        assert!(crane::pick(&c, m, r, g, 5.0).is_err());
    }
}

#[test]
fn radii_on_site() {
    assert!(close(crane::radius((0.0, 0.0), (3.0, 4.0)), 5.0));
    assert!(close(crane::radius((10.0, 2.0), (4.0, 10.0)), 10.0));
}
