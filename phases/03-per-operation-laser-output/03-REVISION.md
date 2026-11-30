# Phase 3 revision, 2026-11-30

Trigger: operator added OUT-06 (tool + strategy emission) and OUT-07 (profiles reuse tool/strategy definitions) to Phase 3.
The three original plans are kept verbatim in `superseded/` (they are the lab version of the work; see "If the operator picks B").

## What the code showed (verified 2026-11-30, craft-libs rev `fdef1e0`, code worktree `stencilcraft-ui-port`)

- `Process` (Laser, Mill, Knife, Pen, Creaser, Punch, Print) and `Strategy` (Line, Fill, Pocket, Drill, Score, KissCut, DieCut, Perforate, Guide) already exist in `stencilcraft-document`. `OperationKind::process()` and `::strategy()` map each kind to a unique (process, strategy) pair, so the pair and the kind are in one-to-one correspondence for the nine non-Guide kinds. No craft-libs change is needed for the two axes themselves.
- `crates/gcode/src/lib.rs` already walks `doc.operations` in order and emits member shapes (so the "resolve" step of the old 03-01 exists), but power, feed and passes are global (`GcodeSettings`), `Score` is emitted as a laser pass with the global power, and `OperationSettings` is never read.
- `craft_gcode::Writer` has `set_feed` but passes are fixed in `Settings` and traced contour-major inside `contour()`. Per-operation passes therefore need a craft-libs change: `Writer::set_passes`. This is the only craft-libs change in Phase 3.
- Desktop (`apps/stencilcraft/src/main.rs:4818`), CLI (`apps/stencilcraft-cli/src/pipeline.rs:153`) and MCP (`crates/mcp/src/lib.rs:265`) all call `stencilcraft_gcode::export`. Only StencilCraft has all three surfaces, so OUT-03 can only be proved there.
- Profiles are `{id, name, kind, settings, color}` in `prefs.profiles`, deduped by `profile_key(kind, settings)`.

## Ownership (blocking checkpoint in 03-10; plans were written assuming option 1A, which is an ASSUMPTION until the operator answers)

| Piece | Owner | Plan | Cross-repo PR |
|-------|-------|------|---------------|
| Branch, git recipe, ADR stub | StencilCraft code worktree | 03-01 | none |
| Decisions (ownership, non-laser policy) and ADR | operator, recorded in StencilCraft ADR | 03-10 | none |
| Pure tool/strategy dispatch (std only, generic over tool and strategy ids) | StencilCraft `crates/dispatch`, portable to any repo; redone in craft-libs under 1C | 03-02 | none |
| Laser tool, Line/Fill strategies, per-operation settings, `export_report` | StencilCraft `crates/gcode` | 03-05 | none |
| `Writer::set_passes` (branch from craft-libs origin/main) | craft-libs `crates/gcode` | 03-04 | craft-libs PR, then rev bump PR (03-09) |
| Profile definitions, dedupe, prefs migration | StencilCraft `apps/stencilcraft` | 03-03 | none |
| Profiles panel creator | StencilCraft `apps/stencilcraft` | 03-08 | none |
| Surfaces and parity | StencilCraft CLI, MCP, desktop | 03-06 | none |
| Round trip, hostile input, docs | StencilCraft | 03-07 | none |
| rustfactor lab crates (`lasercraft-core/cli/io`) | not touched under A | superseded plans | n/a |

If the operator picks 1B (lab owns output): `crates/dispatch` is copied unchanged into the lab (it has no dependencies), 03-05 becomes the old 03-01 (resolve + `emit_job`) with the Laser tool and strategies registered in the dispatch, and old 03-02/03-03 apply. Plans 03-03 and 03-08 (profiles) do not change under B. Plan 03-04 is dropped under B only if the lab writer already supports per-operation passes.

## Changelog against the original plans

| Old plan | Fate | Why |
|----------|------|-----|
| 03-01 resolve + operation-major `emit_job` + CLI rewiring (OUT-01, 02, 05) | Replaced by 03-05 (tracer) and 03-06 (CLI) | Target repo is StencilCraft; the resolve step already exists as the `doc.operations` walk. Emission now goes through the tool/strategy dispatch. Operation-major order, per-operation S/F/passes and unassigned exclusion are kept as tests. Pass order inside one operation follows the current `Writer::contour` (all passes of a contour, then the next contour) so legacy bytes hold; the old plan's pass-major order is not adopted. |
| 03-02 CLI-vs-core parity + round trip (OUT-03, 04) | Split into 03-06 (parity: desktop path, CLI, MCP) and 03-07 (reopen round trip) | Three surfaces exist in StencilCraft, so parity is proved across all three, not CLI only. |
| 03-03 hardening (OUT-01..05) | Merged into 03-07 | Same hostile-input and clamp tests, plus non-finite operation settings and the creaser regression. |
| (none) | New 03-01 (branch, recipe, ADR stub) and 03-10 (blocking decision checkpoint + ADR) | Ownership decision made visible; split so plans that do not depend on it can commit. |
| (none) | New 03-02, 03-04 | OUT-06 dispatch and the craft-libs writer change. |
| (none) | New 03-03, 03-08 | OUT-07 definitions, dedupe, migration, UI. |
| (none) | New 03-09 | craft-libs merge and rev bump PR (AGENTS rule 10), final CI. |

