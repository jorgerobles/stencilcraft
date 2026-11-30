# Roadmap: Document Organization — LaserCraft/StencilCraft

## Overview

This milestone turns StencilCraft's conflated layer/operation/shape model into an
operation-first document: geometry stored once, ordered operation layers as the
production passes, N:M membership, and a derived "Unassigned" group. From that
foundation it builds the Layer/Operations UI, per-operation laser output with
byte parity across desktop/CLI/MCP, and measurable job planning. Work lands in
`craft-libs` (document) and StencilCraft (layout, machine, engine, UI); the
`rustfactor` lab supplies prototypes and conformance vectors only.

Reliable GRBL streaming, recovery, and raster parity are a separate milestone and
are intentionally not phases of this roadmap.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Operation-First Document Model** - Geometry stored once, ordered operation layers, N:M membership, v1 migration
- [x] **Phase 2: Layer/Operations UI and Assignment** - Real Layers menu, operation-required layers, assignment and ordering UX
- [x] **Phase 2.1: Geometry/Operations Separation (INSERTED)** - Import keeps source nesting as groups; operations become first-class entities (v2 revised in place, no v3) (completed 2026-11-25)
- [x] **Phase 2.2: UI Module Decomposition (INSERTED)** - Move our Geometry/Operations/Profiles UI out of the 15,000-line `main.rs` into feature modules with no behaviour change, and write an ADR for the code that is not ours
- [ ] **Phase 3: Per-Operation Laser Output** - Power/feed/passes per operation, ordered multi-pass shapes, desktop/CLI/MCP byte parity
- [ ] **Phase 4: Job Planning and Laser Features** - 2-opt and start-point ordering with measured travel, tabs/overcut/focus
- [ ] **Phase 5: Shape Compaction (Nesting)** - Opt-in polygon nesting (no-fit-polygon placement, spacing, rotations, part-in-part, seeded GA) beside the unchanged skyline default; applied through undoable commands
- [ ] **Phase 6: Laser Sweep Fill and Raster** - Scan-line fill and image raster as per-operation output, specified from first principles (clean room); builds on Phase 3

## Phase Details

### Phase 1: Operation-First Document Model
**Goal**: A persisted document stores each shape's geometry once and expresses ordered production passes through N:M membership in operation layers, with existing v1 documents migrating intact.
**Mode:** mvp
**Depends on**: Nothing (first phase)
**Requirements**: MODEL-01, MODEL-02, MODEL-03, MODEL-04, MODEL-05, MODEL-06, MODEL-07
**Success Criteria** (what must be TRUE):
  1. A document saves and reloads with each shape's geometry stored once while that same shape appears in two ordered operation layers.
  2. Loading an existing v1 `.stencilcraft` file preserves every shape's geometry and production data and maps its former layers to operation layers.
  3. A shape with zero memberships saves, reloads, and is reported as unassigned while contributing nothing to any job.
  4. Deleting an operation layer removes its memberships and leaves all shape geometry intact and still editable.
  5. Cut, Engrave, and Score each select an operation on a layer end-to-end, and the richer `Operation` variants remain representable and round-trip.
**Plans**: 4 plans
**Wave 1**
- [x] 01-01-PLAN.md — v2 envelope + geometry-once model + v1 migration (tracer)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 01-02-PLAN.md — integration tests for the v2 round trip and tool-pass migration

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 01-03-PLAN.md — derived queries, layer deletion, pruning, validation, and canvas tests

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 01-04-PLAN.md — hostile-input coverage, full fixture migration, and 0.2.0 release metadata

### Phase 2: Layer/Operations UI and Assignment
**Goal**: Users can build an ordered operation stack in StencilCraft and assign any selection of objects to it without changing geometry.
**Mode:** mvp
**Depends on**: Phase 1
**Requirements**: UI-01, UI-02, UI-03, UI-04, UI-05, UI-06, UI-07
**Success Criteria** (what must be TRUE):
  1. User can open a Layers/Operations menu and add a layer only by choosing an operation; no layer is ever created implicitly as Cut. *(wording superseded by locked decision D-01: add-layer creates an operation-less container, operation applied afterwards via popup/palette)*
  2. User can add one or many selected objects to a layer and remove them again, and object geometry stays exactly where it was.
  3. User can reorder operation layers and see the resulting production order in the panel.
  4. User can edit a layer's colour, settings, visibility, and lock from the Layers panel and see the change reflected in the canvas.
  5. The Layers panel shows operation, colour, visibility, lock, and order per layer, object rows show their memberships, and an "Unassigned" group lists exactly the zero-membership shapes without being persisted.
