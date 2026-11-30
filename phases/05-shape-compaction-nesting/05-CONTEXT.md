# Phase 5: Shape Compaction (Nesting) - Context

**Gathered:** 2026-11-30 (start of the phase; `discuss-phase` still to run)
**Triage:** `phase`. Gates: discuss yes, research yes, UI-spec after the command shape is fixed,
plan-check yes. Runs alongside Phases 3 and 4: it needs the geometry model, not the output pipeline.

## Goal

Compact selected shapes onto a sheet with an opt-in polygon nester that beats the skyline packer,
is bounded in time, reproducible from a seed, and applies as one undoable set of rigid transforms.
Skyline stays the default and unchanged.

## What the operator decided

- Use the SVGnest algorithm. SVGnest is MIT.
- Operations, memberships and geometry must not change; only positions and rotations do.

## Licence facts (checked, not assumed)

- `Jack000/SVGnest`: `LICENSE.txt`, MIT, "Copyright (c) 2015 Jack Qiao"; the GitHub licence API
  reports `MIT` (checked 2026-11-30). AGENTS rule 23 forbids reading GPL/LGPL/AGPL source only, so
  reading SVGnest is allowed.
- NOT checked: the third-party code bundled under SVGnest's `util/` (a polygon-clipping library and
  helpers). Each has its own licence; find them before any copy. Prefer a clean reimplementation of
  the algorithm and of the geometry primitives over copying files.
- Copying MIT code needs its notice kept (NOTICE / file header) and provenance recorded in the same
  change (AGENTS rules 24 and 26). Rule 26 also needs the licence to be on `standards/licences.md`,
  which is not in this checkout: confirm before adding any dependency.

## What exists now

- `crates/layout`: skyline packing with a rotation step (`nest_on_page`, `layout_mats`,
  `MatOptions { nest, rotation step }`). Stays the default (NEST-02).
- A boolean/offset engine already in the workspace (`vectorcraft-pathops`, used for Weld on cut) and
  `crates/kerf` contour offsetting: candidates for the offset and clipping primitives.
- No nesting crate in `craft-libs` today (only `geom`).
- Commands: any new behaviour is a `Command` variant with tests (AGENTS "Everything is a command").

## SVGnest, as its public readme describes it (to verify in research)

- Parts are placed one at a time using **no-fit polygons** (NFP) of each part against the already
  placed parts and the sheet, so parts touch but never overlap.
- A **genetic algorithm** searches part order and rotation; fitness favours compact placement.
- Options: spacing between parts, rotation count, curve tolerance, part-in-part, merging common lines.

These are the behaviours to specify; the implementation is ours.

## Decisions so far (discuss-phase, areas 1-3; area 4 pending)

- **D-01** The nester is a new workspace crate `crates/nest` in StencilCraft (no egui, wasm-buildable),
  with an API meant to be upstreamed to craft-libs later. Not in craft-libs now (avoids a cross-repo PR
  and a rev bump first), not inside `crates/layout`.
- **D-02** Reimplement the algorithm in Rust from its behaviour. No port of `svgnest.js`, no bundled
  third-party code. Cite SVGnest (MIT, Jack Qiao) as the algorithm source in NOTICE and docs.
- **D-03** NFP by Minkowski sums over convex decomposition (robust for concave parts, deterministic).
  Needs a reliable polygon union (the booleans `vectorcraft-pathops` already provides).
- **D-04** Reuse workspace primitives (`vectorcraft-pathops` offset/simplify/booleans, `crates/kerf`
  offset, `stencilcraft_geom` flattening/area/bounds). No new polygon dependency. Write only what is
  missing: convex decomposition and Minkowski sum.
- **D-05** Curves are flattened (default tolerance 0.1 mm, configurable) only to compute placements;
  the rigid transform is then applied to the exact path.
- **D-06** Part spacing is a fixed value in mm (default 0), independent of kerf (kerf decision is open).
- **D-07** Reproducibility is defined over seed + generation count. A time cap is only a safety valve:
  it returns the best result so far and says it fired.
- **D-08** A piece is a single shape or a rigid group that moves and turns as one block.
- **D-09** Scope is the selection, or every selectable visible shape when nothing is selected.
- **D-10** One sheet. Unplaced parts are reported, no extra sheets (multi-sheet is a later phase).

## Implemented today vs proposed (reviewed 2026-11-30 with CodeGraph + direct reads)

The CodeGraph index of `refs/stencilcraft` predates `nest_on_page` and `ShapesNest`, so those files were
read directly (`crates/layout/src/mats.rs`, `crates/engine/src/lib.rs`, `apps/stencilcraft/src/effects.rs`).

