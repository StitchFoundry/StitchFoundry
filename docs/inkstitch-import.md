# Ink/Stitch import: inventory

Status: S1 (inventory and test corpus), 2026-11-29. Docs and tests only; no importer change.

Sources are Ink/Stitch's public documentation only (<https://inkstitch.org/docs/params/>,
<https://inkstitch.org/docs/stitches/>, <https://inkstitch.org/docs/commands/>,
<https://inkstitch.org/docs/fill-tools/>). Nothing here comes from its source code or sample files.
The importer is `crates/embroidery/src/inkstitch.rs`; the SVG import keeps each `inkstitch:*`
attribute as `inkstitch-*` object data. Status of the "supported" rows is as the code stands; the
"partly" and "missing" rows were read from the importer, not yet each proved by a test (S2 adds the
import report that says which were used).

Status: **supported** (read and sewn as the docs describe), **partly** (read, but the result differs
or only some values work), **missing** (ignored today), **cannot support** (no equivalent in StitchFoundry).
Slices: S2 import report, S3 missing mappings, S4 File menu item and docs, S5 export.

## Fill (`fill_method`, shapes with a fill)

| Attribute | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| `fill_method` = `auto_fill` | Rows of stitches at an angle; the default fill | Fill, Tatami | supported | |
| `fill_method` = `contour_fill` | Stitches follow the outline inwards | Fill kind Contour | supported | |
| `fill_method` = `circular_fill` | Rows spiral outwards from a centre | Fill kind Spiral | partly (spiral, not Ink/Stitch's centre rules) | S3 |
| `fill_method` = `meander_fill` | A wandering line fills the shape | Fill kind Meander | supported | |
| `fill_method` = `guided_fill` | Rows follow a guide line | Fill with guide direction | missing | S3 |
| `fill_method` = `legacy_fill` | Older fill algorithm | Fill, Tatami | missing | S3 |
| `angle` | Row direction in degrees | Fill angle | supported | |
| `row_spacing_mm` | Distance between rows | Fill spacing | supported | |
| `max_stitch_length_mm` | Longest stitch in a row | Fill stitch length | supported | |
| `staggers` | Rows repeat their needle points after this many rows | Fill offset | supported | |
| `fill_underlay` | Underlay stitching below the fill on or off | Fill underlay | supported (on/off only) | |
| `fill_underlay_angle`, `fill_underlay_row_spacing_mm`, `fill_underlay_max_stitch_length_mm`, `fill_underlay_inset_mm`, `fill_underlay_skip_last` | Underlay direction, density, length, inset | Fill underlay settings | missing | S3 |
| `expand_mm` | Grows the shape to counter pull | Fill expand / pull compensation | missing | S3 |
| `skip_last` | Leave out the last stitch of each row | none | missing | S3 |
| `flip` | Reverse the row direction | Fill angle plus 180 | missing | S3 |
| `underpath` | Travel underneath the fill between sections | Travel under fill | missing | S3 |
| `fill_underlay` with `fill_start`/`fill_end` commands | Where the fill begins and ends | Fill start point | missing | S3 |
| `start_at_nearest_point`, `end_at_nearest_point` | Choose start and end by proximity | none | cannot support (no matching setting) | |
| `underlay_underpath`, `running_stitch_length_mm` (fill) | Travel stitch length inside fills | Fill travel | missing | S3 |
| `fill_color`/auto-fill tools (`fill-tools`) | Helpers for guided and auto fills | Fill direction handles | partly | S3 |

## Satin (`satin_column`, `stroke_method` satin, zigzag)

| Attribute | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| `satin_column` = true / `satin_method` = `satin_column` | Two rails with rungs form a column | Satin between two rails, rungs as inclination lines | supported | |
| `stroke_method` = `zigzag_stitch` | Zigzag along a stroke | Satin line as wide as the stroke | supported | |
| `zigzag_spacing_mm` | Distance between zigzag points | Satin spacing | supported | |
| `pull_compensation_mm` | Widens the column (one or two values for the sides) | Satin pull compensation, per side | supported | |
| `pull_compensation_percent` | Widening as a share of width | none | missing | S3 |
| `contour_underlay` | Underlay along the edges | Satin edge run underlay | supported | |
| `contour_underlay_inset_mm` | Edge underlay distance from the edge | Satin underlay inset | supported | |
| `contour_underlay_stitch_length_mm` | Edge underlay stitch length | Satin underlay run length | missing | S3 |
| `center_walk_underlay` | Underlay down the middle | Satin centre run underlay | supported | |
| `center_walk_underlay_stitch_length_mm`, `center_walk_underlay_repeats` | Its length and passes | Satin underlay run settings | missing | S3 |
| `zigzag_underlay` | Zigzag underlay | Satin zigzag underlay | supported | |
| `zigzag_underlay_spacing_mm`, `zigzag_underlay_inset_mm` | Its density and inset | Satin underlay settings | missing | S3 |
| `reverse_rails` | Turn a rail round (none, first, second, both, automatic) | Rail direction | partly (`automatic` ignored) | S3 |
| `satin_guided_fill`, `random_width_decrease_percent`, `random_width_increase_percent`, `random_split_factor`, `split_method`, `min_random_split_length_mm` | Random width and split of satin stitches | none | missing | S3 |
| `short_stitch_distance_mm`, `short_stitch_inset_percent` | Shorter stitches in tight curves | none | missing | S3 |
| `swap_satin_rails` | Choose which rail leads | Rail order | missing | S3 |
| `e_stitch`, `pull_compensation_underlay`, `stroke_first` | Backing and ordering options | none | cannot support (no equivalent) | |

## Running, bean and manual stitch

| Attribute | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| `stroke_method` = `running_stitch` / dashed stroke | Stitches along the line | Run | supported | |
| `running_stitch_length_mm` | Stitch length | Run stitch length | supported | |
| `running_stitch_tolerance_mm` | Corner accuracy | none | missing | S3 |
| `bean_stitch_repeats` | Each stitch sewn back and forth | Run kind Triple | partly (any count becomes triple) | S3 |
| `repeats` | Times the line is sewn | Run passes | supported | |
| `stroke_method` = `manual_stitch` | Each node of the path is one stitch | Frozen stitches, or Run | missing | S3 |
| `stroke_method` = `ripple_stitch` and its `grid_*`, `line_count`, `exponent`, `flip_copies`, `scale_*` settings | Rippled repeats of a line | none | missing | S3 |
| `stroke_method` = `satin_stroke` | Satin along a stroke | Satin line | partly | S3 |
| `max_stitch_length_mm` (stroke) | Longest stitch | Run stitch length | missing | S3 |

## Density, trims, colour and thread

| Attribute | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| `trim_after` | Trim the thread after this object | Trim after object | missing | S3 |
| `stop_after` | Stop the machine after this object | Colour change / stop | missing | S3 |
| `ties` / `allow_lock_stitches`, `force_lock_stitches` | Lock stitches at start and end | Lock stitches setting | missing | S3 |
| `min_stitch_length_mm` | Drop stitches shorter than this | Minimum stitch length | missing | S3 |
| Object fill and stroke colour | Thread colour of the object | Thread from the art's colour | supported | |
| Thread names and brand (palette) | Named thread from a catalogue | Thread name | missing | S3 |
| `inkstitch:*` text and font settings (`lettering`, `font`) | Ink/Stitch lettering | Embroidery fonts (`font_library.rs`) | partly | S3 |
| Clones and `inkstitch:fill_underlay` on clones | Linked copies keep settings | Linked copies | missing | S3 |

## Commands (symbols attached to objects)

| Command | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| Stop | Machine stops before the object | Stop | missing | S3 |
| Trim | Thread trimmed after the object | Trim | missing | S3 |
| Jump / `ignore_object` | Object not sewn | Hide from stitching | missing | S3 |
| Ignore layer | Whole layer not sewn | Layer excluded | missing | S3 |
| Fill start / fill end | Where a fill starts and ends | Fill start point | missing | S3 |
| Satin center line | Rung-free line down a satin column | Centre guide | missing | S3 |
| Auto-route / `autoroute` | Order and join objects automatically | Optimise order | cannot support (different router) | |

## Order and structure

| Feature | What it does | StitchFoundry equivalent | Status | Slice |
|---|---|---|---|---|
| Document order | Objects sewn in z-order | Same order | supported | |
| Groups | Sewn as their children, in order | Groups | supported | |
| Layers (`inkscape:groupmode="layer"`) | Layers sewn bottom to top | Layers | supported | |
| Colour sorting | Same colours sewn together to save changes | Colour order | partly (colour change per object run) | S3 |
| Unknown or garbage `inkstitch:` attributes | Ignored | Ignored (kept as object data) | supported (see the robustness test) | |
| Missing `xmlns:inkstitch` | Not an Ink/Stitch file | Plain art | supported | |

## Test corpus

The samples are in `crates/embroidery/tests/data/inkstitch/` (original test data written for this
repo) and are checked by `crates/engine/tests/inkstitch_import.rs`.