**Plans**: 5 plans
**Wave 1**
- [x] 02-01-PLAN.md — publish v2 model on phase-1-v2-model, re-pin worktree, library-crate migration + compile gate (tracer)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 02-02-PLAN.md — engine/ui-egui/apps/MCP migration, engine membership/operation commands, preset catalogue

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 02-03-PLAN.md — read-only Layers tree, Pass N badges, Unassigned group, layer-colour canvas paint, inspector effective operation

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 02-04-PLAN.md — operation popup/palette assignment, Send to Layer… additive assign/remove

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 02-05-PLAN.md — drag-handle reorder with live Pass N, colour picker, visibility/lock/settings editing

**UI hint**: yes

### Phase 2.1: Geometry/Operations Separation (INSERTED)
**Goal**: Imported geometry stays untouched (source `<g>` nesting becomes document groups) and operations become distinct production entities created from a layer, group, or selection — separating geometry navigation from operation assignment.
**Mode:** mvp
**Depends on**: Phase 2 (corrects the "layer = operation" framing)
**Requirements**: GEO-01, GEO-02, GEO-03, GEO-04, GEO-05, GEO-06, GEO-07, GEO-08
**Context**: `02.1-CONTEXT.md`
**Success Criteria** (what must be TRUE):
  1. A nested SVG imports with identical group/shape nesting and zero synthesized operation layers; a preference restores the legacy semantics.
  2. The geometry panel shows the group/shape tree with enter-group/deep-select and group/ungroup.
  3. An operation is created from a layer/group/selection via the hammer, with id, icon, number, colour, and profile; a shape can belong to several operations.
  4. Geometry rows show operation tags with overflow, and assigned geometry can be filtered by operation.
  5. Bulk creation (by colour / all selected / each selected) confirms above the preference threshold (default 10).
  6. v1 documents still migrate to the revised model with no geometry or production-data loss; the unpublished v2 format is revised in place.
**Plans**: 3/3 plans complete
**Wave 1**
- [x] 02.1-01-PLAN.md — import ADR + geometry-preserving importer + legacy preference + tests

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 02.1-02-PLAN.md — model: `Document.operations` first-class, `Layer` geometry-only, engine/CLI/MCP swap (v2 revised in place; v1 migration one hop)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 02.1-03-PLAN.md — UI on operations: geometry tree, Operations panel, hammer, tags/filter, bulk+confirm

**Out of scope**: kerf redraw bug (separate PR: repaint only when not dragging); Phase 3 output; per-frame `Document::clone` latency.

### Phase 2.2: UI Module Decomposition (INSERTED)
**Goal**: The Geometry, Operations and Profiles UI that this milestone introduced lives in its own cohesive modules instead of `main.rs`, with no behaviour change, and an ADR records how to untangle the rest of `main.rs`, which is not ours.
**Mode:** mvp
**Depends on**: Phase 2.1. Best done on the UI port PR branch before that PR is opened or merged: it is our code, so moving it does not conflict with upstream.
**Requirements**: REFAC-01, REFAC-02, REFAC-03, REFAC-04, REFAC-05, REFAC-06
**Context**: `02.2-CONTEXT.md` (measured: our part is about 2,600 of 14,929 lines; `operations_panel` 620, `geometry_panel` 326)
**Success Criteria** (what must be TRUE):
  1. The panels, popovers, dialogs, row sources and keys, and bulk and Select similar logic that we added live in their own modules and no longer in `main.rs`.
  2. `cargo test`, `cargo clippy -D warnings` and `cargo fmt --check` give the same results as before; no test is deleted or weakened; the Gherkin runner passes the same 51 of 55 scenarios.
  3. The kittest harness and `specs.rs` import what they use and no longer depend on a glob import of the crate root.
  4. `docs/adr/0002-ui-module-structure.md` records the state of the code that is not ours, a target module map, an extraction order, the risks, and the trigger for a library-crate split, and changes no code.
  5. `AGENTS.md` (Layout) and `docs/development.md` describe the new modules.
**Plans**: 11 plans, strictly sequential (one worktree; the move plans share `main.rs`). Method: `02.2-MOVE-PROTOCOL.md`; verification helper `verify-move.sh`; map `02.2-VALIDATION.md`. Baseline is red (4 Gherkin scenarios, clippy lints), so acceptance is "identical to the saved baseline". Phases 3, 5 and 6 must branch from the UI port branch only after Phase 2.2 is complete (their plans cite the new module files).