| Aspect | Implemented (`shapes.nest` / `nest_on_page`) | Proposed (SVGnest-style polygon nester) |
| --- | --- | --- |
| Part model | Axis-aligned bounding box of the (rotated) piece | The outline polygon, flattened |
| Placement | Skyline: lowest, then leftmost, per allowed angle | No-fit-polygon placement |
| Concave fit, holes, part-in-part | No (a box never goes into another's hole) | Yes (NEST-03) |
| Search | None: pieces sorted by box area, descending, one pass | Seeded genetic algorithm over order and rotation |
| Rotations | Step 1-180 deg, at most 36 angles in [0,180), about the box centre | A configured set over [0,360): a polygon is not symmetric at 180 deg |
| Piece unit | Shapes sharing `production.attach`; does not use `Document.groups` | Shape or rigid `Document.groups` group (D-08) |
| Sheet | The design page (`board`) | Must stay the page, see correction 1 |
| Not everything fits | Whole command fails, nothing moves | Place what fits and report the rest, see correction 3 |
| Result | `ShapesEdited`, one undo step, no figures | Placements, utilisation and the unplaced list |
| Determinism | Deterministic by construction | Seed + generations (D-07) |
| UI | Object > Replicate > Nesting... (spacing, rotation step); native macOS menu only | Same panel plus algorithm choice (area 4) |

What already works and stays: skyline remains the default (NEST-02), rigid `Affine` per piece through
`vector_transform` (one undo step), limits `MAX_PIECES` 10 000 and spacing 0-100 mm, Guide and hidden
shapes skipped. `layout_mats` (multi-mat for cutters) shares the packer and must not change behaviour.

### Corrections to the decisions above, found by the review

1. **Sheet (D-10)**: today `nest_on_page` packs onto the document page (`board`), not onto a mat. The
   decision should read "one sheet = the design page, as today"; mats belong to `layout_mats`.
2. **Rotations**: the current angle list assumes a box repeats every half turn. The polygon nester must
   range over [0,360).
3. **Unplaced parts**: partial placement changes the current "fail as a whole" contract of `shapes.nest`.
   Make it opt-in or version the result, so existing clients keep their behaviour (NEST-02).
4. **Piece unit (D-08)**: the existing `attach` groups and the document's `Document.groups` are two
   different things; decide how they map before planning.
5. `collect_pieces` walks `doc.layers` (visible layers). Shapes that belong to no layer, and
   operations, are not considered. Check this against the operations-first model.

## Gray areas for `discuss-phase`

1. **Where the algorithm lives.** AGENTS rule 9 says reusable algorithms SHOULD live in `craft-libs`.
   A generic nester is a candidate for its own crate there; the app keeps policy (mat, UI, commands).
2. **Port or reimplement.** MIT allows porting with attribution; a reimplementation in Rust from the
   behaviour is cleaner and avoids the bundled third-party code. Operator call.
3. **NFP method.** Orbiting versus Minkowski sums over convex decomposition; robustness on concave
   and self-touching outlines; hole handling for part-in-part.
4. **Geometry primitives.** Reuse `vectorcraft-pathops` and the kerf offsetter, or add a dependency
   (licence list, wasm-buildable, no panics).
5. **Determinism versus time cap.** A wall-clock cap breaks reproducibility. Proposal: determinism is
   defined over seed + generation limit; the time cap is a safety valve that returns the best so far
   and reports that it fired.
6. **Units of nesting.** Single shapes, groups as rigid units, or operation-aware (keep a part's
   operations together). Memberships already travel with the shape id.
7. **Sheet model.** Reuse the mat sizes of `layout`; multiple sheets and overflow reporting.
8. **Curves.** Flatten with a tolerance for placement, then apply the transform to the exact path.
9. **Command shape.** One `layout.nest` command returning placements, applied as a single undo step;
   identical from desktop, CLI and MCP (NEST-05).
10. **UI.** Where the Nest action and options live (Arrange menu, selection bar next to Select
    similar), and how utilisation and unplaced parts are shown (NEST-07). Needs a UI-spec after 9.

## Out of scope

Knife, milling, laser sweep/raster operation types, streaming and recovery.

## Test ideas (relations, not exact values)

- No overlap and spacing respected, on random and hostile outlines.
- Utilisation not worse than skyline on a fixed fixture set.
- Same seed + limits give the same placements; different seeds may differ.
- Part-in-part: a small part is placed inside a large part's hole when it fits.
- Rigid transforms only: path shape unchanged up to rotation and translation.
- A cap always returns a valid result; non-finite or huge input is rejected, not panicked on.
