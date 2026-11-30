---
phase: 261130-uifid
plan: 01
type: execute (retroactive)
wave: 1
depends_on: [261129-ui-parity]
files_modified:
  - apps/stencilcraft/src/main.rs
  - apps/stencilcraft/src/specs.rs
  - apps/stencilcraft/Cargo.toml
  - crates/ui-egui/src/lib.rs
  - apps/stencilcraft/specs/**
autonomous: true
requirements: [UI-01, UI-02, UI-03, UI-04, UI-05, OP-03, OP-07, LY-01, GEO-04, GEO-05]
---

# Quick Task 261130-uifid: make the ui-port Geometry/Operations/Profiles panels faithful to the former UI

Written after the fact from the session record. Triage: `quick`, grown into a series of small
UI corrections driven by the operator. No discuss/research/UI-spec gates.

## Approach

1. Make the locked Gherkin contract executable on the port (it was deferred in 261129): fix
   `ui_e2e` against the current craft-ui, port `specs.rs`, add a full-app dock harness
   (`egui_kittest` with the `eframe` feature) so tests see what the window runs.
2. Use the runner as the measure of fidelity, fix what it and screenshots of the former
   build showed, then follow the operator's UX corrections one by one.
3. Scope fence: Geometry, Operations, Profiles. Inspector and Panels-menu scenarios stay out.

## Tasks (as they happened)

- Runner + harness (12 -> 49 scenarios passing).
- Parity fixes found by the runner (see SUMMARY).
- Operator-driven UX rounds: compact tinted tags, rename pencil + context menu, dotted
  non-operable highlight, palette-only colour popover, Select similar, link marks, Layer 0,
  Properties without Layers/Objects, lock removed.