Deliberate behaviour changes (each has a test and a doc line, AGENTS rule 15):
1. Power, feed and passes come from each operation's `OperationSettings` when set. `OperationSettings::default()` is power 0, speed 0, passes 1, so a zero power, a zero speed and passes equal to 1 mean "not set" and the export defaults (`GcodeSettings.power`, `engrave_power` for Engrave, `feed_mm_per_min`, `passes`) apply as the fallback. Documents whose operations still carry default settings therefore emit the same bytes as today (characterization test), and the CLI/MCP knobs keep working as defaults. ASSUMPTION: an explicit 0% power operation is not expressible; it would emit nothing useful anyway.
2. Operations whose tool has no G-code driver: Score (Creaser), Draw (Pen), Punch (Punch) and PrintThenCut (Print). Today `export` emits every non-Guide operation as a laser pass. This is the operator's decision 2 in 03-10, not a planner decision. Option 2A (the plans' ASSUMPTION): skip each with one comment line and one warning; tests: one skip test per tool (geometry absent, exactly one warning, a Cut in the same document still emits). Option 2B: keep emitting them as laser passes for now (bytes unchanged; the Laser driver is also registered under those tool ids, a later real driver replaces the wrapper alone); tests: the characterization golden includes the four kinds, and a registry test shows a driver for a new tool changes only its own kinds' sections. Under 2B OUT-06 is proved by the structure (the dispatch) rather than by a behaviour change. The research question "Score as laser" is resolved by this choice.
3. `passes` above `MAX_PASSES` are clamped and a warning is returned (kept from the old T-3-03/T-3-06); this is the only behaviour new to the exporter itself. `Document::validate`, which export calls first, already rejects non-finite settings, power outside 0..=100, negative speed and passes below 1. The exporter additionally errors on 0 < speed < 0.001 (one behaviour, no silent fallback). An operation set to passes 1 cannot override an explicit CLI or MCP passes 3 (documented in docs/mcp.md and docs/gaps.md).

## Execution notes for every plan

