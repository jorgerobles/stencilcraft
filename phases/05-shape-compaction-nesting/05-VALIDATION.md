---
phase: 5
slug: shape-compaction-nesting
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-11-30
---

# Phase 5 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Source: `05-RESEARCH.md` § Validation Architecture. Nothing in this strategy has been run yet.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (built in); `serde_json` for command payload tests; one integration binary per crate at `tests/it/main.rs` (AGENTS 30) |
| **Config file** | none; lints come from the workspace (`clippy -D warnings`, the no-panic lints) |
| **Quick run command** | `cargo test -p stencilcraft-nest` |
| **Full suite command** | `cargo xtask ci` |
| **Estimated runtime** | unknown until the Wave 0 benchmark spike; the quick command must stay under the sampling budget below |

---

## Sampling Rate

- **After every task commit:** `cargo test -p stencilcraft-nest` (and `-p stencilcraft-layout` when it was touched)
- **After every plan wave:** `cargo test -p stencilcraft-nest -p stencilcraft-layout -p stencilcraft-engine`
- **Before `/bm:verify-work`:** `cargo xtask ci` green, plus the benchmark recorded for the PR (AGENTS)
- **Max feedback latency:** to be fixed from the Wave 0 spike (NFP union only) and the 05-05 end-to-end `run_bench`, which writes the observed budget here (until then every cap is UNVERIFIED); any test that needs more than the per-run budget uses a bounded counter, never wall-clock assertions (AGENTS 28)

---

## Per-Task Verification Map

One row per task. Plan 05-NN, task N. Commands run from the nesting worktree (`/Users/ext-jorge.robles/Downloads/lasercraft/worktrees/stencilcraft-nesting`). Wave numbers are the frontmatter waves (05-01 is "Wave 0").

