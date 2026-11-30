# Requirements: Document Organization — LaserCraft/StencilCraft

**Defined:** 2026-11-24
**Core Value:** A persisted laser document can express ordered operations per object/layer and produce per-operation output identically from desktop, CLI, and MCP.

## v1 Requirements

### Document Model

- [x] **MODEL-01**: Document stores shape geometry once, independently of operation layers.
- [x] **MODEL-02**: An operation layer carries an `Operation`, production settings, colour, visibility, lock, and order.
- [x] **MODEL-03**: A shape can belong to zero, one, or many operation layers; the same shape can take part in multiple ordered passes.
- [x] **MODEL-04**: Existing `.stencilcraft` v1 documents migrate without geometry or production-data loss.
- [x] **MODEL-05**: Shapes with no operation membership remain valid, are shown as "Unassigned", and are excluded from jobs by default.
- [x] **MODEL-06**: `Operation` covers at least Cut, Engrave, and Score end-to-end; the existing richer operation variants remain representable.
- [x] **MODEL-07**: Deleting an operation layer removes memberships, never shape geometry.

### Layer and Assignment UI

- [x] **UI-01**: StencilCraft exposes a Layer/Operations menu and an add-layer flow that requires an operation.
- [x] **UI-02**: Creating a custom layer never silently defaults to `Cut`; the chosen operation is visible and editable.
- [x] **UI-03**: Users can add or remove one or many selected objects from a layer without moving their geometry.
- [x] **UI-04**: Users can reorder operation layers and see their production order.
- [x] **UI-05**: Users can edit layer colour, settings, visibility, and lock from the Layers panel.
- [x] **UI-06**: Object rows show their operation memberships; "Unassigned" is a derived group, not a persisted layer.
- [x] **UI-07**: Selecting a layer or object shows the effective operation and its source in the inspector.

### Geometry and Operations Separation (Phase 2.1)

- [x] **GEO-01**: Importing SVG/DXF preserves source `<g>` nesting as document groups; no operation layers are synthesized from source styling by default.
- [x] **GEO-02**: Source styling becomes non-binding import hints surfaced for user confirmation, never applied silently.
- [x] **GEO-03**: A preference (`import_legacy_style_operations`, default off) reproduces the legacy import semantics for one release.
- [x] **GEO-04**: The geometry panel shows the group/shape tree with enter-group/deep-select and group/ungroup.
- [x] **GEO-05**: Operations are first-class entities with stable id, icon, number, colour, and baked profile; an operation is created from a layer, group, or selection ("hammer"), and a shape may belong to several operations.
- [x] **GEO-06**: Geometry rows show operation tags (id + colour) with a `…` overflow; a view-only filter hides/shows geometry by operation assignment.
- [x] **GEO-07**: Bulk creation supports by-colour / all-selected / each-selected, with a confirmation above a preference threshold (default 10).
- [x] **GEO-08**: v1 documents still migrate to the revised first-class-operation model; the unpublished v2 format is revised in place (no v3, no v2 migration).

### UI Module Decomposition (Phase 2.2)

- [x] **REFAC-01**: The Geometry, Operations and Profiles panels, their popovers and dialogs, and the row sources, keys and drag payloads introduced by this milestone each live in their own module, with an explicit `pub(crate)` surface.
- [x] **REFAC-02**: Behaviour is unchanged: the same tests and Gherkin scenarios pass, none is deleted or weakened, and the moves are one per commit.
- [x] **REFAC-03**: Our tests move with the code they cover; `specs.rs` and the kittest harness no longer depend on a glob import of the crate root.
- [x] **REFAC-04**: `docs/adr/0002-ui-module-structure.md` documents the state of the code that is not ours, a target module map, an extraction order, the risks and the trigger for a library-crate split, with no code change.
- [x] **REFAC-05**: Our long functions (`operations_panel`, `geometry_panel`) are split into named steps in commits separate from the moves.
- [x] **REFAC-06**: `AGENTS.md` (Layout) and `docs/development.md` describe the new modules.

### Laser Output

