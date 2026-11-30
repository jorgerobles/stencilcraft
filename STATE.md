---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: executing
stopped_at: Phase 5 context gathered
last_updated: "2026-11-30T15:02:37.737Z"
last_activity: 2026-11-25 — Phase 02.1 complete, transitioned to Phase 03
progress:
  total_phases: 8
  completed_phases: 3
  total_plans: 15
  completed_plans: 12
  percent: 50
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-11-24)

**Core value:** A persisted laser document can express ordered operations per object/layer and produce per-operation output identically from desktop, CLI, and MCP.
**Current focus:** Phase 3 (Per-Operation Laser Output) is next in sequence; Phase 5 (Shape Compaction) has been opened in parallel and has its context captured.

Note: the repo-root `ROADMAP.md` is StencilCraft's own product roadmap. This
file's roadmap is `.planning/ROADMAP.md` (the current GSD milestone plan:
document organization). Streaming, recovery, and raster are the next milestone.

## Current Position

Phase: 03 — Per-Operation Laser Output
Plans: 5 of 5 complete (Phase 2); 3 planned (Phase 2.1)
Status: Ready to execute
Last activity: 2026-11-25 — Phase 02.1 complete, transitioned to Phase 03

Next: Phase 2.1 Wave 1 (02.1-01 import ADR + geometry-preserving importer)

Progress: [██████░░░░] 60%

## Performance Metrics

**Velocity:**

- Total plans completed: 12
- Average duration: —
- Total execution time: —

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 1. Operation-First Document Model | 4 | 4 | — |
| 2. Layer/Operations UI and Assignment | 5 | 5 | — |
| 2.1. Geometry/Operations Separation | 0 | 3 | — |
| 02.1 | 3 | - | - |

**Recent Trend:**

- Last 5 plans: —
- Trend: —

*Updated after each plan completion*

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- Geometry stored once; operation layers reference shapes (N:M), replacing `Layer.shapes: Vec<Shape>`.
- Direct object operation is represented as a one-shape layer — no new per-shape operation ownership.
- "Unassigned" is a derived UI group, never persisted and never emitted.
- Document changes go to `craft-libs`; development pins a local branch via `[patch]`.
- Current milestone is document organization (phases 1–4); streaming/recovery/raster are the next milestone.
- Phase 2.1 (inserted): import preserves `<g>` nesting as groups; styling is a hint (ADR 0001), legacy mode behind `import_legacy_style_operations`.
- Phase 2.1 (inserted): operations are separated from geometry — `Document.operations` first-class, `Layer` geometry-only; unpublished v2 revised in place, v1 migrates in one hop.
- Bulk-create confirmation is preference-driven (`bulk_confirm_threshold`, default 10).
- Quick task `261127-pfl` (2026-11-27): operations/profiles link UX wave landed — profile `id`/colour, Photoshop link glyph, compact palette, member move/Shift-copy (`OperationMoveMembers`), profile columns/counter/footer icons and the differing-settings dialog; 49 Gherkin scenarios green. Docs in `OPERATIONS-LAYERS-REQUIREMENTS.md`, `locators.md`, `GAPS.md`, `ROADMAP.md`.
- Follow-up (2026-11-27): profile colours were parsed as decimal, so every `#rrggbb` fell back to grey. Fixed to `from_str_radix(hex, 16)` with a 6-char guard and per-kind fallback; profiles now share the operation colour popup (`ColorTarget`) and a committed colour recolours linked operations, row wells and the canvas. Visual gate captured; `cargo test -p stencilcraft` 79 green, clippy/fmt/layers clean (only pre-existing `stencilcraft-import` tests fail under `xtask ci`).

### Pending Todos

- [ ] `261128-arg` — Draft PR [#143](https://github.com/dylanmtaylor/stencilcraft/pull/143) opened from `fork/feature/operations-first` to `upstream/main`; branch is 32 commits, `CONFLICTING`, not rebased. PR #142 (`planning`) was closed as superseded. Next: rebase onto `origin/main` (`827f38e`), resolve the operation-first conflicts, then add executable reach/spec/gap/UI-evidence gates. Plan: `.planning/quick/261128-arg-artcraft-spec-ui-gates/261128-arg-PLAN.md`; impact: `261128-arg-REBASE-IMPACT.md`.

### Blockers/Concerns

- Cross-repo `[patch]` must be replaced by an upstreamable craft-libs revision before PR.
- `ShapeProduction.operation` users (layout grouping, `ShapesSetStyle`) need a migration path that does not silently drop per-shape overrides.
- Root `ROADMAP.md` and `docs/gaps.md` must move with any shipped StencilCraft behaviour.

### Quick Tasks Completed

| # | Description | Date | Commit | Status | Directory |
|---|-------------|------|--------|--------|-----------|
| 1 | Restore former Geometry/Operations/Profiles dock after upstream rebase | 2026-11-29 | `1012bc2` | complete (Gherkin harness deferred) | [261129-ui-parity](./quick/261129-ui-parity/) |
| 2 | Editable operation names (pencil/F2, kind follows name) + non-operable double-click highlight | 2026-11-30 | `b6e809b` | complete | [261130-co6](./quick/261130-co6-nombres-de-operacion-editables-y-resalta/) |
| 3 | Geometry/Operations/Profiles fidelity to the former UI; Gherkin runner executable (51 of 55 scenarios pass); Select similar; colour/link/lock rework | 2026-11-30 | `c425043`, `4d0598b` | complete (4 out-of-scope scenarios open; Make/kerf decisions pending) | [261130-uifid](./quick/261130-uifid-geometry-operations-profiles-fidelity/) |

## Deferred Items

- LaserWeb-style operation types (sweep/hatch fill, inside/outside offset cut, raster): agreed approach is simple behaviour specs written from first principles and public docs, no reading of the AGPL source. Not started; follow Phase 3 and the kerf decision.
- Kerf: operator decision 2026-11-30: kerf belongs to the TOOL (cutter), not to the operation or the document. Today it is stored per operation but only the document value is applied. Not yet in any phase; to be placed with the tool/strategy work (candidate: tool definition in Phase 3 follow-up).
- Operator answers 2026-11-30 (Phase 3 plan 03-10): 1A (StencilCraft owns the output pipeline) and 2A (Score, Draw, Punch, PrintThenCut skipped with a warning). The ADR still has to be written at execution.
- Order: Phase 2.2 (UI module decomposition) runs first so the feature branch is clean for Phases 3, 5 and 6.
- Make -> USB path walks `doc.layers`, not operations.

Items acknowledged and deferred at milestone close, most recent first:

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| *(none)* | | | | |

## Session Continuity

Last session: 2026-11-30T15:02:37.726Z
Stopped at: Phase 5 context gathered
Resume file: .planning/phases/05-shape-compaction-nesting/05-CONTEXT.md


## Phase 2.2 executed (2026-11-30)

11/11 plans done on `feature/operations-ui-port` (commits d1d154f..b4174d4, unpushed). main.rs 14,929 -> 11,627 lines; 9 new UI modules; operations_panel and geometry_panel split into named steps; ADR 0002 written. Gate equals the saved baseline: 224 tests, 223 pass / 1 fails, Gherkin 51/4, the same pre-existing clippy error in crates/ui-egui. Pre-existing and NOT ours: 4 Gherkin scenarios (inspector.feature:7, :14, menus_and_panels.feature:7, :12) and the chunks_exact clippy error. wasm32 build not checked (target not installed). Next: Phases 3, 5, 6 branch from the UI port branch.
