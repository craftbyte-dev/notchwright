//! Properties that hold for any sensible input, tried over many drawn from a seeded
//! generator so a failure comes back the same each run.

use notchwright::friction::{self, Device, Redirect};
use notchwright::pieces;
use notchwright::pulleys::System;
use notchwright::rope;
use notchwright::shock;
use notchwright::species::{self, Moisture};
use notchwright::stem::{Form, Profile};
use notchwright::units::{self, weight, Kind};
use notchwright::zone::{Target, Zone};

/// xorshift64*, enough to spread inputs about.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn float(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next() % items.len() as u64) as usize]
    }
}

#[test]
fn every_catch_balances_its_energy() {
    let mut rng = Rng(0x5eed_0001);
    for _ in 0..500 {
        let r = rng.pick(rope::ALL);
        let (m, h, l) = (
            rng.float(5.0, 600.0),
            rng.float(0.0, 6.0),
            rng.float(3.0, 60.0),
        );
        let c = shock::catch(m, h, r, l).unwrap();
        let k = r.stiffness() / l;
        let stored = 0.5 * k * c.stretch * c.stretch;
        let fallen = weight(m) * (h + c.stretch);
        assert!(
            (stored - fallen).abs() <= 1e-9 * fallen.max(1e-9),
            "{} {m} {h} {l}",
            r.id
        );
        assert!(c.factor >= 2.0 - 1e-12, "{}", c.factor);
        // letting it run never makes it harder
        let slip = rng.float(weight(m) * 1.05, c.peak * 2.0);
        let run = shock::let_run(m, h, r, l, slip).unwrap();
        assert!(run.catch.peak <= c.peak + 1e-12 && run.run >= 0.0);
    }
}

#[test]
fn pieces_add_up_to_the_stem() {
    let mut rng = Rng(0x5eed_0002);
    for _ in 0..200 {
        let height = rng.float(6.0, 35.0);
        let dbh = rng.float(0.15, 1.2);
        let form = *rng.pick(&[
            Form::Cone,
            Form::Paraboloid,
            Form::Neiloid,
            Form::Exponent(0.8),
        ]);
        let stem = Profile::taper(dbh, height, form).unwrap();
        let sp = rng.pick(species::ALL);
        let n = 1 + (rng.next() % 8) as usize;
        let mut cuts: Vec<f64> = (0..n).map(|_| rng.float(0.2, height - 0.2)).collect();
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let ps = pieces::cut(&stem, sp, Moisture::Green, &cuts).unwrap();
        let low = cuts[0];
        let want = stem.volume(low, height) * sp.green;
        assert!(
            (pieces::total(&ps) - want).abs() <= 1e-6 * want,
            "{} {}",
            pieces::total(&ps),
            want
        );
        for p in &ps {
            assert!(p.centre > p.from && p.centre < p.to, "{p:?}");
            // a tapering piece balances nearer its butt than its middle
            assert!(p.balance() <= p.length() / 2.0 + 1e-9, "{p:?}");
        }
    }
}

#[test]
fn more_wraps_never_hold_less() {
    let mut rng = Rng(0x5eed_0003);
    for _ in 0..300 {
        let load = rng.float(0.1, 30.0);
        let redirect = if rng.next() % 2 == 0 {
            Redirect::Block {
                efficiency: rng.float(0.6, 1.0),
            }
        } else {
            Redirect::Crotch {
                friction: rng.float(0.1, 0.6),
                angle: rng.float(30.0, 270.0),
            }
        };
        let mu = rng.float(0.1, 0.4);
        let mut last = f64::INFINITY;
        for wraps in 0..6 {
            let t = friction::tensions(
                load,
                redirect,
                Device {
                    wraps: wraps as f64,
                    friction: mu,
                },
            )
            .unwrap();
            assert!(t.hold <= last && t.hold <= t.fall && t.fall <= t.load + 1e-12);
            last = t.hold;
        }
    }
}

#[test]
fn friction_never_helps_a_pulley() {
    let mut rng = Rng(0x5eed_0004);
    for _ in 0..300 {
        let n = 1 + rng.next() % 6;
        let mut code: String = (0..n).map(|_| *rng.pick(&['M', 'F'])).collect();
        code.push(*rng.pick(&['A', 'L']));
        let Ok(s) = System::parse(&code) else {
            continue;
        };
        let a = rng.float(0.3, 1.0);
        let b = rng.float(a, 1.0);
        assert!(
            s.advantage(a).unwrap() <= s.advantage(b).unwrap() + 1e-12,
            "{code}"
        );
        assert!(s.advantage(b).unwrap() <= s.ideal() + 1e-12, "{code}");
    }
}

#[test]
fn a_zone_is_the_same_either_side() {
    let mut rng = Rng(0x5eed_0005);
    for _ in 0..300 {
        let fall = rng.float(0.0, 360.0);
        let z = Zone::new(
            fall,
            rng.float(5.0, 30.0),
            rng.float(0.0, 12.0),
            rng.float(0.0, 30.0),
        )
        .unwrap();
        let off = rng.float(0.0, 60.0);
        let d = rng.float(1.0, 40.0);
        let w = rng.float(0.0, 5.0);
        let t = |b: f64| Target {
            name: "x".into(),
            bearing: b,
            distance: d,
            width: w,
        };
        assert_eq!(
            z.hits(&t(fall + off)),
            z.hits(&t(fall - off)),
            "{fall} {off}"
        );
    }
}

#[test]
fn quantities_are_read_or_refused_but_never_panic() {
    let mut rng = Rng(0x5eed_0006);
    let bits = [
        "1",
        "2.5",
        "-",
        "+",
        "e",
        "e3",
        ".",
        " ",
        "mm",
        "m",
        "ft",
        "in",
        "'",
        "\"",
        "kg",
        "t",
        "lb",
        "kN",
        "lbf",
        "%",
        "deg",
        "rad",
        "x",
        "é",
        "\u{1F333}",
    ];
    for _ in 0..3000 {
        let n = 1 + rng.next() % 6;
        let text: String = (0..n).map(|_| *rng.pick(&bits)).collect();
        for kind in [Kind::Length, Kind::Mass, Kind::Force, Kind::Angle] {
            if let Ok(v) = units::parse(&text, kind) {
                assert!(v.is_finite(), "{text:?} as {kind}");
            }
        }
    }
}
