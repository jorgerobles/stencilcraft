---
phase: 261129-ui-parity
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - apps/stencilcraft/src/main.rs
  - apps/stencilcraft/src/operations.rs
  - apps/stencilcraft/specs/features/geometry_panel.feature
  - apps/stencilcraft/specs/features/operations_panel.feature
  - apps/stencilcraft/specs/features/profiles_panel.feature
  - apps/stencilcraft/specs/features/operation_assignment.feature
  - apps/stencilcraft/specs/features/bulk_operations.feature
  - apps/stencilcraft/specs/locators.md
  - apps/stencilcraft/specs/OPERATIONS-LAYERS-REQUIREMENTS.md
  - crates/ui-egui/src/layers.rs
  - crates/ui-egui/src/lib.rs
autonomous: true
requirements: [UI-01, UI-02, UI-03, UI-04, UI-05, UI-06, OP-01, OP-02, OP-03, OP-04, OP-05, OP-06, LY-01, GEO-04, GEO-05, GEO-06, GEO-07]
user_setup: []

estimate:
  tokens: 90000
  raw_tokens: 90000
  tasks: 3
  confidence: medium

must_haves:
  truths:
    - "The default right-hand dock shows Properties + Geometry, Operations, Profiles, then the upstream panel strip. It never shows the upstream Layers panel by default."
    - "`WorkspacePanel::Geometry` and `WorkspacePanel::Operations` exist, dispatch to `geometry_panel`/`operations_panel`, and are labelled Geometry/Operations."
    - "The recreated UI matches the pre-rebase build at c73f92a and the planning contract: geometry pills, no geometry operation creation, no view-only filter, operations lock toggle, member double-click, square swatches, 40-colour palette with hex/RGB controls, Cut/Score/Engrave profiles only."
    - "`cargo check -p stencilcraft`, `cargo clippy -p stencilcraft -- -D warnings`, and `cargo build -p stencilcraft` are green after the changes."
    - "Before/after screenshots exist for Geometry, Operations, and Profiles, produced from the running app."
  artifacts:
    - path: "apps/stencilcraft/src/main.rs"
      provides: "Panel enum wiring, default dock layout, geometry/operations/profiles panels"
    - path: "apps/stencilcraft/specs/features/geometry_panel.feature"
      provides: "Locked geometry-panel contract"
    - path: "apps/stencilcraft/specs/features/operations_panel.feature"
      provides: "Locked operations-panel contract"
    - path: "apps/stencilcraft/specs/features/profiles_panel.feature"
      provides: "Locked profiles-panel contract"
    - path: "/tmp/stencilcraft-pre-rebase-geometry.png"
      provides: "Reference screenshot from c73f92a"
    - path: "/tmp/stencilcraft-pre-rebase-operations.png"
      provides: "Reference screenshot from c73f92a"
    - path: "/tmp/stencilcraft-pre-rebase-profiles.png"
      provides: "Reference screenshot from c73f92a"
  key_links:
    - from: "WorkspacePanel::Geometry"
      to: "StencilApp::geometry_panel"
      via: "DockPanels::body dispatch"
    - from: "WorkspacePanel::Operations"
      to: "StencilApp::operations_panel"
      via: "DockPanels::body dispatch"
    - from: "workspace_with"
      to: "Group::new(vec![Inspector, Geometry])"
      via: "default dock layout"

---

# Quick Task 261129-ui-parity: Restore the operations-first UI

## Objective

Restore the operations-first UI that was designed in the planning branch and built before the upstream rebase. The current `feature/operations-ui-port` build shows the upstream Layers panel because `WorkspacePanel::Geometry` and `WorkspacePanel::Operations` were never added to the post-rebase panel enum, so `geometry_panel` and `operations_panel` are unreachable dead code.

The user's three phases are authoritative:

1. Finish upstream compatibility.
2. Collect the specs and screenshots from the pre-rebase compilation.
3. Recreate the UI.

## Phase 1 — Finish upstream compatibility

