# Phase 6: Laser Sweep Fill and Raster - Behaviour Spec

**Written:** 2026-11-30, from first principles. Clean room: this spec describes what the output must
be, in our own words. It was not derived from LaserWeb or any AGPL/GPL source, and nothing under
`refs/LaserWeb4` was read. Scan-line fill and raster scanning are standard techniques.

Units are millimetres and degrees; the document is y-up. "Region" = the area inside a shape's closed
contours under the even-odd rule (holes stay empty). Open paths have no region.

## A. Sweep fill (vector area fill by scan lines)

Fills a region by parallel laser-on strokes, instead of tracing its outline.

### Parameters
| Name | Meaning | Default | Range |
| --- | --- | --- | --- |
| `line_interval_mm` | Distance between neighbouring scan lines | 0.1 | 0.01 - 10 |
| `angle_deg` | Direction of the scan lines, counter-clockwise from +X | 0 | -360 - 360 |
| `bidirectional` | Alternate the travel direction of successive lines | true | - |
| `overscan_mm` | Run-up and run-out past the region's edge, laser off | 0 | 0 - 50 |
| `cross_hatch` | Add a second family at `angle_deg + 90` | false | - |
| `flatten_tolerance_mm` | Curve flattening tolerance | 0.01 | 0.001 - 1 |

Power, speed, passes and focus come from the operation's own settings.

### Behaviour
1. **Lines.** Scan lines are the lines at direction `angle_deg` whose perpendicular offsets are
   `o0 + k * line_interval_mm`, where `o0` is the region's minimum offset plus half an interval. So the
   pattern is anchored to the region and does not depend on where the shape sits on the page.
2. **Clipping.** Each scan line is clipped to the region: the laser-on strokes are the parts of the line
   inside it. A line that crosses a hole is split into two strokes.
3. **Vertices on a line.** A scan line exactly through a vertex or along an edge is resolved with a
   half-open rule (an edge counts for a line when the line is at or above its lower end and below its upper
   end, measured across the scan direction), so no stroke is doubled or lost.
4. **Order.** Lines go in increasing offset. Within a line, strokes go in increasing position along the
   line, or decreasing on alternate lines when `bidirectional`. Between strokes the laser is off.
5. **Overscan.** Before each stroke the head starts `overscan_mm` early and ends `overscan_mm` late, with
   the laser off, so the motion is at speed while the laser is on.
6. **Thin regions.** If the region is thinner than the interval, one line through the middle of its
   extent is used, so the region is never skipped.
7. **Cross hatch.** The second family is emitted after the first, with the same rules.
8. **Determinism.** The same shape and parameters always give the same strokes in the same order.

### Properties a test must be able to check (relations, not exact values)
- Every stroke lies inside the region within `flatten_tolerance_mm`.
- Every point of the region is within `line_interval_mm / 2` of a stroke (coverage), except near the rim
  by at most the interval.
- The number of lines is within one of `extent / line_interval_mm`.
- With `bidirectional`, consecutive strokes on consecutive lines run in opposite directions.
- Rotating the shape by `a` and the angle by `a` gives the same total stroke length within tolerance.
- Holes receive no stroke; an empty or zero-area region gives no strokes and no error.
- Non-finite, negative or out-of-range parameters are rejected with an error, never a panic.

## B. Raster (image fill by scan lines with varying power)

Burns an image by scanning lines across it and modulating the laser per pixel.

### Parameters
| Name | Meaning | Default | Range |
| --- | --- | --- | --- |
| `line_interval_mm` | Distance between scan lines; also the pixel pitch along the line | 0.1 | 0.02 - 5 |
| `mode` | `threshold`, `dither` or `grayscale` | `grayscale` | - |
| `threshold` | Level for `threshold` mode, 0-255 | 128 | 0 - 255 |
| `min_power_pct` / `max_power_pct` | Power at white / at black in `grayscale` | 0 / 100 | 0 - 100 |
| `invert` | Burn the light areas instead of the dark | false | - |
| `scan_angle_deg` | `0` (rows) or `90` (columns) | 0 | {0, 90} |
| `bidirectional` | Burn on both directions of travel | true | - |
| `overscan_mm` | Run-up and run-out, laser off | 2 | 0 - 50 |
| `dither` | Method when `mode = dither`: `bayer` (ordered, deterministic) or `error-diffusion` | `bayer` | - |

### Behaviour
1. **Luminance.** The image is converted to luminance (0 = black, 255 = white); transparent pixels are
   treated as white. The image is placed by its document transform in millimetres.
2. **Resampling.** The image is resampled to the scan grid: `line_interval_mm` both across and along the
   line, using an area average (box filter) when it is downsampled. No upscaling interpolation is invented.
3. **Power per pixel.**
   - `threshold`: full power where luminance is below `threshold`, else off.
   - `dither`: the image is reduced to on/off by the chosen method, then full power where on.
   - `grayscale`: power is `min + (max - min) * (1 - luminance / 255)`, quantised to the machine's power
     steps.
   - `invert` swaps dark and light before the mapping.
4. **Runs.** On each scan line, consecutive pixels with the same power are merged into one run. A run
   becomes one laser-on move at that power. Off pixels become a rapid, laser-off move. Gaps shorter than
   one pixel are not split.
5. **Order.** Lines in increasing position across the scan; alternate lines reverse when `bidirectional`.
   Overscan is added before the first and after the last run of each line.
6. **Bounds.** No run lies outside the image rectangle, other than overscan moves (laser off).
7. **Determinism.** Same image and parameters give the same runs; `error-diffusion` fixes its scan order
   and carries no random state.
8. **Limits.** Images are decoded under the existing `crates/raster` caps; additionally the scan grid is
   capped (lines and total pixels). Zero, negative or non-finite parameters are rejected.

### Properties a test must be able to check
- Total burned energy (sum of power times length) is non-decreasing in the image's darkness, and for a
  uniform grey is proportional to its darkness.
- An all-white image emits no laser-on move; an all-black image in `threshold` mode burns every line over
  the full width.
- The number of lines is within one of `height / line_interval_mm` (for `scan_angle_deg = 0`).
- With `bidirectional`, alternate lines are emitted in opposite order.
- A checkerboard of known cell size gives runs whose lengths equal the cell size within one pixel.
- Fixtures are generated in code (gradients, checkerboards, circles), never files.

## C. Output and integration constraints
- Both strategies are part of an operation's output, through the same per-operation pipeline Phase 3
  builds, so desktop, CLI and MCP give byte-identical G-code for the same job.
- Each is a registered command (`generate`-style or an output setting), with serde-tagged parameters and
  tests, and works without the GUI.
- Nothing here changes how Cut, Score or Guide operations emit.