- Commit with explicit pathspecs only (`git add <paths>` then `git commit`, or `git commit -- <paths>`); never `add -A`, `add .` or `commit -a`: several plans edit one working tree.
- Lock recipe. The craft-libs development patch is a [patch] table in the standalone file /Users/ext-jorge.robles/Downloads/lasercraft/phase3-craft-libs-patch.toml, outside every repository and outside worktrees/, passed per invocation with `cargo --config <file>` so it does not leak to sibling worktrees (fallback only if that proves unworkable: a parent-directory config at worktrees/.cargo/config.toml, which every sibling worktree would see; then delete it right after 03-04 verification and tell Phase 6 not to run under worktrees/ meanwhile). `cargo xtask ci` does not forward `--config` to its nested cargo calls, so until 03-09 the gate is the individual commands with the flag. The code worktree's tracked `.cargo/config.toml` (the `xtask` alias) is never edited. A path patch removes the `source` line of craft-gcode in the working-tree Cargo.lock. Before staging Cargo.lock in a plan that must change it (03-02 before the patch exists, 03-05 for the new dependency), run `cargo metadata --offline --format-version 1` WITHOUT `--config` (the pinned revision is in the cargo git cache; no compile needed) so the lock is regenerated against the git source, stage Cargo.lock by pathspec, and commit. Every commit-making plan checks `git diff --cached Cargo.lock` shows no change to the craft-gcode source line.
- Guard: plans 03-04, 03-05, 03-06 and 03-09 read ADR 0003 first and stop unless the operator's answers are recorded (no reply is not consent).
- Code goes on branch `phase-03-tool-strategy-output` cut from the operations-first branch tip (PR #143 is still conflicting; if it is rebased first, rebase this branch onto it). ASSUMPTION.
- The code worktree must not be assumed to run git. Commit with `git --git-dir=<git dir under /Users/ext-jorge.robles/Downloads/lasercraft/refs/stencilcraft> --work-tree=/Users/ext-jorge.robles/Downloads/lasercraft/worktrees/stencilcraft-ui-port`. Plan 03-01 task 2 confirms the exact git dir with `status` and records it in the ADR; later plans reuse it.
- Gate before every commit: `cargo xtask ci`. Known pre-existing failure: `stencilcraft-import` tests under `xtask ci` (STATE.md); say so in the PR, do not hide it.
- Planning files stay in this worktree; committing them is separate from code commits.
- Clean room: nothing under `refs/LaserWeb4` is read. Specs come from public Grbl documentation and first principles.

## Plan-check revision, iteration 1 (2026-11-30)

| Item | Change |
|------|--------|
| B1 | Patch moved out of the repo (standalone file passed with `cargo --config`, revision 2; first version used a parent-directory config); lock recipe added; 03-09 checks the craft-gcode lock `source` line and absence of `[patch`; the `path =` grep is gone |
| B2 | 03-01 is now ungated groundwork (branch, recipe, ADR stub); decision and ADR completion moved to new 03-10 (Wave 2, non-autonomous); 03-02, 03-03 depend only on 03-01; 03-08 on 03-03; pathspec commits required |
| B3 | Draw, Punch, PrintThenCut declared with Score as driverless tools; operator decision 2 (2A skip / 2B keep) in the 03-10 checkpoint; per-option tests stated in 03-05, 03-06 |
| B4 | 03-03 rebuilt: `Lenient<T>` (per-entry untagged Known/Raw, Deref to Vec) for `profiles` and `definitions`, because craft-settings moves the whole config aside on one failure; checked_add and re-keying; dangling ids repaired; duplicate pairs collapsed; caps on saved lists; seven hostile-prefs cases; task split into three |
| W1 | Second characterization golden (non-default export settings, five laser kinds, hidden op); passes-1 limitation documented |
| W2 | Ownership of each rejection stated (validate vs exporter); one behaviour for 0 < speed < 0.001 (error); 03-07 tests aligned; clamp warning documented |
| W3 | 03-06 uses tests/e2e.rs, reads the MCP-written file under the write root, adds a desktop helper with a unit test, and defines the CLI warnings channel |
| W4 | 03-04 branches from craft-libs origin/main; 03-09 precondition (v2 model and set_passes in one rev) and bump PR cut from main |
| W5 | Guard steps in 03-04, 03-05, 03-06, 03-09; blocking checkpoint wins over any default; 1C redoes 03-02 in craft-libs |
| W6 | 03-02 lists root Cargo.toml and Cargo.lock; 03-05 lists Cargo.lock; `DispatchError` is an enum with `DuplicateTool` |
| W7 | craft-libs tests in tests/it/main.rs or inline; ADR verify no longer hard-codes the number |
| INFO | gaps.md line for GUI-only profiles; 03-05 Test 6 (registering another strategy leaves other bytes unchanged) |

Waves after this revision: 1: 03-01. 2: 03-02, 03-03, 03-10. 3: 03-04, 03-08. 4: 03-05. 5: 03-06, 03-07. 6: 03-09.

## Plan-check revision, iteration 2 (2026-11-30)

| Item | Change |
|------|--------|
| Nyquist | New `03-VALIDATION.md` (requirement to relation to test to command); `03-RESEARCH.md` Architectural Responsibility Map, Validation Architecture, assumptions and open questions refreshed to the StencilCraft crates |
| W-a | 03-05 Task 2 builds the Registry through `default_registry` (policy-aware) |
| W-b | The operator's decision 2 amends ROADMAP success criterion 1 (2A: "each laser operation") or 6 (2B: "by design, until its tool has a driver"); wording recorded in the ADR (03-10) and in the 03-09 criterion-to-test table |
| W-c | Patch passed per invocation (`cargo --config`), standalone file outside worktrees/; fallback and leak stated; 03-04 and 03-09 checks updated; `xtask ci` limitation stated |
| W-d | "Byte-equal" for unreadable prefs entries replaced by "parsed-value equal, nothing readable lost" (JSON-string fallback kept) in 03-03 and here; TOML re-serialisation does not preserve bytes |
| W-e | 03-01: use 0003 unless it exists; never 0002 (Phase 2.2 reserves 0002-ui-module-structure.md) |
| Info 2 | 03-04 Task 2 stops if craft-libs origin/main craft-gcode API differs from fdef1e0 usage |


## Operator answers (2026-11-30)

Given in session by the operator: **Decision 1 = 1A** (StencilCraft owns the pipeline), **Decision 2 = 2A** (Score, Draw, Punch and PrintThenCut are skipped with a warning). Plan 03-10 Task 1 is therefore answered; Task 2 still writes ADR 0003 quoting both answers with this date, and the guard steps in 03-04/05/06/09 proceed once it is committed. ROADMAP criterion 1 becomes "each laser operation's own ..." (update by the operator at ADR time).

Kerf: the operator says it is a property of the tool, not of the operation. It is outside Phase 3 requirements; recorded in STATE.md for a later phase.
