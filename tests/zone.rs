use notchwright::zone::{self, Target, Zone};

fn target(name: &str, bearing: f64, distance: f64, width: f64) -> Target {
    Target {
        name: name.into(),
        bearing,
        distance,
        width,
    }
}

#[test]
fn bearings_wrap() {
    assert_eq!(zone::bearing(370.0), 10.0);
    assert_eq!(zone::bearing(-10.0), 350.0);
    assert_eq!(zone::bearing(360.0), 0.0);
    assert_eq!(zone::turn(350.0, 10.0), 20.0);
    assert_eq!(zone::turn(10.0, 350.0), -20.0);
    assert_eq!(zone::turn(0.0, 180.0), 180.0);
}

#[test]
fn the_zone_of_a_tree() {
    let z = Zone::new(90.0, 20.0, 8.0, 10.0).unwrap();
    assert_eq!((z.reach, z.keep_off), (24.0, 40.0));
    assert_eq!((z.left, z.right), (80.0, 100.0));
    // straight back is due west; the escape routes run south west and north west
    assert_eq!(z.escape, [225.0, 315.0]);
    let north = Zone::new(5.0, 20.0, 8.0, 10.0).unwrap();
    assert_eq!((north.left, north.right), (355.0, 15.0));
}

#[test]
fn what_is_in_the_way() {
    let z = Zone::new(90.0, 20.0, 8.0, 10.0).unwrap();
    let shed = target("shed", 98.0, 15.0, 3.0);
    let fence = target("fence", 120.0, 10.0, 2.0);
    let house = target("house", 90.0, 30.0, 10.0);
    let wide = target("greenhouse", 106.0, 12.0, 4.0);
    assert!(z.hits(&shed));
    assert!(!z.hits(&fence));
    // beyond the reach of the crown
    assert!(!z.hits(&house));
    // its centre is outside the swath but its width reaches into it
    assert!(z.hits(&wide));
    let all = [shed, fence, house, wide];
    let names: Vec<_> = z.in_the_way(&all).iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["shed", "greenhouse"]);
    // but the house is inside the keep off radius, so no one stays in it
    assert!(z.inside_keep_off(&all[2]));
}

#[test]
fn a_swath_across_north() {
    let z = Zone::new(0.0, 15.0, 6.0, 8.0).unwrap();
    assert!(z.hits(&target("gate", 355.0, 10.0, 0.5)));
    assert!(z.hits(&target("post", 6.0, 10.0, 0.5)));
    assert!(!z.hits(&target("bin", 340.0, 10.0, 0.5)));
}

#[test]
fn turning_the_line_to_miss() {
    let z = Zone::new(90.0, 20.0, 8.0, 5.0).unwrap();
    let shed = target("shed", 92.0, 15.0, 2.0);
    assert!(z.hits(&shed));
    let better = z.clearest(std::slice::from_ref(&shed), 20.0);
    let turned = Zone::new(better, 20.0, 8.0, 5.0).unwrap();
    assert!(!turned.hits(&shed), "turned to {better}");
    // nothing in the way, nothing to turn for
    assert_eq!(z.clearest(&[], 20.0), 90.0);
    // with targets either side the clearest line splits them
    let pair = [
        target("left", 70.0, 15.0, 1.0),
        target("right", 110.0, 15.0, 1.0),
    ];
    assert_eq!(z.clearest(&pair, 20.0), 90.0);
}

#[test]
fn zones_that_cannot_be() {
    assert!(Zone::new(90.0, 0.0, 8.0, 10.0).is_err());
    assert!(Zone::new(90.0, 20.0, -1.0, 10.0).is_err());
    let err = Zone::new(90.0, 20.0, 8.0, 95.0).unwrap_err();
    assert!(err.to_string().starts_with("zone: "), "{err}");
}

#[test]
fn something_in_the_way_of_an_escape() {
    // felled east, the routes run south west and north west
    let z = Zone::new(90.0, 20.0, 8.0, 10.0).unwrap();
    let pile = target("log pile", 230.0, 4.0, 2.0);
    let far = target("hedge", 230.0, 15.0, 2.0);
    let side = target("bin", 180.0, 4.0, 0.5);
    let all = [pile, far, side];
    let blocked: Vec<_> = z
        .blocking(0, &all, zone::ESCAPE)
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(blocked, ["log pile"]);
    assert!(z.blocking(1, &all, zone::ESCAPE).is_empty());
    // asked to get further clear, the hedge is in the way too
    assert_eq!(z.blocking(0, &all, 20.0).len(), 2);
}

#[test]
fn felling_on_a_slope() {
    let z = Zone::new(90.0, 20.0, 8.0, 10.0).unwrap();
    // fifteen degrees downhill adds half the reach to the ring
    assert_eq!(z.on_slope(15.0).keep_off, 40.0 + 12.0);
    assert_eq!(z.on_slope(-15.0).keep_off, 40.0);
    assert_eq!(z.on_slope(0.0), z);
    assert!(zone::slope_notes(15.0)[0].contains("slide or roll"));
    assert!(zone::slope_notes(-15.0)[0].contains("kick back off the stump"));
    assert!(zone::slope_notes(8.0).is_empty() && zone::slope_notes(-8.0).is_empty());
}
