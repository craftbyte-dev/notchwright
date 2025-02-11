use notchwright::species::{self, Moisture};

#[test]
fn looking_up_by_any_name() {
    let oak = species::lookup("Oak").expect("oak");
    assert_eq!(oak.name, "english oak");
    assert_eq!(
        species::lookup("  quercus robur ").unwrap().name,
        "english oak"
    );
    assert_eq!(
        species::lookup("leylandii").unwrap().name,
        "leyland cypress"
    );
    assert!(species::lookup("monkey puzzle").is_none());
    assert_eq!(species::names().len(), species::ALL.len());
}

#[test]
fn every_name_is_found_once() {
    let mut seen = std::collections::HashSet::new();
    for s in species::ALL {
        for n in std::iter::once(s.name).chain(s.aliases.iter().copied()) {
            assert!(seen.insert(n), "{n} names two species");
            assert_eq!(n, n.to_lowercase(), "{n} is not in lower case");
            assert_eq!(species::lookup(n).unwrap().name, s.name);
        }
    }
}

#[test]
fn green_wood_is_heavier_than_seasoned() {
    for s in species::ALL {
        assert!(s.green > s.seasoned, "{}", s.name);
        assert!(s.strength > 20.0 && s.strength < 100.0, "{}", s.name);
        // green wood holds between half and twice and a half its dry weight in water
        let mc = s.green_moisture();
        assert!((0.3..2.5).contains(&mc), "{}: {mc}", s.name);
        // the content form gives back the green density at the green moisture
        let back = s.density(Moisture::Content(mc));
        assert!((back - s.green).abs() < 1e-9, "{}", s.name);
    }
}

#[test]
fn drying_out() {
    let poplar = species::lookup("poplar").unwrap();
    assert_eq!(poplar.density(Moisture::Green), 880.0);
    assert_eq!(poplar.density(Moisture::Seasoned), 450.0);
    // half its dry weight in water, on a basic density of 360
    assert!((poplar.density(Moisture::Content(0.5)) - 540.0).abs() < 1e-9);
    // a content below nothing is taken as bone dry
    assert!((poplar.density(Moisture::Content(-0.2)) - 360.0).abs() < 1e-9);
    // poplar holds much more water than oak, and so dries to much less
    let oak = species::lookup("oak").unwrap();
    assert!(poplar.green_moisture() > oak.green_moisture());
}

#[test]
fn suggesting_a_name() {
    assert_eq!(species::nearest("sycamor").name, "sycamore");
    assert_eq!(species::nearest("Duglas fir").name, "douglas fir");
    assert_eq!(species::nearest("leylandi").name, "leyland cypress");
    assert_eq!(species::nearest("wilow").name, "willow");
}

#[test]
fn conifers_are_marked() {
    let conifers: Vec<_> = species::ALL
        .iter()
        .filter(|s| s.conifer)
        .map(|s| s.name)
        .collect();
    assert!(conifers.contains(&"scots pine") && conifers.contains(&"larch"));
    assert!(!conifers.contains(&"beech"));
    // the table keeps broadleaves first
    let first = species::ALL.iter().position(|s| s.conifer).unwrap();
    assert!(species::ALL[first..].iter().all(|s| s.conifer));
}