- [ ] **OUT-01**: Layout and G-code emit per-operation power, feed, and passes.
- [ ] **OUT-02**: A shape assigned to two operation layers emits two ordered passes (for example Engrave then Cut).
- [ ] **OUT-03**: Desktop, CLI, and MCP produce byte-identical output for the same persisted job.
- [ ] **OUT-04**: Reopening a job reproduces the same operation order and output bytes.
- [ ] **OUT-05**: Unassigned shapes are absent from emitted jobs unless the user explicitly assigns them.
- [ ] **OUT-06**: An operation is a tool (the physical process: laser, pen, creaser, punch, print) plus a strategy (how the tool covers the geometry: line, fill, kiss cut, perforate, drill, ...) plus parameters, and output is organised along those two axes: the tool decides the machine dialect and power mode, the strategy decides the strokes. Cut, Engrave and Score no longer share one code path by accident.
- [ ] **OUT-07**: Profiles are built from a tool and a strategy. Creating a profile (explicitly, or by extracting profiles from operations) reuses an existing tool/strategy definition when one matches, instead of duplicating it, and a profile can be created by choosing an existing one.

### Shape Compaction (Phase 5)

- [ ] **NEST-01**: An opt-in polygon nester places parts by no-fit-polygon placement with a configurable part spacing and a set of allowed rotations; parts never overlap.
- [ ] **NEST-02**: Skyline nesting stays the default and its output is unchanged when the polygon nester is off.
- [ ] **NEST-03**: A part can be placed inside a hole of another part when it fits (part-in-part).
- [ ] **NEST-04**: The search is a seeded genetic algorithm bounded by time and generations; the same input, seed and limits give the same placements, and a cap returns the best result so far.
- [ ] **NEST-05**: A nest is applied through registered commands as one undo step, identical from desktop, CLI and MCP.
- [ ] **NEST-06**: Nesting only moves shapes rigidly; geometry, operations and memberships are untouched.
- [ ] **NEST-07**: The UI offers a Nest action with its options and shows the sheet utilisation and any part that did not fit.

### Sweep Fill and Raster (Phase 6)

- [ ] **SWEEP-01**: An Engrave operation fills a region with parallel scan lines at a configured interval and angle, clipped to the region under the even-odd rule, in a deterministic order.
- [ ] **SWEEP-02**: Scan lines can alternate direction (serpentine) and carry an overscan run-up and run-out with the laser off.
- [ ] **SWEEP-03**: An optional second family at 90 degrees (cross hatch) is emitted after the first.
- [ ] **SWEEP-04**: The fill parameters are stored with the operation, round-trip through save and reload, and older documents load unchanged.
- [ ] **SWEEP-05**: Sweep output goes through the per-operation pipeline and is byte-identical from desktop, CLI and MCP.
- [ ] **SWEEP-06**: Invalid, non-finite or out-of-range parameters and oversized regions are errors, never panics or hangs.
- [ ] **RASTER-01**: An image burns by scan lines at a configured interval with threshold, dither or grayscale power, with invert.
- [ ] **RASTER-02**: Consecutive pixels of equal power merge into one run; white pixels are rapid laser-off moves; lines alternate direction and carry overscan.
- [ ] **RASTER-03**: A raster operation names an image through the document model, and its parameters round-trip.
- [ ] **RASTER-04**: Raster output goes through the per-operation pipeline and is byte-identical from desktop, CLI and MCP.
- [ ] **RASTER-05**: Hostile images, invalid parameters and oversized scan grids are errors, never panics or hangs; fixtures are generated in code.

### Planning

- [ ] **PLAN-01**: The job orderer supports 2-opt and start-point selection.
- [ ] **PLAN-02**: A travel-distance regression test measures the ordering improvement.
- [ ] **PLAN-03**: Tabs, overcut, and focus/Z are represented and emitted for laser jobs.

## v2 Requirements

Deferred to a separate GSD milestone after the document-organization product ships.

### Streaming

- **STREAM-01**: `craft-gcode` provides a byte-accurate in-flight window.
- **STREAM-02**: `GcodeProtocol` uses the window instead of one-line-per-`ok`.
- **STREAM-03**: A session state machine supports pause, resume, and abort with beam off.
- **STREAM-04**: Mock-transport tests cover acknowledgement, errors, pause, resume, and abort.

### Recovery

- **RECOVERY-01**: A job checkpoint records the completed line index.
- **RECOVERY-02**: Reconnect resumes without re-cutting completed geometry and keeps the beam off until safe.


### Tangential Knife (M3)

