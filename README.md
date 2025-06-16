# notchwright

notchwright works out tree felling and rigging jobs before anyone climbs: how tall a
tree is and what it weighs, where to put the notch and how thick to leave the hinge,
whether it will go where it is cut to, and what a lowering rig sees when each piece is
cut and caught.

It is one Rust program. A job is a small TOML file written in whatever units the
survey sheet uses.

## Install

```sh
cargo install --path .
```

Rust 1.84 or later.

## A first job

```sh
notchwright new --name "Ash over the drive" --species ash --dbh 560mm --height 19m \
  --bearing 90 --rig 15m --output ash.toml
notchwright check ash.toml
notchwright fell ash.toml
notchwright rig ash.toml
notchwright report ash.toml --output ash.md
```

A job names the tree, and then any of a `[fell]`, a `[rig]` and a `[crane]` section:

```toml
name = "Ash over the drive"

[tree]
species = "ash"
dbh = "560 mm"          # or girth = "5ft 9in", or diameters measured up the stem
height = "19 m"         # or a clinometer sighting
lean = "3 deg"
lean_bearing = 270

[fell]
bearing = 90
notch = "open face"
targets = [{ name = "shed", bearing = 100, distance = "15 m", width = "3 m" }]

[rig]
rope = "db16"
knots = ["eye splice", "running bowline"]
point = "15 m"
lower_points = ["10 m"]
tie = "butt"
cuts = ["17.5 m", "16 m", "14.5 m", "13 m"]
limbs = [{ name = "road limb", height = "11 m", diameter = "180 mm", length = "5 m", rise = "15 deg" }]
```

Quantities carry their units: `18 m`, `60ft`, `12ft 6in`, `850 kg`, `1.2 t`, `32 kN`,
`7200 lbf`, `35 deg`, or `70%` for a slope. Every field not known is refused, with the
line and column it is on.

## Commands

| command | what it does |
| --- | --- |
| `fell` | the notch, hinge and back cut; wedges or a pull line for a back lean, a bore cut for a forward one; the zone, what is in it, and the escape routes |
| `weigh` | the stem, crown and pieces, and where the weight acts |
| `rig` | each piece's catch, the load on the rigging point, the spar, and the ground worker's hold |
| `plan` | the longest pieces the rig takes, cut from the top down |
| `picks` | each piece of a crane plan against the chart, picked and landed |
| `check`, `report` | many jobs at once, and a Markdown job sheet |
| `draw` | the takedown in elevation with its limbs, the notch side on (`--notch`), the stump from above (`--stump`) or the felling zone in plan (`--zone`), as SVG |
| `height`, `shadow` | height from a clinometer, or from shadows |
| `decay` | the strength a hollow stem has lost, and whether its shell is under Mattheck's line |
| `shock`, `pulley`, `sling`, `crane`, `speedline` | one-off calculations without a job |
| `ropes`, `knots`, `species`, `convert` | the tables behind them, and units |
| `new` | a job file to start from |

`fell`, `weigh`, `rig`, `picks`, `check`, `ropes` and `species` take `--json`; `rig` and
`picks` take `--csv`.

## Exit codes

- 0: done, and nothing found to look at
- 1: a file could not be read or a result could not be worked out
- 2: the command line was wrong
- 3: done, and something wants looking at before work starts

## What the numbers come from

- Wood densities and strengths are typical figures for each species, green and seasoned.
  A particular tree can be ten or twenty per cent either side, more if it is hollow or wet.
- A notch is sized from the stem at the cut: a quarter of it deep, the hinge a tenth thick.
- A piece caught on a rope is taken as a weight on a spring, its peak at
  `W (1 + sqrt(1 + 2 k h / W))`, where `k` is the rope's stiffness over the rope in use.
  Letting the line run through the device caps the peak at what the hand, the wraps and
  the redirect hold.
- Friction round the device and the redirect follows the capstan equation.
- The spar is checked as a cantilever under the side pull on the rigging point, against the
  green wood's bending strength over three.
- A hollow stem keeps one less the cube of its cavity's share of the diameter of its
  bending strength; under a sound shell of three tenths of the radius it is likely to fail,
  and a hinge cut into the rot will not steer the tree.
- Felled downhill a stem may slide, so the ring everyone keeps outside grows with the
  slope; felled uphill the butt may kick back.
- Ropes, knots and slings carry typical figures from makers' sheets and pull tests, not
  any one maker's product.

This is a tool for planning by someone who already knows how to fell and rig. Look at
every tree yourself; the numbers do not.

## Examples

`examples/` has four jobs: an oak leaning back from its only line, an ash rigged down
over a drive, a fir picked out of a garden by crane, and a birch leaning out over a bank.
The tests run every command over them.

## Developing

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Tests live in `tests/`, one file for each part.
