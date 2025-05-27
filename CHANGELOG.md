# Changes

## 0.2.0

The takedown:

- Limbs come off before the stem, cut from the tip in, each piece checked where it hangs
  out from the stem.
- The block moves down to lower rigging points as the stem comes down.
- Pieces can be tied at the butt to shorten their drop, and a heavy piece let run through
  the device to take the shock out of it.
- `plan` finds the longest pieces the rig takes, from the top down.
- The spar is checked under the side pull at every piece, with reach and rot.
- A piece that would reach the ground before the line stops it is flagged.
- A worn rope is derated, and the block and the device are held to the limits marked on
  them.

The felling:

- `fell` says which way a tree would go on its own, tapers the hinge for a side lean, and
  bores the back cut and leaves a strap for a strong forward lean.
- `check`, `fell` and its JSON give the same notes.

Cranes and the rest:

- A `[crane]` section and `picks` grade every piece against the chart, picked and landed.
- `report` writes the whole job as a Markdown sheet; `draw` draws the takedown or the
  notch as SVG.
- `speedline`, `convert` and `shadow`; `ropes` and `species` as JSON; `check --json`.
- Job files that are wrong say so by line and column.
- Short end pieces are folded into their neighbours rather than left as stubs.

## 0.1.0

The first version: heights by clinometer, stems and their pieces by species and moisture,
the felling notch and hinge, wedges and pull lines, the felling zone, ropes, knots,
friction, shock loads, the rigging point, pulleys, slings and crane charts, read from TOML
job files and written as text, JSON and CSV.
