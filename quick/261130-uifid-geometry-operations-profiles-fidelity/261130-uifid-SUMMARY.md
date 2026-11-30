---
phase: 261130-uifid
plan: 01
status: complete (scope fence respected; open items below)
subsystem: app-ui
tags: [ui-parity, gherkin, geometry, operations, profiles, gsd-quick]

actuals:
  commits: 2
  commit_ids: [c425043, 4d0598b]

key-files:
  modified:
    - apps/stencilcraft/src/main.rs
    - crates/ui-egui/src/lib.rs
    - apps/stencilcraft/Cargo.toml
    - apps/stencilcraft/specs/ (features, locators, README, requirements)
  created:
    - apps/stencilcraft/src/specs.rs
---

# Quick Task 261130-uifid: Geometry/Operations/Profiles fidelity and an executable contract

## Verification actually run

- `cargo test -p stencilcraft --bin stencilcraft`: 223 passed, 1 failed. The failure is
  `gherkin_specs`: 51 of 55 scenarios pass; the 4 failing are Inspector (2) and Panels menu (2),
  outside the operator's scope. `cargo test -p stencilcraft-ui-egui`: 38 passed.
- `cargo clippy -p stencilcraft -- -D warnings` and `cargo fmt --check`: clean.
  `clippy --all-targets` on ui-egui fails on a pre-existing `chunks_exact` lint in test code.
- The toolchain (rustc 1.100) builds and tests on this machine; the 261129 ICE note no longer holds.
- NOT verified: nothing was clicked by hand in the window (no screen control in the session).
  Popovers, drags, chips and the dimmed link marks are covered by kittest only. Screenshots were
  taken through `app.screenshot` for the static dock.

## Done

1. Contract runner: `egui_kittest` dev-dependency, `specs.rs`, full-app harness
   (`boot_app`, the app repaints continuously so tests step a fixed number of frames).
2. Real bugs the runner and the dock harness exposed:
   - anchored popovers closed on the next frame (one-frame open flag)
   - `retain_valid_selection` ran each frame through `set_selection`: widened to groups and
     cleared the highlight (this is why double-click never worked in the window)
   - link toggle state read as always off; the label used the operation name
   - bulk confirm dialog never opened over the threshold
   - Import profiles icon name was `folder-open` (`folder_open`)
   - clicking a Geometry row selected its whole group
3. Geometry: disclosure arrows, exact selection that follows the canvas selection,
   tinted compact operation chips (max 3 + overflow submenus), `Layer 0`, shape rows draggable.
4. Operations: member rows without toggles, pencil rename popover, context menu (Rename
   added), highlight on double-click for operations and members (dotted, non-operable),
   Ctrl+[ / ], drag to move, Shift-drag to copy, lock column removed, distinct footer icons.
5. Colour: palette-only popover (`Popover`), linked operations shown in the profile colour on
   canvas, swatch and chips (resolved at paint time, nothing written to the document); picking a
   colour on a linked operation unlinks it (session marker).
6. Profiles: bare names, accessible name keeps `Profile {name}`, marks (not buttons) dim-lit
   only for profiles in use, one-line description.
7. Select similar (geometry's own colours, `None` alike) replaces both by-appearance dialogs.
8. Inspector: Layers and Objects sections removed (engine layer commands kept).
9. Spec contract updated and dumped to `.planning/specs/`.

## Decisions

- Linked operation colour is resolved when painting, not baked (keeps documents untouched).
- Hex colour entry dropped from colour popovers (operator: HSB/hex make no sense here).
- Select similar matches the geometry colour, not the operation colour (operator, twice).

## Open / deferred

- Make -> USB path (`machine_paths`) walks `doc.layers`, so the operation eye does not reach it
  (G-code export does honour it). Proposed: iterate operations in pass order, skip hidden and guide.
- Kerf lives in three places (document, per operation, preview toggle) and only the document value
  is applied; per-operation `kerf_mm` is dead. Decision pending (per-operation recommended).
- `Panels > Layers` menu entry and `WorkspacePanel::Layers` still exist; whether to drop them was asked, not answered.
- Swatch size on operation rows is the library's; the former used a small dot.
- Shift-drag copies (contract); the library convention is Alt.
- Not committed on purpose: nothing pushed.
