# Phase 6: Laser Sweep Fill and Raster - Context

**Gathered:** 2026-11-30 (no interactive discussion: decisions below are working assumptions, marked ASSUMED,
to be confirmed or revised before execution)
**Status:** Ready for planning
**Triage:** `phase`; research skipped on purpose (the behaviour is fixed in `06-SPEC.md` and the reusable code
is known); plan-check yes.

<domain>
## Phase Boundary

Two new ways to emit an operation's laser output, specified in `06-SPEC.md`: a vector **sweep fill** (parallel
scan lines clipped to a region, with interval, angle, serpentine order and overscan) and a **raster** scan of an
image (threshold, dither or grayscale power, run-length merged). Both go through the same per-operation output
pipeline as Phase 3, so desktop, CLI and MCP give identical bytes.

Out of scope: milling and CNC operation types, knife, image tracing (already in `crates/raster`), kerf
redesign, nesting, streaming, any parity claim with LaserWeb.
</domain>

<decisions>
## Implementation Decisions

- **D-01** The behaviour is locked by `06-SPEC.md` (sections A and B). Written from first principles; clean room.
  No agent reads `refs/LaserWeb4` (AGPL-3.0, AGENTS rule 23).
- **D-02** Depends on Phase 3 (per-operation laser output). It can be planned now and executed after Phase 3.
- **D-03 (operator, 2026-11-30)** Phase 6 follows from Phase 3 through the **tool / strategy separation**.
  An operation is a *tool* (the physical process: laser, pen, creaser, punch, print; `Process` in the document
  model) plus a *strategy* (how that tool covers the geometry: line, fill, kiss cut, perforate, drill, ...;
  `Strategy`) plus parameters. Sweep fill and raster are **strategies of the laser tool**, not new kinds of
  operation. The tool decides the machine dialect and power mode; the strategy decides the strokes or runs.
- **D-04 (ASSUMED)** Sweep fill is the existing `Strategy::Fill` (today reached by `OperationKind::Engrave`) given
  its parameters. Raster is a new `Strategy::Raster` on `Process::Laser`. `OperationKind` is not extended with a
  raster variant unless the document model cannot select a strategy independently of the kind; the plan must
  say which of the two it adopts and why. Raster needs an operation to name an image: today members are shape
  ids and images are separate placed items.
- **D-05 (ASSUMED)** Strategy parameters are stored with the operation and round-trip. They need fields next to
  `OperationSettings` in craft-libs. The v2 document format is still unpublished and is revised in place (as in
  Phase 2.1); serde defaults keep older files loading. A craft-libs PR, then a rev bump PR here.
- **D-10 (operator confirmed 2026-11-30: Phase 3 plans it; OUT-06 and OUT-07 added)** The Phase 3 plans as originally written did **not** define this separation: they emit
  operation-major blocks and treat Cut, Engrave and Score all as laser passes (their research even flags
  "Score as laser" as an open question). Phase 6 therefore needs either (a) a Phase 3 requirement and plan that
  introduce tool and strategy as the two axes of emission (preferred), or (b) a first wave in Phase 6 that
  introduces them and says how Phase 3's `emit_job` is changed. The plan must state which, and must not assume
  the separation already exists.
- **D-11 (gap to resolve)** The Phase 3 plans modify `crates/lasercraft-core`, `lasercraft-cli` and
  `lasercraft-io` (the `rustfactor` lab), whereas Phase 6 as written targets StencilCraft's own crates
  (`crates/gcode`, `crates/engine`). Which repository owns the output pipeline must be settled; until it is, keep
  the pure algorithms (strokes and runs) independent of both.
- **D-06 (ASSUMED)** The algorithms (the strategies themselves) live in a new pure crate (working name `crates/scan`: region + parameters to
  strokes, image + parameters to runs), without egui and wasm-buildable. G-code syntax stays in `craft-gcode`; the
  shared writer and `crates/gcode` map strokes and runs to moves.
- **D-07 (ASSUMED)** Raster scan angles are 0 and 90 degrees in this phase; sweep fill takes any angle.
- **D-08 (ASSUMED)** The operation settings popover gets a Fill section (for Engrave) and a Raster section, with
  the parameters of the spec. No new panel.
- **D-09** Every parameter is validated; non-finite or out of range values are errors, never panics (AGENTS 13).
  Hostile images are already bounded by `crates/raster`; the scan grid adds its own caps.

### Claude's Discretion
Crate and module names, the dither implementation details, how runs map to the writer's power steps, and the
exact caps (to be justified in the plan).
</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

- `.planning/phases/06-laser-sweep-fill-and-raster/06-SPEC.md` - the locked behaviour.
- `.planning/ROADMAP.md` (Phase 6) and `.planning/REQUIREMENTS.md` (SWEEP-01..06, RASTER-01..05).
- `.planning/phases/03-per-operation-laser-output/` - the output pipeline this phase plugs into (OUT-01..05).
- `/Users/ext-jorge.robles/Downloads/lasercraft/worktrees/stencilcraft-ui-port/AGENTS.md` - binding rules.
- `crates/generate/src/fill.rs` and `crates/generate/src/clip.rs` - the existing path-level fills (`hatch`, `clip_polyline`).
- `crates/raster/src/lib.rs` - decoding limits and `RasterImage` placement.
- `crates/gcode/src/lib.rs` and the shared `craft-gcode` writer (`LaserMode::Dynamic`, power steps, ramp).
- craft-libs `crates/stencilcraft-document/src/production.rs` - `OperationKind`, `OperationSettings`, `Strategy` (read-only reference; changes go through a craft-libs PR).
</canonical_refs>

<code_context>
## Existing Code Insights

- `generate.fill` already produces hatch lines, cross-hatch, grid, concentric, spiral and stipple as **paths** with
  `spacing_mm`, `angle_deg`, `inset_mm`; it does not order lines as a scan, alternate direction, or add overscan.
- `crates/raster` decodes under byte, side and pixel caps, places images (`place`, `image_pixels`) and traces them;
  it has no scan-line emitter.
- `crates/gcode` exports per operation power through `craft-gcode`; its settings are global (power, engrave power,
  passes, mode). Per-operation emission is Phase 3's job.
- `OperationKind::Engrave` maps to `Strategy::Fill`; there is no raster kind.
</code_context>

<deferred>
## Deferred Ideas

- Raster at arbitrary angles, more dither methods, halftone, and bidirectional alignment calibration.
- Inside/outside offset cut types and any CNC/mill types.
- A UI preview of scan lines.
- Reusing the same scan engine for the Cut-then-fill ordering across operations (planning, Phase 4).
</deferred>

---

*Phase: 06-laser-sweep-fill-and-raster*
*Context gathered: 2026-11-30*