**Wave 1**
- [ ] 02.2-01-PLAN.md — lint commits for code we wrote (specs.rs, ui-egui if ours) and the saved baseline

**Wave 2**
- [ ] 02.2-02-PLAN.md — move the kittest harness to `ui_e2e.rs`, then row keys/sources/drag payloads to `rows.rs`

**Wave 3**
- [ ] 02.2-03-PLAN.md — move `operation_actions.rs` (incl. `select_exact`), then `bulk.rs`

**Wave 4**
- [ ] 02.2-04-PLAN.md — move `profiles_panel.rs` (with import/export), then `profile_popovers.rs`

**Wave 5**
- [ ] 02.2-05-PLAN.md — move `operation_popovers.rs` (with `colour_picker_body`), then `geometry_panel.rs`

**Wave 6**
- [ ] 02.2-06-PLAN.md — move `operations_panel.rs` (largest, ~640 lines) and audit REFAC-01

**Wave 7**
- [ ] 02.2-07-PLAN.md — named imports in `specs.rs`/`ui_e2e.rs` (REFAC-03); misplaced comment fix

**Wave 8**
- [ ] 02.2-08-PLAN.md — split `geometry_panel` into named steps (REFAC-05)

**Wave 9**
- [ ] 02.2-09-PLAN.md — split `operations_panel` into named steps, two commits (REFAC-05)

**Wave 10**
- [ ] 02.2-10-PLAN.md — ADR 0002 for the code that is not ours (REFAC-04)

**Wave 11**
- [ ] 02.2-11-PLAN.md — AGENTS.md Layout, development.md, specs pointers, phase gate vs baseline (REFAC-06)

### Phase 3: Per-Operation Laser Output
**Goal**: A persisted job emits laser G-code per operation — power, feed, and passes — with the same shape cut in multiple ordered passes and identical bytes from every surface.
**Mode:** mvp
**Depends on**: Phase 2.1
**Requirements**: OUT-01, OUT-02, OUT-03, OUT-04, OUT-05, OUT-06, OUT-07
**Success Criteria** (what must be TRUE):
  1. A job containing Cut, Engrave, and Score layers emits each operation's own power, feed, and pass count in the G-code.
  2. A shape assigned to both an Engrave and a Cut layer emits two ordered passes over the same geometry.
  3. The same persisted job exported from desktop, CLI, and MCP produces byte-identical G-code.
  4. Reopening a saved job and re-exporting reproduces the same operation order and identical bytes.
  5. A job containing unassigned shapes emits none of their geometry.
  6. Emission is organised by tool and strategy: a Score (creaser) operation is not emitted as a laser pass by accident, and adding a strategy to a tool does not touch the other strategies.
  7. Creating a profile, by hand or by extraction, reuses an existing tool/strategy definition when one matches and never duplicates it.
**Plans**: 10 plans (revised 2026-11-30 for OUT-06 and OUT-07, plan-check iteration 1; see `03-REVISION.md`; original lab plans kept in `superseded/`)
**Wave 1**
- [ ] 03-01-PLAN.md — ungated groundwork: verified git recipe, phase branch, ADR stub

**Wave 2** *(blocked on 03-01)*
- [ ] 03-02-PLAN.md — pure tool/strategy dispatch crate `crates/dispatch` (std only, TDD)
- [ ] 03-03-PLAN.md — profile definitions, dedupe by (definition, settings), lenient prefs load and safe migration (OUT-07 data)
- [ ] 03-10-PLAN.md — blocking operator decisions (repository ownership; operations whose tool has no driver) + ADR 0003 (non-autonomous)

**Wave 3** *(03-04 blocked on 03-10; 03-08 blocked on 03-03)*
- [ ] 03-04-PLAN.md — craft-libs `Writer::set_passes` from craft-libs main (craft-libs PR; patch kept outside the repo)
- [ ] 03-08-PLAN.md — Profiles panel: create a profile by choosing an existing definition, tool/strategy on rows (OUT-07 UI)

**Wave 4** *(blocked on 03-02, 03-04, 03-10)*
- [ ] 03-05-PLAN.md — tracer: Laser tool + strategies through the dispatch, per-operation power/feed/passes, driverless tools per ADR policy (OUT-01, 02, 05, 06)

