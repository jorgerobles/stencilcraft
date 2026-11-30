---
phase: 261130-co6
plan: 01
status: complete
subsystem: app-ui
tags: [operations, rename, highlight, gsd-quick]

actuals:
  tokens: 21000
  tasks: 2
  commits: 1

key-files:
  modified:
    - apps/stencilcraft/src/main.rs
    - apps/stencilcraft/src/operations.rs
    - apps/stencilcraft/src/doc_tabs.rs
    - crates/ui-egui/src/lib.rs
---

# Quick Task 261130-co6: editable operation names and a safe operation highlight

Default operation names now follow a kind change, custom names survive it, and the
row's `⋯` is replaced by a pencil plus a right-click action menu. Double-clicking an
operation row paints a separate, non-operable amber highlight over its members.
Build and clippy are green; `cargo test` cannot run on this machine.

## Done

1. Default-name helpers — `operations.rs`
   - Added `default_operation_name(kind)` (preset label, else `kind_name()`) and
     `is_default_operation_name(name, kind)` (trimmed, case-insensitive, label or wire name).
     `OperationPreset::ALL` stays the only catalogue.

2. `set_operation_kind` — one rule, two call sites
   - Reads the operation by id and returns when the kind is unchanged.
   - Renames first only while the name is still the old kind's default, then always
     dispatches `OperationSetKind`. Custom names get only the kind command.
   - Routed the row-menu kind entries and the settings popover's `kind != op.kind`
     branch through it. Engine untouched.

3. Pencil + built-in rename editor; `⋯` removed
   - The operations `List` uses `.id(...)`, `.rename(true)` and
     `.can_rename(|key| matches!(key, OpKey::Op(_)))`; no `rename_column`, so a
     double-click still emits `Activate`.
   - Trailing ellipsis replaced by a pencil `IconButton` ("Rename {name} (F2)");
     clicking it calls `request_rename(ui.ctx(), out.response.id, &key)`.
     F2 renames the single selected operation when no widget has focus.
   - `CollectionEvent::Rename(Commit|Set)` dispatches `OperationRename` with the trimmed,
     non-empty name; member rows are ignored.
   - Removed `operation_menu_popup`, `operation_rename_popup`, their `operation_overlays`
     calls, and the `op_menu*`/`op_rename*` fields.

4. Right-click row menu
   - Rendered from `CollectionResponse::menu` with `Menu::context("Operation actions for {name}", &out.response)`.
   - Rows: Settings, kind presets, Lock/Unlock, Move up/down (bounds-guarded), Delete;
     Settings opens the existing settings popover anchored to the list response.

5. Non-operable highlight — `crates/ui-egui`
   - `SelectionState` gains `highlighted_shapes: Vec<u64>` and `highlight_dimmed: bool`;
     `Palette` gains `highlight` (dark `#f5a524`, light `#b26a00`).
   - `paint_document` paints a translucent even-odd fill plus a 1.5 px dashed amber
     outline per member polyline; hidden shapes and locked operations are dimmed
     (×0.5 / ×0.6) rather than skipped. No bounds, handles or cut callouts.

6. Highlight lifecycle — `main.rs`
   - New `operation_highlight: Option<u64>`; `Activate(OpKey::Op(index))` toggles it and
     never calls `set_selection`.
   - Cleared in `set_selection` (canvas press, box/lasso, Esc), after every successful
     `Command::Document(_)`, and on tab switch (`doc_tabs.rs`); opening a document and
     switching tabs already run `set_selection`, so a stale id cannot survive.
   - The `SelectionState` literal resolves the id against `doc.operations` into the two
     new fields; `selected_shapes` is untouched.

## Verification actually run

- `cargo build -p stencilcraft` — green.
- `cargo clippy -p stencilcraft -- -D warnings` — green (one collapsible-`if` lint fixed).
- `cargo test` **not** run: rustc 1.98 ICEs in `tiny-skia` / `icu_calendar` / `zbus` here.
  No test result is claimed.
- Manual GUI smoke not performed in this session.

## Deviations

- The plan mentioned a row tooltip via `icx.tip`; this craft-libs revision has no item-cx
  tooltip method. The pencil itself is labelled "Rename {name} (F2)", which carries the
  rename affordance; the double-click hint lives in the plan/commit message instead.
- `rename_click` stores the row `usize` rather than `OpKey`; the key is rebuilt as
  `OpKey::Op(index)` at the `request_rename` call in the same pass.
- Kind change renames first, so a default-named operation costs two undo steps (noted in
  the plan as an accepted quick-task trade-off).

## Commits

- `b6e809b` feat(app): editable operation names and non-operable operation highlight

`.planning/` is intentionally not committed (`commit_docs` false).
