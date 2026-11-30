---
phase: 261129-ui-parity
plan: 01
status: complete
subsystem: app-ui
tags: [ui-parity, geometry, operations, profiles, gsd-quick]

actuals:
  tokens: 19834
  tasks: 3
  commits: 3

key-files:
  modified:
    - apps/stencilcraft/src/main.rs
    - crates/ui-egui/src/layers.rs
  created:
    - apps/stencilcraft/specs/ (copied from the former-UI worktree at 03d86b7)
  reference:
    - /tmp/former-final.png
    - /tmp/former-dock.png
    - /tmp/former-profiles-zoom.png
  evidence:
    - /tmp/uiport-final.png
    - /tmp/uiport-final-dock.png
    - /tmp/uiport-profiles-zoom.png
    - /tmp/uiport-compare.png
---

# Quick Task 261129-ui-parity: Restore the operations-first UI

Restored the pre-rebase operations-first dock (Geometry + Operations + Profiles) on
top of upstream, removed the geometry view-only filter, and reconciled the Profiles
panel with the former contract. Build and clippy are green; `cargo test` cannot run
on this machine.

## Done

1. Phase 1 (upstream compatibility) — baseline
   - Removed the temporary `eprintln!("NEW_LAYERS_PANEL")` debug marker.
   - Rebase onto upstream `f1e5cd8` was already complete (`38491a6`, `2c64ddf`, `8f5024b`, `f5af579`).

2. Phase 2 (collect pre-rebase specs and screenshots) — reference captured
   - Former UI built at `03d86b7` in `/home/r2d2/Sandbox/lasercraft/worktrees/stencilcraft-former-ui`.
   - Copied `apps/stencilcraft/specs/` from `03d86b7` into this worktree and committed it.
   - Read the locked contract from `261126-dqo`, `261127-pfl`, and `02.1-03`.

3. Phase 3 core (former default dock) — restored
   - Added `WorkspacePanel::Geometry` and `WorkspacePanel::Operations`; wired `DockPanels::body`
     and `panel_label`.
   - Default dock is Properties + Geometry (Geometry active), Operations, Profiles, then the
     upstream strip. `Layers` stays available but out of the default layout.
   - Operation overlays moved to `operation_overlays`, rendered once after the dock.
   - Operations list: headerless, visibility + lock + link toggle columns, trailing colour well,
     icon footer (`plus`) with chevron menu.

4. Remaining task 1 — geometry view-only filter removed
   - Removed `StencilApp.hidden_ops`, `OpSource.hidden_ops`, the `FILTER_COLUMN` toggle,
     `TagAction::Filter`/`Unfilter`, the `push_shape_row` filter parameter,
     `layers::shape_filtered_out`, and the settings entry `Show {name} in geometry view`.
   - Context tag actions (`Remove`, `Hide`/`Show`, `Select members`) are intact.

5. Remaining task 2 — Profiles reconciled with 03d86b7 / the spec
   - The colour well is now `craft_ui::choice::Swatch` (was a hand-filled `egui::Button`).
   - The name button reserves a stable width (`room_for("Profile Engrave")`) so the description
     reads as its own column.
   - Removed the `New profile` control and the `No operation profiles yet` empty-state text
     (the contract asserts neither is shown).
   - The row link indicator is the `link` icon (no Unicode chain glyph).
   - Footer `Extract profiles` / `Import profiles` / `Export profiles` and the per-row cog are
     **kept**: both exist in the 03d86b7 source, so they are not upstream-only extras.

6. Remaining task 3 — Gherkin harness: **explicitly deferred** (see below).

## Verification actually run

- `cargo build -p stencilcraft` — green (`Finished dev profile`, twice: before and after committing).
- `cargo clippy -p stencilcraft -- -D warnings` — green (`Finished dev profile`, twice).
- `cargo test` was **not** run: rustc 1.98 ICEs in `tiny-skia` / `icu_calendar` / `zbus` on this
  machine. No test result is claimed.
- App launched from this worktree with `--control 7979 examples/starter.stencilcraft` and
  screenshotted via the `app.screenshot` control method.

## Screenshots and comparison

Current build:
- `/tmp/uiport-final.png` — full window (2560×1408).
- `/tmp/uiport-final-dock.png` — right dock crop.
- `/tmp/uiport-profiles-zoom.png` — Profiles rows, 2× zoom.

Former reference (regenerated because the `/tmp` copies were missing; binary at 03d86b7):
- `/tmp/former-final.png` — full window.
- `/tmp/former-dock.png` — right dock crop.
- `/tmp/former-profiles-zoom.png` — Profiles rows, 2× zoom.

Side by side: `/tmp/uiport-compare.png` (former on top, current below).

Observed against `/tmp/former-dock.png`:
- Default dock order matches: Properties + Geometry, Operations, Profiles, then the strip.
- Geometry: `Unassigned` tree plus the `+` / `+` / trash footer — matches.
- Operations: eye/lock/link columns, headerless list, icon footer, trailing colour well — matches
  the phase-3 intent.
- Profiles: `link icon · swatch · Profile {name} · description · cog` — matches. The current
  description wraps to two lines and shows the full text; the former clipped it at the panel edge.
- The extra lowercase `Profile engrave` row is persisted in user prefs (shared with the former
  binary), not produced by this change.
- The bottom strip differs (Library vs Transform) because it is the upstream strip, out of scope.

## Deferral — Gherkin harness (task 3)

The executable harness from 03d86b7 (`apps/stencilcraft/src/specs.rs`) was **not** ported.

Reason:
- `specs.rs` is 1262 lines and is tightly coupled to the pre-rebase `ui_e2e` harness. It imports
  helpers that do not exist in the current post-rebase `ui_e2e` module: `boot_menu`,
  `boot_ops_profiles`, `boot_profiles`, `boot_workspace`, `boot_inspector`, `drag_row_containing`,
  `drag_row_containing_with`, `has_label_containing`, `raw_click_first_label`,
  `raw_click_row_containing`, `raw_double_click_label_containing`.
- Porting is therefore not "small" — it also requires rebuilding that harness layer against the
  changed craft-ui API.
- `cargo test` cannot run here (rustc 1.98 ICE in `tiny-skia`/`icu_calendar`/`zbus`), so a port
  could not be compiled or validated. Porting an unverifiable 1200-line harness would be worse than
  an honest deferral.

Follow-up: port `specs.rs` plus the missing `ui_e2e` helpers in a dedicated task with a working
test toolchain, then run `cargo test -p stencilcraft --bin stencilcraft specs`.

## Commits

- `f2a0a4d` feat(app): restore former Geometry/Operations dock and drop geometry view filter
- `de6a1cf` refactor(app): reconcile Profiles panel with former contract
- `1012bc2` docs(specs): add locked Geometry/Operations/Profiles contract

`.planning/` is intentionally not committed (`commit_docs` false; the orchestrator handles it).

## Notes / still open

- `cargo xtask ci` / `cargo test` not run (toolchain ICE); build + clippy only.
- Remaining panel differences (bottom strip and other upstream panels) are outside this task.