Tasks:
1. Remove the temporary `eprintln!("NEW_LAYERS_PANEL")` debug marker from `layers_panel`.
2. Confirm the rebased branch builds and lints:
   - `cargo check -p stencilcraft`
   - `cargo clippy -p stencilcraft -- -D warnings`
   - `cargo build -p stencilcraft`
3. Do not reintroduce removed craft-ui types. Use `Menu`, `Dialog`, `NumberField`, `TextField`, `Swatch`, `ToggleColumn::lock` as already migrated.
4. Do not commit `.planning/`.

Acceptance: the branch compiles and lints before any UI parity edit.

## Phase 2 — Collect specs and pre-rebase screenshots

Tasks:
1. Create a detached worktree at `c73f92a`:
   `git worktree add /home/r2d2/Sandbox/lasercraft/worktrees/stencilcraft-pre-rebase c73f92a`
2. Build `stencilcraft` there and run it on `examples/starter.stencilcraft`.
3. Capture reference screenshots of Geometry, Operations, and Profiles:
   - `/tmp/stencilcraft-pre-rebase-geometry.png`
   - `/tmp/stencilcraft-pre-rebase-operations.png`
   - `/tmp/stencilcraft-pre-rebase-profiles.png`
4. Read and copy the locked contract from the planning branch:
   - `.planning/quick/261126-dqo-operations-and-geometry-ux-wave-remove-g/261126-dqo-PLAN.md`
   - `.planning/quick/261127-pfl-profiles-link-ux-wave/261127-pfl-CONTEXT.md`
   - `.planning/phases/02.1-geometry-operations-separation/02.1-03-PLAN.md`
   - `apps/stencilcraft/specs/features/*.feature`
5. Record the concrete deltas between `c73f92a` and `HEAD` before editing.

Acceptance: screenshots and specs are available, and the delta list is written down.

## Phase 3 — Recreate the UI

Tasks:
1. Add `WorkspacePanel::Geometry` and `WorkspacePanel::Operations` to the enum.
2. Dispatch them in `DockPanels::body` to `geometry_panel` and `operations_panel`.
3. Label them `Geometry` and `Operations` in `panel_label`.
4. Change `workspace_with` to the former layout:
   - `Group::new(vec![Inspector, Geometry], 0)`
   - `Group::new(vec![Operations], 0)`
   - `Group::new(vec![Profiles], 0)`
   - then the upstream strip
5. Keep `Layers` available but out of the default layout.
6. Verify against the planning contract:
   - Geometry rows: no operation-creation cog, no operation ids in row detail, no view-only filter.
   - Geometry operation pills: clicking one opens only that operation's actions; overflow opens one submenu per remaining operation.
   - Operations: visible lock toggle, member double-click selects the shape, profile chain, 40-colour palette plus hex/RGB custom controls.
   - Profiles: Cut, Score, Engrave only; no Guide, no New profile; editing settings shows `Profile none`.
   - Swatches are square.
7. Build, run, and capture after screenshots with the same three panel views.
8. Compare before/after side by side; list remaining differences instead of declaring success.

Acceptance: the default app shows Geometry, Operations, and Profiles in the former layout; the three panels visually match the reference screenshots and the specs; build/lint are green.

## Verification

Run from `/home/r2d2/Sandbox/lasercraft/worktrees/stencilcraft-ui-port`:

- `cargo check -p stencilcraft`
- `cargo clippy -p stencilcraft -- -D warnings`
- `cargo build -p stencilcraft`
- Launch and screenshot Geometry, Operations, Profiles.
- If the Gherkin harness is present: `cargo test -p stencilcraft --bin stencilcraft specs -- --nocapture`.

`cargo test` is currently unusable on this machine because rustc 1.98 crashes in `tiny-skia`/`icu_calendar`/`zbus`; report that honestly instead of claiming tests passed.

## Constraints

- No new dependencies.
- No `.planning/` commits from the code worktree.
- No `unwrap`/`expect`/`panic` outside tests.
- Report only what actually ran.
- Stop after two failed fix attempts and report the blocker.

## Output

Create `.planning/quick/261129-ui-parity/261129-ui-parity-SUMMARY.md` when done.