| Task | Wave | Req | Threat ref | Automated command | File exists |
|------|------|-----|------------|-------------------|-------------|
| 05-01-1 branch + worktree off origin/main + NEST-02 golden capture | 1 | (AGENTS 8) | T-05-01-02 | `git rev-parse --abbrev-ref HEAD` is `feature/polygon-nesting` plus symbol greps | n/a |
| 05-01-2 crate scaffold, lattice, RNG | 1 | NEST-04 | T-05-01-01 | `cargo test -p stencilcraft-nest && cargo xtask layers` | W0 |
| 05-01-3 test helpers + benchmark spike | 1 | NEST-01 | T-05-01-04 | `cargo test -p stencilcraft-nest --test it && cargo build --release -p stencilcraft-nest --example nfp_bench` | W0 |
| 05-02-1 region builder + A3 probe | 2 | NEST-03 | T-05-02-01, -02, -03 | `cargo test -p stencilcraft-nest --test it normalize` | W0 |
| 05-02-2 caps from spike + assumptions doc | 2 | NEST-01 | T-05-02-04 | `cargo build -p stencilcraft-nest` + grep of cap names and ASSUMPTION count | W0 |
| 05-03-1 exact predicates + Minkowski | 2 | NEST-01 | T-05-03-02, -04 | `cargo test -p stencilcraft-nest --test it geometry` | W0 |
| 05-03-2 convex decomposition | 2 | NEST-03 | T-05-03-01, -03 | `cargo test -p stencilcraft-nest --test it geometry` | W0 |
| 05-10-1 gate: confirm assumptions A-Q1..A-Q10 | 3 | NEST-01 | T-05-10-01 | Decision record in docs/nesting.md no longer pending (manual checkpoint; auto mode records confirm-all) | n/a |
| 05-10-2 gate: explicit operator answer on A-D13 (locked D-13) | 3 | NEST-01, NEST-07 | T-05-10-01 | `grep -n "^A-D13: .*, confirmed by operator$" docs/nesting.md` matches (never auto-decided) | n/a |
| 05-04-1 failing placement tests | 3 | NEST-01, NEST-03 | T-05-04-01 | `cargo test -p stencilcraft-nest --test it place --no-run` | W0 |
| 05-04-2 prepare + NFP + feasible region | 3 | NEST-01 | T-05-04-02, -03, -04 | `cargo build -p stencilcraft-nest && cargo clippy -p stencilcraft-nest --all-targets -- -D warnings` | W0 |
| 05-04-3 greedy placement + exact verifier + run | 3 | NEST-01, NEST-03 | T-05-04-01, -05 | `cargo test -p stencilcraft-nest` | W0 |
| 05-05-1 failing GA/determinism/cap tests | 4 | NEST-04 | T-05-05-01, -03 | `cargo test -p stencilcraft-nest --test it ga --no-run` | W0 |
| 05-05-2 seeded GA | 4 | NEST-04 | T-05-05-03 | `cargo test -p stencilcraft-nest --test it ga` | W0 |
| 05-05-3 caps up front + time valve (replay equality) + end-to-end run_bench | 4 | NEST-04 | T-05-05-01, -02, -05 | `cargo test -p stencilcraft-nest && cargo build --release -p stencilcraft-nest --example run_bench && cargo xtask layers` | W0 |
| 05-06-1 blocks from the document | 5 | NEST-06 | T-05-06-02, -03 | `cargo test -p stencilcraft-layout blocks_` | W0 |
| 05-06-2 outlines + polygon run to rigid affines + spacing 2 mm proof | 5 | NEST-01, NEST-03, NEST-06 | T-05-06-01, -04 | `cargo test -p stencilcraft-layout polygon_` | W0 |
| 05-06-3 outside shelf + skyline baseline + interlock-beats-skyline proofs + skipped-overlap notes | 5 | NEST-07, NEST-01, NEST-03 | T-05-06-05, -06 | `cargo test -p stencilcraft-layout polygon_interlock && cargo test -p stencilcraft-layout` | W0 |
| 05-07-1 NEST-02 golden + relative proof + polygon behaviour tests | 6 | NEST-02, NEST-05, NEST-06 | T-05-07-04 | `cargo test -p stencilcraft-engine nest_skyline_matches_golden_moves && cargo test -p stencilcraft-engine nest_old_payload && cargo test -p stencilcraft-engine nesting_packs_the_selection_onto_the_page_in_one_step` | partly (existing test) |
| 05-07-2 polygon handler + Effect::ShapesNested | 6 | NEST-02, NEST-04, NEST-05, NEST-06, NEST-07 | T-05-07-01, -02, -03, -05, -06 | `cargo test -p stencilcraft-engine nest && cargo check --workspace` | W0 |
| 05-07-3 desktop/CLI/MCP parity | 6 | NEST-05 | T-05-07-03 | `cargo test -p stencilcraft-mcp shapes_nest` | W0 |
| 05-08-1 panel fields, preview skip, status text | 7 | NEST-07 | T-05-08-01, -02, -03 | `cargo test -p stencilcraft nesting` | W0 |
| 05-08-2 MCP text + docs | 7 | NEST-05, NEST-07 | T-05-08-03 | greps on docs/mcp.md, NOTICE and `cargo test -p stencilcraft-mcp` | W0 |
| 05-09-1 hostile-input sweep | 8 | NEST-01, NEST-04, NEST-05 | T-05-09-01, -02, -03 | `cargo test -p stencilcraft-nest hostile && cargo test -p stencilcraft-layout polygon_hostile && cargo test -p stencilcraft-engine nest_hostile` | W0 |
| 05-09-2 full gate + benchmark record + mats.rs empty-diff vs base | 8 | all | T-05-09-05 | `cargo xtask ci && git diff <base> -- crates/layout/src/mats.rs` (empty) | n/a |
| 05-09-3 human-verify: panel selector, status line with outside list, undo, responsiveness (macOS menu) | 8 | NEST-05, NEST-07 | T-05-08-01, -03 | manual checkpoint (the two Manual-Only Verifications below) | n/a |

Sampling continuity: every task has an automated command, except the two 05-10 gate checkpoints, which are surrounded by automated tasks.

The requirement-to-behaviour map below is the contract each row comes from.

