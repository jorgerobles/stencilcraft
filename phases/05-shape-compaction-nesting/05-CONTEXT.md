# Phase 5: Shape Compaction (Nesting) - Context

**Gathered:** 2026-11-30
**Status:** Ready for planning
**Triage:** `phase`. Gates: discuss done, research next (NFP/Minkowski robustness, convex decomposition,
GA parameters), UI-spec small (one panel), plan-check yes. Runs alongside Phases 3 and 4: it needs the
geometry model, not the output pipeline.

<domain>
## Phase Boundary

Compact selected shapes onto the design page with an opt-in polygon nester based on the SVGnest
algorithm (MIT), bounded and reproducible, applied as one undoable set of rigid transforms. Skyline
stays the default and unchanged. Operations, memberships and geometry are never touched; only
positions and rotations change.

Out of scope: knife, milling, LaserWeb-style operation types (sweep fill, inside/outside cut, raster),
streaming and recovery, multiple sheets, kerf-derived spacing.
</domain>

<decisions>
## Implementation Decisions

### Origin and licence
- **D-01** New workspace crate `crates/nest` in StencilCraft (no egui, wasm-buildable), API designed to
  be upstreamed to craft-libs later. Not in craft-libs now, not inside `crates/layout`.
- **D-02** Reimplement in Rust from the algorithm's behaviour; no port of `svgnest.js`, no bundled
  third-party code. Cite SVGnest (MIT, Copyright (c) 2015 Jack Qiao) as the algorithm source in NOTICE and docs.

### Geometry core
- **D-03** No-fit polygons by Minkowski sums over convex decomposition (robust for concave parts,
  deterministic). Needs a reliable polygon union.
- **D-04** Reuse workspace primitives: `vectorcraft-pathops` (offset, simplify, booleans), `crates/kerf`
  offset, `stencilcraft_geom` (flattening, signed area, bounds). No new polygon dependency; write only
  convex decomposition and the Minkowski sum.
- **D-05** Curves are flattened (default tolerance 0.1 mm, configurable) only to compute placements; the
  rigid transform is then applied to the exact path.
- **D-06** Part spacing is a fixed value in mm (default 0), independent of kerf (kerf decision is open).

### Search and units
- **D-07** Reproducibility is defined over seed + generation count. A time cap is only a safety valve:
  it returns the best result so far and reports that it fired.
- **D-08** Rotations range over [0, 360); the set is configurable.
- **D-09** A piece is a single shape or a rigid block. Both a `Document.groups` group and a set of
  shapes sharing `production.attach` move and turn as one block.
- **D-10** Scope is the selection, or every selectable visible shape when nothing is selected.
- **D-11** One sheet, and it is the **design page** (`board`), as `nest_on_page` does today. Mats stay
  with `layout_mats` and are not changed. Multiple sheets are a later phase.

### Command and UI
- **D-12** Extend `shapes.nest` with optional fields (algorithm, seed, generations, allowed rotations).
  Without them it behaves exactly as today (NEST-02); MCP and CLI clients do not change.
- **D-13** The algorithm choice lives in the existing Object > Replicate > Nesting... panel: a
  Skyline / Polygon selector, and seed and generations in polygon mode. No new action in the selection bar.
- **D-14** Parts that do not fit: the ones that fit are placed on the sheet and the rest are left
  **outside the sheet** (operator's wording: "las que no caben las deja fuera del mat"), in one undo
  step, with the utilisation and the list of parts left outside in the result and the status bar.
  - Assumed here, to confirm in planning: the parts outside are stacked beside the sheet's edge without
    overlapping each other, so they stay visible; this behaviour belongs to the polygon mode, and the
    skyline keeps failing as a whole unless the client opts in, to protect NEST-02.

### Claude's Discretion
- GA defaults (population, generations), the default rotation set, convex-decomposition method, and the
  exact layout of the parts left outside the sheet.
</decisions>

<specifics>
## Specific Ideas

- "Usando el algoritmo de svgnest, que es MIT" - the algorithm is the reference; the code is ours.
- The nesting that exists already is a box packer; the point of this phase is contour-level compaction
  (concave fit, part-in-part), which a box packer cannot do.
</specifics>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project plan
- `.planning/ROADMAP.md` - Phase 5 goal and success criteria.
- `.planning/REQUIREMENTS.md` - NEST-01..07.
- `.planning/phases/05-shape-compaction-nesting/05-DISCUSSION-LOG.md` - audit trail of this discussion (not an input to planning).

### Existing nesting in the app (to extend, not duplicate)
- `crates/layout/src/mats.rs` - `nest_on_page`, `layout_mats`, `Packer`, `skyline_fit`, `angles`, `collect_pieces`.
- `crates/engine/src/lib.rs` - `Command::ShapesNest` (`shapes.nest`), its handler and the `nesting_packs_the_selection_onto_the_page_in_one_step` test.
- `apps/stencilcraft/src/effects.rs` - `EffectKind::Nesting`, the panel fields.
- `apps/stencilcraft/src/menus.rs` - Object > Replicate > Nesting... entry.
- `docs/mcp.md` - the `shapes.nest` tool and its automation contract.

### Rules that bind the work
- `AGENTS.md` rules 9 (reusable code), 13 (no panics), 14 (commands, automation parity), 23-26 (clean room, provenance, licences), 27-29 (tests).
- SVGnest: https://github.com/Jack000/SVGnest, `LICENSE.txt` (MIT). Its `util/` third-party code was NOT checked and must not be copied.
</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `stencilcraft_geom`: path flattening, signed area, bounds.
- `vectorcraft-pathops`: `offset_path` (joins, miter), simplify, the booleans used by Weld.
- `crates/kerf`: closed-polygon offset.
- `Engine::vector_transform`: applies a rigid map to shapes as one undo step; `shapes.nest` already uses it.

### Established Patterns
- Every behaviour is a `Command` variant with serde-tagged parameters and tests; the panel reads the same command (`EffectDef { command: "shapes.nest", fields }`).
- Operations and memberships are keyed by shape id, so a rigid move never touches them.

### Integration Points
- `nest_on_page` returns `Vec<(Vec<u64>, Affine)>`; the new nester should return the same shape of result so the command handler stays small.
- `crates/layout` skyline and `layout_mats` must not change behaviour.

### Implemented today vs proposed (reviewed 2026-11-30 with CodeGraph + direct reads)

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

#### Corrections found by the review (already reflected in the decisions above)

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

</code_context>

<deferred>
## Deferred Ideas

- Multiple sheets and overflow to new sheets - later phase.
- Spacing derived from the operations' kerf - after the kerf decision (per operation recommended).
- Operation-aware nesting (keep a part's operations together) - not needed: memberships follow the shape id.
- LaserWeb-style operation types (sweep fill, inside/outside cut, raster) via first-principles specs - separate phase.
- Menu bar visibility on macOS (menus live only in the OS menu bar) - separate task; affects how the Nesting panel is found.
- Making the menu-less entry points discoverable (Nest action in the selection bar) - revisit after the menu question.
</deferred>

---

*Phase: 05-shape-compaction-nesting*
*Context gathered: 2026-11-30*