- **KNIFE-01**: Tangent-orientation planner with lift/plunge and corner rules.
- **KNIFE-02**: Drag-knife output remains unchanged; golden vectors cover corners, arcs, and closed contours.

### Milling (M4)

- **MILL-01**: 2.5D profile milling with Z depth passes, work origin, spindle control, ramp entry, tabs, and tool changes.
- **MILL-02**: Pocketing only after profiles are proven.

## Out of Scope

| Feature | Reason |
|---------|--------|
| New editor, document format, UI fork, or app shell | Work must land in StencilCraft/craft-libs, not a fourth app. |
| Duplicate G-code writer, IR, machine stack, or transport | Reuse shared upstream crates. |
| AGPL/GPL translation | Licensing boundary. |
| Writes into VectorCraft documents | StencilCraft consumes VectorCraft; it does not write back. |
| General multi-firmware server | GRBL-class lasers first. |
| Persisted "Unassigned" layer | It is a derived UI group, not a production layer; persisting it risks accidental export. |
| Knife and milling in this milestone | Parked as M3–M4; they must not distort the laser operation model. Nesting moved into Phase 5. |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| MODEL-01 | Phase 1 | Complete |
| MODEL-02 | Phase 1 | Complete |
| MODEL-03 | Phase 1 | Complete |
| MODEL-04 | Phase 1 | Complete |
| MODEL-05 | Phase 1 | Complete |
| MODEL-06 | Phase 1 | Complete |
| MODEL-07 | Phase 1 | Complete |
| UI-01 | Phase 2 | Complete |
| UI-02 | Phase 2 | Complete |
| UI-03 | Phase 2 | Complete |
| UI-04 | Phase 2 | Complete |
| UI-05 | Phase 2 | Complete |
| UI-06 | Phase 2 | Complete |
| UI-07 | Phase 2 | Complete |
| GEO-01 | Phase 2.1 | Complete |
| GEO-02 | Phase 2.1 | Complete |
| GEO-03 | Phase 2.1 | Complete |
| GEO-04 | Phase 2.1 | Complete |
| GEO-05 | Phase 2.1 | Complete |
| GEO-06 | Phase 2.1 | Complete |
| GEO-07 | Phase 2.1 | Complete |
| GEO-08 | Phase 2.1 | Complete |
| REFAC-01 | Phase 2.2 | Complete |
| REFAC-02 | Phase 2.2 | Complete |
| REFAC-03 | Phase 2.2 | Complete |
| REFAC-04 | Phase 2.2 | Complete |
| REFAC-05 | Phase 2.2 | Complete |
| REFAC-06 | Phase 2.2 | Complete |
| OUT-01 | Phase 3 | Pending |
| OUT-02 | Phase 3 | Pending |
| OUT-03 | Phase 3 | Pending |
| OUT-04 | Phase 3 | Pending |
| OUT-05 | Phase 3 | Pending |
| OUT-06 | Phase 3 | Pending |
| OUT-07 | Phase 3 | Pending |
| PLAN-01 | Phase 4 | Pending |
| PLAN-02 | Phase 4 | Pending |
| PLAN-03 | Phase 4 | Pending |
| NEST-01 | Phase 5 | Pending |
| NEST-02 | Phase 5 | Pending |
| NEST-03 | Phase 5 | Pending |
| NEST-04 | Phase 5 | Pending |
| NEST-05 | Phase 5 | Pending |
| NEST-06 | Phase 5 | Pending |
| NEST-07 | Phase 5 | Pending |
| SWEEP-01 | Phase 6 | Pending |
| SWEEP-02 | Phase 6 | Pending |
| SWEEP-03 | Phase 6 | Pending |
| SWEEP-04 | Phase 6 | Pending |
| SWEEP-05 | Phase 6 | Pending |
| SWEEP-06 | Phase 6 | Pending |
| RASTER-01 | Phase 6 | Pending |
| RASTER-02 | Phase 6 | Pending |
| RASTER-03 | Phase 6 | Pending |
| RASTER-04 | Phase 6 | Pending |
| RASTER-05 | Phase 6 | Pending |

**Coverage:**
- v1 requirements: 56 total
- Mapped to phases: 56
- Unmapped: 0 ✓

---
*Requirements defined: 2026-11-24*
*Last updated: 2026-11-30: Phases 1-2.1 marked complete; nesting (NEST-01..07) pulled into Phase 5*