| Req ID | Behaviour (a relation, not an exact value) | Test type | Automated command | File exists |
|--------|--------------------------------------------|-----------|-------------------|-------------|
| NEST-01 | No pair of placed parts overlaps, checked independently of the nester's own predicates (intersection area via `try_boolean` ≤ eps); pairwise distance ≥ spacing − tolerance; every part inside the sheet; exact fit and touching are accepted | integration + seeded fixtures | `cargo test -p stencilcraft-nest --test it` | ❌ W0 |
| NEST-02 | With `algorithm` absent or `skyline`, the command and its result equal today's behaviour; the old JSON payload round-trips; the existing engine test is untouched | unit | `cargo test -p stencilcraft-engine nesting` | partly |
| NEST-03 | Interlocking saves material: two L shapes that `nest_on_page` cannot fit on a 60x50 page are all placed with `algorithm_used = polygon`; on a 100x100 page polygon used bounding-box area is strictly smaller than skyline's | integration | `cargo test -p stencilcraft-layout polygon_interlock` | ❌ W0 |
| NEST-03 | A part sits inside a frame's hole and is reported in `in_holes`; with `part_in_part=false` it does not; two L shapes use less used bounding box than skyline on the same page | integration | `cargo test -p stencilcraft-nest part_in_part`, `cargo test -p stencilcraft-layout polygon` | ❌ W0 |
| NEST-04 | Same input, seed and generations give identical placements (also with the NFP cache cap at 0); a cap returns a valid non-empty result with `stopped_by` set; fitness never worsens across generations | unit/integration | `cargo test -p stencilcraft-nest ga` | ❌ W0 |
| NEST-05 | One `engine.undo()` restores every position, including parts left outside; CLI, MCP and control give the same placements for the same command JSON | engine + mcp | `cargo test -p stencilcraft-engine nest` | ❌ W0 |
| NEST-06 | Each affine has an orthonormal linear part with determinant 1; shape paths equal `affine * original`; operations, memberships and groups are unchanged | engine | same | ❌ W0 |
| NEST-07 | The result lists the outside ids and a utilisation in (0,1]; outside parts overlap neither the sheet nor each other; the panel's status string comes from a pure formatting function | unit | `cargo test -p stencilcraft nesting` | ❌ W0 |
| D-09 blocks | An `attach` set and a `Document.groups` group move as one block with offsets preserved; a shape in two layers moves once; hidden and Guide shapes are skipped; a nested group resolves to its outermost | unit | `cargo test -p stencilcraft-layout blocks` | ❌ W0 |
| Hostile input (AGENTS 29) | NaN, infinite and huge coordinates, empty or 1–2 point rings, duplicate points, bow-ties, zero area, thousands of vertices, a rotations list with NaN/huge/duplicates, `generations = u32::MAX`, negative or NaN spacing, `time_limit_s` NaN: each gives `Err` or a valid result, never a panic or a hang | sweep in `tests/it` | `cargo test -p stencilcraft-nest hostile` | ❌ W0 |

Fixtures are generated in code (no files, AGENTS 24): rectangles, L shapes, a frame with a hole, flattened circles, regular n-gons, and random star-shaped polygons from the project's SplitMix64.

---

## Wave 0 Requirements

- [ ] `crates/nest` scaffold, manifest, an entry in the `xtask` layers list, `tests/it/main.rs`
- [ ] Benchmark spike: NFP union cost and the `TooComplex` rate; its results fix the caps before anything else is locked
- [ ] Test that `try_normalize` returns the expected orientation and holes for lattice input (assumption A3)
- [ ] Test helpers: an independent overlap and spacing checker, and the random star-polygon generator
- [ ] Operator decisions on open questions 1, 2 and 3 of the research, before plans fix behaviour

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| The Nesting panel offers the Skyline / Polygon selector and shows utilisation and the parts left outside | NEST-07 | The menu entry is only drawn in the macOS system menu bar and nothing in this repo clicks it by hand | Open the app, Object ▸ Replicate ▸ Nesting…, choose Polygon, run on a few selected shapes, read the status line, undo once |
| The panel stays responsive in polygon mode | NEST-05 | Needs a real window and a real frame loop | Run polygon mode on a larger selection; the window must keep repainting and the run must not repeat on every parameter change |

---

## Validation Sign-Off

- [ ] All tasks have an `<automated>` verify or a Wave 0 dependency
- [ ] Sampling continuity: no 3 consecutive tasks without an automated verify
- [ ] Wave 0 covers every MISSING reference above
- [ ] No watch-mode flags
- [ ] Feedback latency fixed from the benchmark spike
- [ ] `nyquist_compliant: true` set in the frontmatter

**Approval:** pending
