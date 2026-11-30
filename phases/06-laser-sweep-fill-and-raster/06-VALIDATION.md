# Phase 6 - Validation map (requirement -> relation -> command)

Tests assert relations from `06-SPEC.md` "Properties a test must be able to check" (AGENTS 27-29), never exact
coordinates. Fixtures are generated in code. Commands run from the code worktree of the plan's PR
(PR A = `worktrees/stencilcraft-scan`, PR B = `worktrees/stencilcraft-scan-output`; craft-libs PRs from their own worktrees).
Gate before every commit: `cargo xtask ci` (fmt, clippy, tests, layers, wasm32 check).

| Req | Relation the test asserts | Test location (name prefix) | Command |
| --- | --- | --- | --- |
| SWEEP-01 | strokes inside region (within tolerance), hole gets no stroke, coverage within interval/2, line count within one of extent/interval, rotation-invariant total length, deterministic repeat | `crates/scan/tests/it/sweep.rs` `sweep::` | `cargo test -p stencilcraft-scan --test it -- sweep::` |
| SWEEP-02 | consecutive lines opposite direction when bidirectional; overscan moves are laser-off and lie outside the region | `sweep::bidirectional_*`, `sweep::overscan_*` | same |
| SWEEP-03 | cross-hatch family comes after the first family and is perpendicular | `sweep::cross_hatch_*` | same |
| SWEEP-04 | settings survive save/reload; a document without the new fields saves byte-equal to a golden captured before the change; Cut with fill is rejected; a strategy switch with members needs consent | craft-libs `strategy_settings_*`, `strategy_older_document_loads_and_saves_unchanged`, `strategy_override_only_on_engrave`, `strategy_incompatible_members_*`; StencilCraft `crates/engine/tests/production.rs` `operation_fill_settings_round_trip_through_save_and_reload`, `operation_switch_strategy_with_members_needs_consent` | `cargo test -p craft-stencilcraft-document` (craft-libs), `cargo test -p stencilcraft-engine --test production` |
| SWEEP-05 | same persisted job: desktop/CLI/MCP export bytes equal | `apps/stencilcraft-cli/tests/it/scan_parity.rs` `scan_parity_*` | `cargo test -p stencilcraft-cli --test it -- scan_parity` |
| SWEEP-06 | NaN/inf/negative/out-of-range params and oversized grids return `Err`, never panic or hang | `sweep::hostile_*`, `sweep::grid_cap_*` | `cargo test -p stencilcraft-scan --test it -- sweep::hostile sweep::grid_cap` |
| RASTER-01 | energy non-decreasing in darkness; uniform grey energy proportional to darkness; threshold/dither/invert behave | `crates/scan/tests/it/raster.rs` `raster::` | `cargo test -p stencilcraft-scan --test it -- raster::` |
| RASTER-02 | checkerboard runs equal cell size within one pixel; all-white has no laser-on move; alternate lines reverse; overscan laser-off | `raster::checkerboard_*`, `raster::white_*`, `raster::bidirectional_*` | same |
| RASTER-03 | operation members name an image; raster settings round-trip; Raster operation with a shape id is rejected | craft-libs `strategy_raster_members_*` | `cargo test -p craft-stencilcraft-document` |
| RASTER-04 | byte-identical desktop/CLI/MCP export for a raster job | `apps/stencilcraft-cli/tests/it/scan_parity.rs` `scan_parity_raster` | `cargo test -p stencilcraft-cli --test it -- scan_parity` |
| RASTER-05 | hostile image buffers (length mismatch, zero size, huge size), bad params, oversized grid and run count are `Err`; an image at x = 0 or a negative position is valid; a Raster operation without an image warns (no error, no output) | `raster::hostile_*`, `raster::grid_cap_*`, `raster::run_cap_*`, gcode `raster::operation_without_image_warns_but_exports` | `cargo test -p stencilcraft-scan --test it -- raster::hostile raster::grid_cap raster::run_cap` |

| OUT-06 (Phase 3) kept | Phase 6 adds no dispatch: `git diff <base> -- crates/dispatch` is empty; sweep and raster are bodies registered on the Phase 3 Laser driver; Cut, KissCut, DieCut, Perforate, Score and Engrave-without-fill export bytes equal the Phase 3 goldens | `crates/gcode/tests/it/fill.rs` `fill::other_strategies_are_unchanged`, `fill::engrave_without_fill_exports_like_phase_3` | `cargo test -p stencilcraft-gcode --test it -- fill::` |
| OUT-07 (Phase 3) extended | Fill and Raster profiles: definitions follow the effective pair, no duplicate definition, migration drops nothing, apply goes through `operation.set-settings` | `apps/stencilcraft/src/operations.rs` `operations::pair_mapping_is_injective_with_strategy_overrides`, `operations::extract_separates_fill_and_raster_definitions`, `operations::migrate_keeps_legacy_profiles` | `cargo test -p stencilcraft operations::` |

Export entry point in all gcode rows is Phase 3's `export_report` (text + warnings). Parity rows reuse the Phase 3 three-surface helper (03-06).

Writer relations (craft-libs PR A): `scan_line` never writes `G0` with the beam on, writes nothing for a refused line, and
`Feed` moves carry `F`. Command: `cargo test -p craft-gcode` in the craft-libs worktree, including `scan_line_honours_set_passes` after the rebase onto Phase 3 plan 03-04 (`Writer::set_passes`).