**Wave 5** *(blocked on 03-05)*
- [ ] 03-06-PLAN.md — desktop, CLI and MCP on `export_report`, three-surface byte parity, warnings surfaced (OUT-03)
- [ ] 03-07-PLAN.md — save/reload/re-export round trip, hostile settings, requirement coverage, docs (OUT-04)

**Wave 6** *(blocked on all above; non-autonomous)*
- [ ] 03-09-PLAN.md — craft-libs PR merge (operator), rev bump PR from main, full CI gate

### Phase 4: Job Planning and Laser Features
**Goal**: Job ordering measurably reduces travel while laser-specific features — tabs, overcut, and focus/Z — are represented and emitted.
**Mode:** mvp
**Depends on**: Phase 3
**Requirements**: PLAN-01, PLAN-02, PLAN-03
**Success Criteria** (what must be TRUE):
  1. The orderer applies 2-opt with start-point selection, and a regression test on a fixed job reports lower travel distance than the greedy baseline.
  2. A laser job configured with tabs and overcut emits them at the configured positions in the G-code.
  3. Focus/Z height is configurable per operation and emitted per pass in the job output.
**Plans**: TBD

### Phase 5: Shape Compaction (Nesting)
**Goal**: A user can compact selected shapes onto a sheet with an opt-in polygon nester that saves more material than the skyline packer, bounded in time, reproducible from a seed, and applied as an undoable set of rigid transforms that leaves operations and memberships untouched.
**Mode:** mvp
**Depends on**: Phase 2.1 (geometry and groups). Independent of Phases 3 and 4: it touches the layout crate and one new engine command, not the output pipeline.
**Requirements**: NEST-01, NEST-02, NEST-03, NEST-04, NEST-05, NEST-06, NEST-07
**Context**: `05-CONTEXT.md` (SVGnest is MIT, verified 2026-11-30; algorithm source and bundled third-party code are research items)
**Success Criteria** (what must be TRUE):
  1. With nesting off, the layout output is byte-identical to today's skyline output.
  2. On a fixed fixture the polygon nester places the parts on no more sheet area than skyline does, with no overlap and the configured spacing between parts.
  3. A part can sit inside a hole of another part when it fits, and the placement report says so.
  4. The same input, seed and limits give the same placements; a time or generation cap always returns the best result so far.
  5. Applying a nest is one undo step, moves shapes rigidly (rotation steps, translation), and leaves operations, memberships and geometry intact.
  6. Desktop, CLI and MCP produce the same placements for the same job.
**Plans**: 10 plans
**Wave 1**
- [ ] 05-01-PLAN.md — Branch/worktree off upstream main, crates/nest scaffold, lattice + RNG, test helpers, benchmark spike
**Wave 2**
- [ ] 05-02-PLAN.md — Region builder, caps from spike, assumptions doc (autonomous)
- [ ] 05-03-PLAN.md — Exact integer predicates, convex Minkowski sum, convex decomposition
**Wave 3**
- [ ] 05-10-PLAN.md — Assumption gate: confirm or revise A-Q1..A-Q10, plus an explicit operator answer on A-D13 (checkpoints; 05-06 onward depend on it)
- [ ] 05-04-PLAN.md — Tracer: NFP placement with exact verifier, part-in-part, `nest::run` greedy
**Wave 4**
- [ ] 05-05-PLAN.md — Seeded GA, determinism, caps, time valve, end-to-end run_bench
**Wave 5**
- [ ] 05-06-PLAN.md — Document adapter: blocks, flatten + spacing, outside shelf, skyline baseline, interlock-beats-skyline proofs (needs 05-05)
**Wave 6**
- [ ] 05-07-PLAN.md — `shapes.nest` extension, `Effect::ShapesNested`, NEST-02 golden proof, undo, parity
**Wave 7**
- [ ] 05-08-PLAN.md — Nesting panel selector + status text, MCP text, docs
**Wave 8**
- [ ] 05-09-PLAN.md — Hostile-input sweep, full CI gate, benchmark record

### Phase 6: Laser Sweep Fill and Raster
**Goal**: An Engrave operation can fill its regions with parallel laser scan lines, and an image can be burned by a raster scan with threshold, dither or grayscale power, both emitted through the per-operation output pipeline with identical bytes from desktop, CLI and MCP.
**Mode:** mvp
**Depends on**: Phase 3 (per-operation laser output). Needs a craft-libs change for operation parameters and an image-carrying operation, see `06-CONTEXT.md` D-04, D-05.
**Requirements**: SWEEP-01, SWEEP-02, SWEEP-03, SWEEP-04, SWEEP-05, SWEEP-06, RASTER-01, RASTER-02, RASTER-03, RASTER-04, RASTER-05
**Spec**: `06-SPEC.md` (behaviour, first principles, no AGPL source read)
**Success Criteria** (what must be TRUE):
  1. A closed shape with a hole, filled at a given interval and angle, emits strokes that stay inside the region, cover it within half an interval, and skip the hole.
  2. With serpentine on, consecutive scan lines run in opposite directions, and overscan moves are laser-off and lie outside the region.
  3. A checkerboard image burns runs whose lengths equal the cell size within one pixel, an all-white image emits no laser-on move, and grayscale energy grows with darkness.
  4. The fill and raster parameters round-trip through save and reload, and an older document loads unchanged.
  5. The same persisted job exported from desktop, CLI and MCP is byte-identical.
  6. Hostile images, non-finite or out-of-range parameters and oversized scan grids are errors, never panics or hangs.
**Plans**: 10 plans (sweep and raster are strategies registered on the Phase 3 tool/strategy dispatch; see `06-VALIDATION.md`; D-11 ownership is assumption A as in Phase 3)
**Wave 0**
- [ ] 06-01-PLAN.md — PR A branch and worktree; pure `crates/scan` scaffold, caps, test harness, provenance (SWEEP-06, RASTER-05)
- [ ] 06-02-PLAN.md — craft-libs PR: `Writer::scan_line` / `ScanMove` (merges after Phase 3's `Writer::set_passes`, 03-04) (SWEEP-02, RASTER-02)

**Wave 1**
- [ ] 06-03-PLAN.md — sweep fill algorithm (SWEEP-01, 02, 03, 06)
- [ ] 06-04-PLAN.md — raster algorithm (RASTER-01, 02, 05)
- [ ] 06-05-PLAN.md — craft-libs PR: strategy override, fill/raster settings, image members; gated on the operations model being on craft-libs main (SWEEP-04, RASTER-03)

**Wave 2** *(blocked on 06-02, 06-05 and Phase 3 plans 03-02, 03-04, 03-05, 03-09; non-autonomous)*
- [ ] 06-06-PLAN.md — gates by Phase 3 plan, craft-libs rev bump PR

**Wave 3** *(blocked on 06-06, 06-03, 03-02, 03-05)*
- [ ] 06-07-PLAN.md — Fill body = sweep, registered on the Phase 3 Laser driver; end to end through `export_report`

**Wave 4**
- [ ] 06-08-PLAN.md — Raster strategy registered on the Laser driver, image members, hostile images

**Wave 5** *(non-autonomous: visual check)*
- [ ] 06-09-PLAN.md — three-surface parity for fill and raster, popover sections, docs and provenance

**Wave 6**
- [ ] 06-10-PLAN.md — Fill and Raster in the profile definitions (OUT-07 extension)

## Next Milestone (Not in This Roadmap)

The following requirements are deferred to a separate GSD milestone after this
document-organization product ships:

- **STREAM-01..04**: byte-accurate GRBL in-flight window, `GcodeProtocol` integration, pause/resume/abort, mock transport.
- **RECOVERY-01..02**: durable checkpoint, beam-safe resume after reconnect.

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 2.1 → 2.2 → 3 → 4, with Phase 2.2 done on the UI port branch before that PR opens and ahead of the UI work in Phases 5 and 6, and with Phase 5 able to run alongside 3 and 4
(Phase 3 depends on the model from Phase 2.1; Phase 5 needs only the geometry model, so it can start now.)

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Operation-First Document Model | 4/4 | Complete | 2026-11-24 |
| 2. Layer/Operations UI and Assignment | 5/5 | Complete | 2026-11-24 |
| 2.1. Geometry/Operations Separation (INSERTED) | 3/3 | Complete    | 2026-11-25 |
| 2.2. UI Module Decomposition (INSERTED) | 11/11 | Complete | 2026-11-30 |
| 3. Per-Operation Laser Output | 0/10 | Replanned (OUT-06, OUT-07 added) | - |
| 4. Job Planning and Laser Features | 0/TBD | Not started | - |
| 5. Shape Compaction (Nesting) | 0/TBD | Context captured | - |
| 6. Laser Sweep Fill and Raster | 0/TBD | Spec and context written | - |
