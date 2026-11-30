# Phase 5: Shape Compaction (Nesting) - Research

**Researched:** 2026-11-30
**Domain:** 2D irregular nesting (no-fit polygons by Minkowski sums, seeded genetic search) in a Rust workspace
**Confidence:** MEDIUM (stack and integration points HIGH, read from code; algorithm design MEDIUM, from own reasoning; performance LOW, nothing measured)

Provenance tags: `[VERIFIED: file]` read first-hand in this session; `[CITED: url]`; `[ASSUMED]` / UNVERIFIED = training knowledge or reasoning, not checked. Code lives in `/Users/ext-jorge.robles/Downloads/lasercraft/worktrees/stencilcraft-ui-port` (called `$UI` below). No git command was run and nothing was built or executed.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- **D-01** New workspace crate `crates/nest` in StencilCraft (no egui, wasm-buildable), API designed to be upstreamed to craft-libs later. Not in craft-libs now, not inside `crates/layout`.
- **D-02** Reimplement in Rust from the algorithm's behaviour; no port of `svgnest.js`, no bundled third-party code. Cite SVGnest (MIT, Copyright (c) 2015 Jack Qiao) as the algorithm source in NOTICE and docs.
- **D-03** No-fit polygons by Minkowski sums over convex decomposition (robust for concave parts, deterministic). Needs a reliable polygon union.
- **D-04** Reuse workspace primitives: `vectorcraft-pathops` (offset, simplify, booleans), `crates/kerf` offset, `stencilcraft_geom` (flattening, signed area, bounds). No new polygon dependency; write only convex decomposition and the Minkowski sum.
- **D-05** Curves are flattened (default tolerance 0.1 mm, configurable) only to compute placements; the rigid transform is then applied to the exact path.
- **D-06** Part spacing is a fixed value in mm (default 0), independent of kerf.
- **D-07** Reproducibility is defined over seed + generation count. A time cap is only a safety valve: it returns the best result so far and reports that it fired.
- **D-08** Rotations range over [0, 360); the set is configurable.
- **D-09** A piece is a single shape or a rigid block. Both a `Document.groups` group and a set of shapes sharing `production.attach` move and turn as one block.
- **D-10** Scope is the selection, or every selectable visible shape when nothing is selected.
- **D-11** One sheet, and it is the design page (`board`), as `nest_on_page` does today. Mats stay with `layout_mats`. Multiple sheets are a later phase.
- **D-12** Extend `shapes.nest` with optional fields (algorithm, seed, generations, allowed rotations). Without them it behaves exactly as today (NEST-02).
- **D-13** The algorithm choice lives in the existing Object > Replicate > Nesting... panel: a Skyline / Polygon selector, and seed and generations in polygon mode. No new action in the selection bar.
- **D-14** Parts that do not fit: the ones that fit are placed on the sheet and the rest are left outside the sheet, in one undo step, with the utilisation and the list of parts left outside in the result and the status bar. Assumed, to confirm in planning: the parts outside are stacked beside the sheet's edge without overlapping each other; this belongs to the polygon mode, and skyline keeps failing as a whole unless the client opts in.

### Claude's Discretion
- GA defaults (population, generations), the default rotation set, convex-decomposition method, and the exact layout of the parts left outside the sheet.

### Deferred Ideas (OUT OF SCOPE)
- Multiple sheets and overflow to new sheets.
- Spacing derived from the operations' kerf.
- Operation-aware nesting (memberships follow the shape id).
- LaserWeb-style operation types.
- Menu bar visibility on macOS; a Nest action in the selection bar.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| NEST-01 | Opt-in polygon nester, NFP placement, spacing, rotations, no overlap | Sections 1-3, Architecture; exact integer verifier makes no-overlap independent of the union |
| NEST-02 | Skyline stays default, output unchanged | Integration: serde-default fields, new code path only, `layout_mats`/`nest_on_page` untouched |
| NEST-03 | Part-in-part | Holes of the union of NFP pieces are feasible regions; `part_in_part` switch |
| NEST-04 | Seeded GA, bounded, reproducible, cap returns best so far | GA behaviour, SplitMix64, determinism checklist, caps, injected clock |
| NEST-05 | One undo step, identical from desktop/CLI/MCP | One `shapes.nest` command through `vector_transform` loop; panel preview pitfall |
| NEST-06 | Rigid moves only | Affine = translate * rotate_about; test on the linear part |
| NEST-07 | UI shows utilisation and unplaced parts | New `Effect` variant; panel status line |
</phase_requirements>

## Summary

The existing nester is a box packer (`nest_on_page` -> `Packer` -> `skyline_fit`) and is wired to `shapes.nest`. The phase adds a second, opt-in path: part outlines are flattened, inflated by half the spacing, snapped to an integer lattice, decomposed into convex pieces, and no-fit polygons are built as unions of convex Minkowski sums using integer arithmetic. The only polygon union needed is `vectorcraft-pathops`, which exists and is robust-by-design (linesweeper). What is missing in the workspace, verified: **convex decomposition, Minkowski sum, point/convex-polygon predicates, an RNG, and a tolerance-driven flattener wired to the polygon pipeline** (kurbo has `flatten(path, tolerance, cb)`).

The central design move is **"union proposes, exact integer test disposes"**: candidate positions come from the boundary of the feasible region computed with pathops, but every chosen position is re-verified with exact integer convex-piece tests before it is accepted. Overlap-freedom then depends on integer arithmetic, not on the float union. Working in integer lattice units (1 unit = 1 µm) also makes pathops' absolute tolerances (1e-6 floor, 0.01 refit) meaningful and tiny relative to the grid.

Search is a small seeded GA over (order, rotation) with SVGnest-like behaviour (read from its public README and `svgnest.js`, behaviour only). Determinism is achievable by construction, with three named risks: libm `sin/cos` are documented non-deterministic across platforms (so use exact integer rotation for multiples of 90 degrees and lattice rounding otherwise), `std::time::Instant` on wasm (inject a clock callback), and any hash-ordered iteration (ban). Performance is the largest unknown: nothing was measured; the plan must start with a benchmark spike and ship hard caps.

**Primary recommendation:** Build `crates/nest` as a pure-geometry crate (rings in, placements out; depends on `kurbo`, `vectorcraft-geom`, `vectorcraft-pathops`, `serde`, `thiserror` only), put the document adapter (pieces, groups, flattening, spacing inflation, outside-sheet layout) in `crates/layout`, and add a new `Effect::ShapesNested` plus optional serde-default fields on `shapes.nest`. Start the first plan with a benchmark spike of NFP-union cost.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Convex decomposition, Minkowski, NFP, GA, RNG | `crates/nest` (pure geometry, no doc) | - | D-01; upstreamable; no `stencilcraft-doc` dependency |
| Pieces from Document (selection, groups, attach, hidden/Guide, dedup), flatten + inflate by spacing, outside-sheet layout | `crates/layout` (new module, `collect_pieces` untouched) | - | Needs `Document`; already owns `nest_on_page`; AGENTS "app policy stays in the app" |
| Command, validation of params, undo step, `vector_transform` | `crates/engine` | - | AGENTS "everything is a command" |
| Clock for the time valve | `crates/engine` (native `Instant`), none on wasm | `crates/nest` takes a `should_stop` callback | `Instant` is not usable on wasm32-unknown-unknown [ASSUMED] |
| Panel fields, status text | `apps/stencilcraft/src/effects.rs` | - | Panel only builds the same command |
| MCP tool text, docs | `crates/mcp/src/lib.rs`, `docs/mcp.md`, `NOTICE` | - | Contract parity |

## Standard Stack

### What exists (read first-hand)

| Item | Where | Signature / fact | Use |
|------|-------|------------------|-----|
| Booleans | `vectorcraft-pathops` pinned rev `6b3a6b8788ebcb420d69449199cbdf323888d27e`, checkout `~/.cargo/git/checkouts/vectorcraft-56129692b9150ee9/6b3a6b8/crates/pathops` [VERIFIED: boolean.rs] | `enum BoolOp { Union, Intersect, Difference, Xor }`; `boolean(a,&FillRule,b,&FillRule,op)->PathData` (empty on error); `try_boolean(a,ra,b,rb,op,precision)->Result<PathData,PathOpsError>`; `try_boolean_n(&[(&PathData,FillRule)], pred: Fn(&[bool])->bool)->Result<PathData,_>`; `try_unite_all`, `try_unite_all_with(paths, precision)` (drops slivers thinner than `precision`); `try_normalize(path, rule)`; `try_area(path, rule)` | NFP piece union; feasible region = sheet AND NOT any NFP via `try_boolean_n`; normalise inputs |
| Errors | pathops `lib.rs` | `PathOpsError { NonFinite, OpenPath, Degenerate, TooComplex }` | Treat every `Err` as "this candidate set unusable", never unwrap |
| Budget | `budget.rs` | `MAX_SEGMENT_PAIRS = 1 << 22`: counts overlapping segment-bbox pairs; above it the op fails `TooComplex` | Real limit for NFP unions (see Pitfalls) |
| Tolerance | `boolean.rs` `eps_for` | sweep eps = `max(max|coord| * f64::EPSILON * 64, 1e-6)` (absolute, in input units); `DEFAULT_PRECISION = 0.01` refit | Work in lattice units so these are sub-grid |
| Offset | pathops `offset.rs` | `offset_path(&PathData, delta, Join, miter_limit)->PathData` (positive grows; curve-preserving, may return curves) | Not used directly; kerf wraps it |
| Kerf offset | `$UI/crates/kerf/src/lib.rs` [VERIFIED] | `offset_path(&BezPath, distance_mm, &OffsetOptions)->Result<BezPath,KerfError>` (positive grows solid, holes shrink; flattened polyline output; handles holes by containment); `offset_closed_polygon(&[Point], delta, miter_limit)->Vec<Point>`; `JoinStyle {Miter, Round, Bevel}` | Spacing inflation of a whole shape (Round join keeps the true distance) |
| Geometry | `$UI/crates/geom/src/lib.rs` [VERIFIED] | `path_to_polylines(&BezPath, steps)` (fixed samples per segment, NOT tolerance-driven); `signed_area(&[Point])`; `bounds_of_shape`, `bounds_of_points`; `MM_EPSILON = 1e-9` | Bounds, area. D-05's 0.1 mm tolerance needs `kurbo::flatten` instead |
| Flattening | `kurbo-0.13.1` `bezpath.rs:622` [VERIFIED] | `pub fn flatten(path: impl IntoIterator<Item=PathEl>, tolerance: f64, callback: impl FnMut(PathEl))` | Tolerance-driven flatten (workspace already depends on kurbo 0.13) |
| PathData | `vectorcraft-geom` `path.rs` | `PathData::from_bezpath(&BezPath)`, `.to_bezpath()`, `FillRule {NonZero (default), EvenOdd}` | Bridge to pathops (kerf already does this) |
| Existing nester | `$UI/crates/layout/src/mats.rs` | `nest_on_page(doc, ids, page: Rect, spacing_mm, rotation_step_deg)->Result<Vec<(Vec<u64>, Affine)>>`; private `collect_pieces`, `Packer`, `skyline_fit`, `angles`; `MAX_PIECES = 10_000`; spacing 0..=100; step 0 or 1..=180 (at most 36 angles in [0,180)) | Reference/baseline; must not change |
| Engine | `$UI/crates/engine/src/lib.rs` | `Command::ShapesNest { ids, #[serde(default)] spacing_mm, #[serde(default)] rotation_step_deg }` (line ~477); handler ~1957 calls `unique_ids`, `nest_on_page`, then `self.vector_transform(&shape_ids, map, NAME)` per piece, returns `Effect::ShapesEdited { ids: moved }`; test `nesting_packs_the_selection_onto_the_page_in_one_step` (~4081) asserts in-bounds and one `undo()` restores | Extension point |
| `vector_transform` | engine ~3011 | applies `object.transform` to the VectorCraft session with the affine (translation scaled by `POINTS_PER_MM`) then `sync_doc_from_session`; rigid by construction if the affine is | Reuse as is |
| Panel | `$UI/apps/stencilcraft/src/effects.rs` | `EffectDef{kind: Nesting, command: "shapes.nest", target: Shapes, fields:[num spacing_mm 0..100, num rotation_step_deg 0..180]}`; field kinds `Num`, `Int`, `Bool`, `Choice`; defaults `{"spacing_mm":2.0,"rotation_step_deg":90.0}` (~577) | Add `choice`, `int` fields |
| MCP | `$UI/crates/mcp/src/lib.rs:984` | tool table row `("shapes_nest","shapes.nest","Nesting: ... Args: ids, spacing_mm, rotation_step_deg (0 = upright).")` | Update text |
| Docs | `$UI/docs/mcp.md` | grep: `shapes.nest` is **not documented** in docs/mcp.md (only a general `nest` mention at line 379 for mats). `docs/reference-apps.md:225` mentions the panel | Add the contract (CONTEXT assumed it existed) |
| Layering | `$UI/xtask/src/main.rs:103` | hard-coded manifest list; forbids egui/eframe/winit/rfd/ui-egui in listed crates | Add `"crates/nest"` to the list |
| Document model | `craft-stencilcraft-document` (rev `fdef1e0`, `~/.cargo/git/checkouts/craft-libs-d830b991a08c6c3d/fdef1e0/crates/stencilcraft-document/src`) [VERIFIED] | `Document.groups: Vec<Group{id,name,children: Vec<GroupChild::{Shape(u64),Group(u64)}>}>`; `group_parent_map()`, `group_chain(child)->Vec<u64>` (outermost first), `group_shapes(id)->Vec<u64>` (nested included, doc order); `Layer{visible, locked, members}`; `Shape.production.attach: Option<u64>`; `Shape::cut_path()` (drops `hidden_contours`) | Block resolution |

### What is MISSING (must be written, safe Rust, no new dependency)

1. Convex decomposition of a polygon with holes (D-04 says write it).
2. Minkowski sum of two convex polygons, and point-in-convex / convex-vs-convex strict-overlap predicates (integer).
3. Seeded RNG (SplitMix64) and the GA.
4. Tolerance-driven flatten of a `BezPath` into rings (thin wrapper over `kurbo::flatten`).
5. Outside-the-sheet shelf layout.
6. A document-to-blocks collector that deduplicates shapes and understands `Document.groups`.

No new crate dependency is needed. Package Legitimacy Audit: **no external packages are added** (`kurbo`, `serde`, `thiserror`, `vectorcraft-geom`, `vectorcraft-pathops` are already in `[workspace.dependencies]` [VERIFIED: Cargo.toml]); slopcheck not applicable. `linesweeper 0.5.0` (used by pathops) is MIT OR Apache-2.0 [VERIFIED: registry Cargo.toml].

### `crates/nest` manifest (mirror `crates/layout`/`kerf`)

```toml
[package]
name = "stencilcraft-nest"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true
description = "Polygon nesting: no-fit polygons from convex Minkowski sums and a seeded genetic search"

[dependencies]
kurbo = { workspace = true }
serde = { workspace = true }
thiserror = { workspace = true }
vectorcraft-geom = { workspace = true }
vectorcraft-pathops = { workspace = true }

[lints]
workspace = true
```
Plus root `Cargo.toml`: `stencilcraft-nest = { path = "crates/nest" }` in `[workspace.dependencies]` (members glob `crates/*` already covers it), `stencilcraft-nest = { workspace = true }` in `crates/layout/Cargo.toml`, and `"crates/nest"` in the `xtask` layers list. Layer position: below `layout` (layout depends on nest), same level as `kerf`/`geom`; nest depends on neither `doc` nor `engine`. [VERIFIED: layers rule is manifest text search only.]

## Architecture Patterns

### Data flow

```
shapes.nest {algorithm: polygon, ids, spacing, rotations, seed, generations, ...}
   |  engine: validate (finite, caps), unique_ids, algorithm == skyline -> UNCHANGED path
   v
layout::nest_polygons(doc, ids, page, opts)            [crates/layout, new module]
   1. blocks = resolve(ids): dedup shape ids; visible, non-Guide, non-hidden; union-find over
      attach id and OUTERMOST group (D-09); any selected member selects the block
   2. per block: shapes' cut_path -> kurbo::flatten(tol) -> rings -> kerf offset +spacing/2+tol
      -> pathops try_normalize -> (block union via try_unite_all) -> Vec<Ring> outer+holes (mm)
   v
nest::run(parts: Vec<PartInput{rings}>, sheet: Rect, NestOptions, should_stop) -> NestResult
   a. per (part, rotation): rotate rings (exact integer for k*90 deg), snap to lattice (1 um),
      clean (dedupe, drop collinear), decompose -> Vec<ConvexPiece> (+ hull fallback)
   b. GA over genes (order, rotation index); fitness by PLACE(gene):
        for each part in order: IFP rect; NFP vs each placed part (cached union of convex sums);
        feasible = IFP minus union(NFPs) via try_boolean_n; candidates = vertices of the feasible
        region + IFP corners; pick best by gravity/width; EXACT verify; else next candidate; else unplaced
   c. best gene -> placements (displacement in lattice units, rotation index) + unplaced list
   v
layout: affine_i = translate(d_i) * rotate_about(deg_i, block centre); unplaced blocks -> shelf beside sheet
   v
engine: for (ids, affine) { vector_transform } ; Effect::ShapesNested{...}   (one run = one undo step)
```

### Recommended structure

```
crates/nest/src/
  lib.rs          # pub API: PartInput, NestOptions, NestResult, Placement, run()
  lattice.rs      # f64 mm <-> i64 lattice, exact rotate (k*90), rounding, caps
  decompose.rs    # clean ring, hole bridging, ear clipping, Hertel-Mehlhorn, hull fallback
  minkowski.rs    # convex sum by edge merge, convex strict-overlap predicate
  nfp.rs          # NFP(A,B) = union of piece sums via pathops; cache; feasible region
  place.rs        # one gene -> placements (candidate choice, exact verify)
  ga.rs           # population, mutation, crossover, selection
  rng.rs          # SplitMix64
crates/layout/src/nest_polygons.rs   # blocks, flatten, inflate, shelf-outside layout
```

### 1. Minkowski sum and NFPs (Research Q1)

**Definition.** With B's polygon expressed in absolute coordinates and the moving displacement `d` applied to B, B at `d` overlaps A iff `d` is in the interior of `A ⊕ (-B)` (point reflection of B through the origin). Touching (boundary) is allowed. [Standard result; ASSUMED from training, but easy to test with unit fixtures.]

**Algorithm.** Decompose A and B into convex pieces `{a_i}`, `{b_j}`. For each pair compute the convex Minkowski sum `a_i ⊕ (-b_j)` by merging the two edge sequences (both counter-clockwise, start from the lowest-then-leftmost vertex, advance the edge with the smaller polar angle decided by an integer cross product; equal angles advance both and add the edge vectors, which also removes collinear points). Cost O(|a_i| + |b_j|) per pair, `k_A * k_B` pairs. NFP = union of all sums, done once through `try_unite_all` (NonZero).

**Complexity.** Pairs `k_A*k_B`; output segments about `k_A*k_B*6`. The union's cost is driven by overlapping segment-bbox pairs, which is large because NFP pieces overlap heavily. This is the limiting factor (see Q5). [ASSUMED, not measured]

**Part with holes (A has holes).** Decompose the *solid* (outer minus holes) into convex pieces, so solid pieces tile the solid exactly. The union of sums then covers every displacement at which B touches the solid. Displacements at which B sits **inside a hole** are exactly the *holes (bounded complement faces) of the union*. So part-in-part needs no special algorithm: the feasible region computed as `sheet AND NOT union(NFPs)` automatically contains those faces. If a hole is too small, no face exists. `part_in_part = false` simply replaces each part by its outer contours (fills the holes) before decomposition (cheaper, SVGnest's default is also off [CITED: github.com/Jack000/SVGnest README]).

**Inner-fit (sheet).** The sheet is a rectangle (D-11), so the inner-fit region is exactly a rectangle: displacement `d.x in [sheet.x0 - minx(B), sheet.x1 - maxx(B)]`, same for y (sheet inflated by `spacing/2` so parts may touch the edge, matching the skyline, which lets the last piece touch the edge [VERIFIED: `Packer::new_bin` width + spacing]). Empty range means that rotation cannot fit. No general IFP code needed this phase.

**Numeric strategy (decision).** Everything geometric inside `nest` runs on an **i64 lattice, 1 unit = 1 µm (0.001 mm)**, predicates in `i128`.
- Snap after rotation and inflation, then clean (dedupe, remove exactly collinear vertices by integer cross == 0). Sums of lattice points are lattice points, so the Minkowski sums are exact; orientation and angle ordering are exact (no epsilons).
- Hand pathops coordinates **in lattice units** (integer-valued f64 are exact below 2^53). Its sweep eps floor 1e-6 and refit 0.01 are then 1e-6 and 0.01 µm: far below the grid. [VERIFIED: `eps_for`; the units argument is reasoning]
- Cap |coordinate| to 100 000 mm = 1e8 units so products (1e16) stay far from i128 limits and f64 integer exactness; reject larger input (non-finite and huge values are hostile input).
- Union output vertices at crossings are non-integer. Round to the lattice, and try the four floor/ceil neighbours; the exact verifier (below) decides.
- Safety margin: inflate by `spacing/2 + flatten_tol_effect + 1 unit`. Flattening chords of convex curves lie inside the curve by up to tol, so without extra inflation exact curves can overlap by about tol. Effective gap is then `spacing + up to ~2*tol`; **document it** (default tol 0.1 mm gives up to 0.2 mm extra at spacing 0). Alternative: lower the default tol for the nester to 0.05 mm. Decision for planning (see Open Questions).

**Exact verifier ("union proposes, integer disposes").** For the chosen candidate displacement `d` of part B against each placed part A: for every convex piece pair, test strict interior overlap with a separating-axis check over both pieces' edge normals in `i128`; reject on any overlap, with a bbox pre-reject per part. Run it only on the best few candidates in fitness order; on rejection take the next. This makes NEST-01 "never overlap" hold even if the float union is wrong, and turns union failures (`TooComplex`) into "fewer candidates", never a wrong placement.

**Exact fit.** A feasible set can have zero area (a 100x100 part on a 100x100 sheet: the inner-fit rectangle is one point; two parts that exactly tile). `try_boolean_n` will return no contour. Always add the inner-fit rectangle corners as candidates and let the exact verifier accept them (touching is not strict overlap).

**Failure modes and handling**

| Failure | Cause | Handling |
|---------|-------|----------|
| Collinear / duplicate points | flatten, offset, snapping | exact clean pass before decompose; sum merges equal-angle edges |
| Touching edges between pieces | shared diagonals from triangulation | harmless: sums overlap heavily; union fills |
| Slivers | rounding after union | `try_unite_all_with(.., precision)` with a precision about 1 unit, not the 0.01-mm default semantics (units are lattice here); verifier is the guard |
| Self-touching outline / bow-tie | art, compound with overlaps | `try_normalize(EvenOdd or NonZero?)` first (see Open Q4); if decomposition stalls, **fallback to the part's convex hull** (conservative: never overlaps, loses concave fit and part-in-part for that part) and report it |
| Holes | compound paths | solid decomposition via bridging (Q2) |
| `TooComplex` / `Degenerate` / `NonFinite` | pathops budget | candidate set for that gene step is empty, part becomes unplaced for this gene (GA will avoid), never an error to the user unless every gene fails; log counts in the report |

### 2. Convex decomposition (Research Q2)

| Method | Steiner points | Holes | Determinism / lattice | Verdict |
|--------|----------------|-------|-----------------------|---------|
| Ear clipping + Hertel-Mehlhorn merge | none (original vertices only) | via bridge edges, then clip | exact on integers | **Chosen.** At most 4x the optimal piece count (ASSUMED, textbook bound), O(n^2) |
| Bayazit | adds Steiner points at ray intersections | needs bridging too | fractional points leave the lattice, breaking exact sums | Rejected |
| Keil-Snoeyink optimal | none | no | O(n + r^2 min) but complex | Rejected: complexity not justified |
| Trapezoid / monotone partition | adds points | | | Rejected |

Procedure: (1) orient outer CCW, holes CW (integer signed area); (2) bridge each hole, rightmost hole vertex first, to a mutually visible outer vertex (cast a ray in +x, pick the nearest hit edge endpoint with max x, correct for reflex vertices inside the triangle, standard "ear clipping with holes" technique; ASSUMED from training, write from this description); the result is one weakly simple polygon with the bridge vertices duplicated; (3) ear clip with exact predicates, excluding coincident (bridge-duplicate) vertices from point-in-triangle tests; bound iterations at n^2 and, if no ear exists, return `Err(Degenerate)`; drop zero-area triangles; (4) HM: visit diagonals in a deterministic order (by index), remove a diagonal if the merged polygon stays convex (check the two endpoint angles with integer cross); (5) caller falls back to the hull on error. Pure integer, deterministic, no allocation surprises, no panics (use `.get()`, loop caps).

### 3. SVGnest behaviour (Research Q3; behaviour only, nothing copied)

Files read, with licence:
- `https://raw.githubusercontent.com/Jack000/SVGnest/master/LICENSE.txt`: MIT, "Copyright (c) 2015 Jack Qiao" [VERIFIED: fetched].
- `.../readme.md` and the repo front page: covered by the repository MIT licence [CITED: github.com/Jack000/SVGnest].
- `.../svgnest.js`: header states MIT [VERIFIED: fetched; the fetch tool summarised it, no file text reproduced here].
- NOT read: anything under `util/` (third-party, licences unverified, per the brief). The placement worker (where candidate choice and fitness live) is under `util/`, so **candidate choice and fitness below come from the README only, plus our own design**. Gravity is not named as implemented in the README [CITED].

Behaviour (own words):
- **Placement:** an NFP is the set of positions where a part touches the already-placed parts without overlapping; the part is put at a point on the NFP chosen by unspecified "heuristics"; an inner-fit polygon keeps the part in the bin; with several placed parts the NFPs are combined; larger parts go first [CITED: README]. Our heuristic (own design): among feasible-region vertices pick the one minimising the resulting bounding width of all placed parts, then lowest y, then lowest x (deterministic tie-break by candidate index).
- **Fitness**, in priority order: fewest unplaceable parts, fewest bins, then smallest width of placed parts [CITED: README]. With one sheet: `(unplaced count, unplaced area, used bbox area anchored at the sheet origin, sum of part centre x+y)` lexicographic, lower is better.
- **GA** [VERIFIED by reading svgnest.js, summarised]: defaults spacing 0, curve tolerance 0.3, rotations 4, population 10, mutation rate 10 (percent), part-in-part off, explore-concave off. Individual = (order, rotation per part). First individual: parts sorted by decreasing area, each with a random rotation among the evenly spaced angles that fits the bin's bbox; remaining population = mutated copies. Mutation: each position independently with probability rate/100 swaps with its neighbour; a separate roll re-picks a random valid rotation. Crossover: single point at a random 10-90% position; child takes parent 1 prefix with its rotations, then the rest from parent 2 in its order, skipping duplicates. Elitism: best individual carried over; parents chosen by sorted-rank-weighted pick, distinct; each mating gives two mutated children; population-1 new individuals per generation. Unevaluated individuals are evaluated one by one (fitness is cached on the individual).
- Our defaults (Claude's discretion; **UNVERIFIED performance**): population 10 (cap 40), mutation 10%, generations 10 (cap 100), rotations from `rotation_step_deg` over [0,360) with default 90 (cap 72 angles), seed 1. Cache fitness by gene so unchanged elites and duplicate children are not re-placed; count generations, not evaluations.

### 4. Deterministic RNG and reproducibility (Research Q4)

Use **SplitMix64** (~10 lines): `state += 0x9E3779B97F4A7C15; z = ...` xor-shift-multiply finalizer; `next_u64`; bounded integer by multiply-shift `((x as u128 * n as u128) >> 64) as usize` (no modulo loop, identical on wasm); float in [0,1) by `(x >> 11) as f64 * 2^-53`. A distinct seed per run is `seed` itself; seed 0 is valid. No `rand` crate. (Choice of SplitMix64 is reasoning; its quality suffices for GA shuffling. ASSUMED.)

Must be fixed for cross-platform reproducibility:
1. **No `HashMap`/`HashSet` iteration**; use `Vec`/`BTreeMap`. All sorts: `sort_by` (stable) with `total_cmp` plus an index tie-break; never `sort_unstable_by` on floats.
2. **Integer geometry** removes float summation-order issues in placement. Fitness sums use `i128`/integers; any float (utilisation) is computed once at the end from integers.
3. **Rotation:** `f64::sin/cos` are documented as non-deterministic across platform, Rust version, even between calls [CITED: doc.rust-lang.org/std/primitive.f64.html "Unspecified precision"]. Mitigation: angles that are multiples of 90 degrees use exact integer rotation (swap/negate); other angles are computed once per angle in the adapter, rotate the *mm* ring, then round to the lattice (an ulp difference only matters if a coordinate lands on an exact .5 µm tie: possible, rare). State as a documented residual risk; reproducibility is guaranteed bit-for-bit only where the platform libm agrees. Test: golden placements for a 90-degree-only fixture are asserted across targets; non-90 fixture asserted self-consistent only.
4. pathops float code uses basic IEEE ops (add/mul/div/sqrt are correctly rounded; Rust does not auto-fuse FMA), and inputs here are lines, so no libm in the union for line inputs. [ASSUMED: not audited in linesweeper]. Because pathops only proposes candidates and the verifier decides, a cross-platform union difference could still change *which* candidate list ordering results; mitigation: sort candidates by an integer key before use, so order never depends on contour order output by the union.
5. Time valve is the only nondeterministic stop: report `stopped_by: time`; `generations_run` is always reported so a client can replay with `generations = generations_run`.
6. **Clock:** `std::time::Instant::now()` is unsupported on wasm32-unknown-unknown [ASSUMED]. `nest::run` takes `should_stop: &mut dyn FnMut() -> bool` called between placements; the engine supplies an `Instant`-based closure only under `cfg(not(target_arch = "wasm32"))`. Note the workspace "wasm" check is currently only "dependencies stay wasm-buildable on paper" [VERIFIED: docs/development.md:94]; so a real wasm compile of `nest` is not verified by CI and should be added to Wave 0 as a manual `cargo check -p stencilcraft-nest --target wasm32-unknown-unknown` if the target is installed (`rustup target list --installed` printed nothing here, so it is not).

### 5. Performance and caps (Research Q5) - nothing measured, LOW confidence

Reasoning only [ASSUMED]: realistic user jobs are 5-100 parts, 20-400 vertices each after flatten at 0.1 mm; decomposition gives roughly 4-30 convex pieces per part. One NFP of two 20-piece parts = 400 sums, about 2 400 segments; unions of this size are plausibly milliseconds to tens of ms each, but the segment-bbox overlap count could approach `MAX_SEGMENT_PAIRS` (4 194 304) for high-piece parts, so a `TooComplex` path must be a normal outcome. One placement step unions up to `(placed)` NFPs plus the sheet; one individual costs `N` steps; a run costs about `generations * (population-1)` individuals.

Caps (all enforced up front with a clear error, none via panic):

| Cap | Proposed | Reason |
|-----|----------|--------|
| Parts in polygon mode | 200 | cost grows about N^2 steps; skyline keeps `MAX_PIECES` 10 000 |
| Vertices per ring after flatten+simplify | 2 000; total 20 000 | decomposition O(n^2) |
| Convex pieces per part-rotation | 32; above it use the hull fallback | pathops `TooComplex` guard |
| Rotation angles | 72 | cache size |
| Population / generations | 40 / 100 | bounded time |
| Time valve | default 10 s, max 120 s, via `should_stop` | D-07 |
| NFP cache | cap total stored vertices (e.g. 4 M); when full stop inserting (no eviction) | memory; cache must be a pure memo so results never depend on it (test) |
| Coordinates | abs <= 100 000 mm | integer safety |
| Spacing | 0..=100 (as today) | consistency |

Planning must include an early **benchmark spike** (random star-shaped polygons at 10/50/200 parts, 20/100/400 vertices, record ms per NFP, per individual, `TooComplex` rate) before locking the defaults above; per AGENTS "performance-sensitive work adds a bench run before/after".

Cache key: `(part_kind_a, rot_a, part_kind_b, rot_b)` where identical copies (same shape polygon) share a kind id; stored NFP is relative (reference at origin) and translated by the placed part's displacement (integer) at use.

### 6. Parts that do not fit (D-14, Research Q6)

Unplaced parts must be physically moved off the sheet, otherwise they stay overlapping the nested ones wherever they were. Shelf layout (own design, deterministic): blocks sorted by (area desc, original index); place at rotation 0 as bounding boxes starting at `x = page.x1 + max(spacing, 10 mm)`; stack downward from `y = page.y0` with `spacing` between; when `y + h > page.y1 + h_slack` (use page height as column height) start a new column to the right (`x += column width + spacing`). Pure translation: `Affine::translate`. Report each as `outside`. If a part is wider than the whole stack allowance nothing special: columns just extend right (bounded by the part cap).

Engine result (new variant, `Effect` derives `Serialize` only [VERIFIED]): `Effect::ShapesNested { moved: Vec<u64>, outside: Vec<u64>, utilisation: f64 (sum of part areas / sheet area), used_bounds: [f64;4], in_holes: Vec<(u64 child_first_shape, u64 parent_first_shape)>, algorithm, seed, generations_run, stopped_by, hull_fallbacks: Vec<u64> }`. Skyline keeps `ShapesEdited` (NEST-02). How `Effect` is rendered to MCP/CLI/control JSON was **not read**: planner must read `crates/mcp/src/lib.rs` and `apps/stencilcraft/src/control.rs` before fixing the variant shape (UNVERIFIED). Panel: `apply_effect` has `Ok(_) => status = "{title} applied"`; add an arm for `ShapesNested` formatting utilisation and the outside count (NEST-07).

Undo: `Engine::run` of one `ShapesNest` = one undo step today (existing test), because the per-piece `vector_transform` calls sit inside one `run`. Keep that: do all moves, including the outside shelf, inside the one handler. If the moves fail midway the handler must not leave a half-applied state: check how `run` restores history on error (**UNVERIFIED**, planner/executor must confirm; a pre-validation pass before the first transform reduces the exposure).

### 7. Integration (Research Q7)

`Command::ShapesNest` additions, all `#[serde(default)]` so old JSON is unchanged:

```rust
#[serde(default)] algorithm: NestAlgorithm,            // enum { Skyline (#[default]), Polygon }, kebab-case
#[serde(default)] seed: u64,
#[serde(default)] generations: u32,                    // 0 = default (10) ; cap 100
#[serde(default)] rotations_deg: Option<Vec<f64>>,     // explicit set, polygon only, <= 72 values in [0,360)
#[serde(default)] part_in_part: Option<bool>,          // polygon only, default true
#[serde(default)] population: u32, #[serde(default)] time_limit_s: f64   // optional, capped
```
Rules: `rotation_step_deg` keeps its meaning (0 upright, 1..180); in polygon mode it generates angles over [0,360) (step 90 -> 0, 90, 180, 270) unless `rotations_deg` is given. Polygon-only fields given with `Skyline` are an error (not silently ignored: AGENTS 15), except defaults. Unknown fields: the `Command` enum has no `deny_unknown_fields` [VERIFIED by grep: no match], so old clients are unaffected either way. `edit_targets` for `ShapesNest` returns `ids` only (~3734); a block whose group-mates are unselected would move locked shapes not checked by the lock test: either expand ids to whole blocks before the lock check, or exclude blocks containing a locked shape (**decision needed**, Open Q).

Selection default (D-10, "every selectable visible shape when nothing is selected"): `unique_ids` rejects an empty id list today [VERIFIED]; D-10 therefore needs the polygon path to accept empty `ids` as "all". Decide whether this also applies to skyline (NEST-02 says unchanged: **no**).

Panel: add `choice("algorithm", "Algorithm", [("skyline","Skyline"),("polygon","Polygon")])`, `int("seed", "Seed (polygon)", 0, 4294967295.0)`, `int("generations", "Generations (polygon)", 1, 100)`, maybe a `Bool` `part_in_part`. The static `fields` array has no conditional visibility [VERIFIED: struct]; label polygon-only fields as such, or add a `shows_when` to `Field` (small UI change, planner decision). Defaults map gets `"algorithm":"skyline"`. **Live preview pitfall:** `refresh_effect_preview` clones the doc and runs the command synchronously on every parameter change [VERIFIED: effects.rs:726-770]; a multi-second polygon nest would freeze the UI. In polygon mode skip the live preview (show nothing, or a "Preview" button) and run only on Apply.

CLI/MCP: `stencilcraft-cli run`/`command_execute` already pass any `Command` JSON; add the new fields to the MCP tool description (`crates/mcp/src/lib.rs:984`), add the missing `shapes.nest` row and result description to `docs/mcp.md`, a NOTICE line: "SVGnest (https://github.com/Jack000/SVGnest), MIT, Copyright (c) 2015 Jack Qiao: algorithm behaviour reimplemented; no code copied" (D-02), and a `ROADMAP.md`/`docs/gaps.md` update (AGENTS "docs that move with code").

### 8. Rigid blocks (Research Q8)

Facts [VERIFIED by reading `collect_pieces`]: it walks `doc.layers.filter(visible)`, each `layer.members`; skips Guide-operation and hidden shapes and empty paths; merges shapes by `production.attach`; never reads `Document.groups`; and **does not deduplicate a shape that belongs to several layers** (the N:M model: "a shape may be a member of many layers") unless it shares an `attach` id, so a shape in two visible layers would become two pieces and be transformed twice. Shapes in no layer are never seen.

Recommendation: **do not change `collect_pieces`** (it feeds `layout_mats`; NEST-02 and mats must stay identical). Write a separate collector in `layout/src/nest_polygons.rs`:
1. Candidate shape ids = selected ids (or all shapes when empty), deduplicated through a `BTreeSet`; keep only shapes that exist, are not `hidden`, visible by the rule settled in **Open Q5** ("selectable visible": hidden flag false and at least one visible layer, or no layer?), not Guide-op members, with non-empty cut path, and not locked.
2. Union-find over shape ids: join shapes sharing `production.attach`; join all shapes of the **outermost** group of each shape (`group_chain(Shape(id)).first()` then `group_shapes`). A block is selected when any member is selected (mirrors today's attach behaviour); block members outside the candidate set (hidden/Guide) still move with the block so the rigid relation survives; flag if a block member is locked (reject block or whole command).
3. Block outline = pathops union (`try_unite_all`) of members' inflated rings, so a shape sitting in another member's hole stays inside it.
4. Open subpaths have no area: replace an open-only shape by the bounding rectangle of its flattened points (conservative) and say so in the report.
Transforms are keyed by shape id so operations and memberships are untouched (NEST-06); `Effect` lists `moved` ids.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Polygon union / difference / normalise | own clipper | `vectorcraft-pathops` `try_unite_all_with`, `try_boolean_n`, `try_normalize` | robust sweep, budget guard, already pinned and used by kerf |
| Spacing inflation with holes | own offsetter | `stencilcraft_kerf::offset_path` (Round join) | handles holes and collapsing |
| Curve flattening | own subdivision | `kurbo::flatten(path, tol, cb)` | tolerance-driven, in the tree |
| Bounds, signed area | own | `stencilcraft_geom` (adapter only) | AGENTS units rule |
| Rigid move + undo | own history | `Engine::vector_transform` | one undo step, VectorCraft session sync |
| Random numbers | `rand` dependency | 10-line SplitMix64 | clean-room, no new licence review (AGENTS 26), identical on wasm |

**Key insight:** the only genuinely new geometry is decomposition + Minkowski, both integer-exact; everything fragile (unions, offsets) is delegated, and an exact verifier backs the delegated part.

## Common Pitfalls

1. **Shape in several layers nested twice.** `collect_pieces` does not dedupe by id; reusing it would double-transform a shape. Dedupe by id in the new collector; test with a shape in two layers.
2. **Union `TooComplex` / zero-area feasible sets.** Handle as normal outcomes (IFP corners as candidates, exact verifier, hull fallback). Test: exact-fit part, and a high-piece-count part.
3. **Flattening error causes real overlap** of exact curves (chords inside convex arcs). Inflate by tol; document effective gap.
4. **`geom::path_to_polylines` is step-count based**, not tolerance based; using it silently ignores D-05. Use `kurbo::flatten`.
5. **Unplaced parts left in place** overlap the result. Always move them (D-14), and verify with a test that no outside part overlaps the sheet.
6. **Live preview freezes the UI** (synchronous full run per edit). Skip preview in polygon mode.
7. **libm and clock differences** across desktop/wasm (Q4). Exact 90-degree rotations, lattice rounding, injected clock.
8. **Hole bridging duplicates vertices;** naive point-in-triangle tests reject valid ears. Exclude coincident vertices; cap iterations.
9. **Locked / unselected group-mates** moved by a block. Decide policy before coding (Open Q).
10. **Rotation about the wrong centre.** Define polygon coordinates as `rot * path` in document coordinates, then displacement `d`; final affine = `translate(d) * rotate_about(deg, block_centre)`. Do not reuse skyline's bbox-corner arithmetic.
11. **Seed type over JSON:** `u64` above 2^53 loses precision in JS-based MCP clients; document or accept up to 2^53 only.
12. **Non-finite / huge input in `Command`** (`spacing_mm`, `rotations_deg`, `time_limit_s`): reject before looping (AGENTS 13).
13. **Integer overflow panics in debug:** use `i128` or `checked_*`, never bare `i64` products on user-controlled magnitudes.

## Code Examples

Edge-merge convex Minkowski sum (shape of the algorithm, to be written; own description):

```rust
// a, b: convex, CCW, no duplicate or collinear vertices, i64 lattice points.
// returns a ⊕ b. Start both at the lowest (then leftmost) vertex; at each step compare edge
// vectors ea, eb with the sign of cross(ea, eb) in i128: > 0 advance a, < 0 advance b,
// == 0 advance both and add. Stop after |a|+|b| steps. No floats, no division.
fn minkowski_convex(a: &[P], b: &[P]) -> Vec<P> { /* ... */ }
```

Feasible region for one placement step:

```rust
// paths[0] = sheet inner-fit rectangle (lattice units as f64), paths[1..] = cached NFP of each
// placed part translated by its displacement.
let feasible = vectorcraft_pathops::try_boolean_n(&paths, |m| m[0] && !m[1..].iter().any(|b| *b))?;
// candidates = vertices of every contour of `feasible` (rounded, 4 neighbours) + IFP corners,
// sorted by an integer key; the exact verifier accepts the first that does not overlap.
```

Rigid affine from a placement (no bbox arithmetic):

```rust
let affine = Affine::translate((dx_mm, dy_mm)) * Affine::rotate_about(deg.to_radians(), centre);
```

## State of the Art

| Old | Current | Impact |
|-----|---------|--------|
| Box packers (skyline) | Polygon NFP + GA (SVGnest-style, "on par with commercial software after about five minutes" per its README [CITED]) | concave fit and part-in-part |
| Floating Minkowski + polygon clipper | Integer lattice + exact predicates | no epsilon bugs; union only proposes |

## Runtime State Inventory

Not a rename/refactor/migration phase. Stored data: none (positions are stored in the document through the normal undo/save path). Live service config, OS state, secrets, build artifacts: none. New workspace crate triggers a `Cargo.lock` update only.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `std::time::Instant` unusable on wasm32-unknown-unknown | Q4/Architecture | If fine, the injected clock is just extra indirection |
| A2 | Textbook claims: HM at most 4x optimal pieces; NFP = A ⊕ (-B); ear clipping with holes procedure | Q1/Q2 | Wrong piece-count expectation; unit tests on L/frame fixtures catch it |
| A3 | pathops `try_normalize` returns outer CCW / holes opposite and handles lattice-coordinate input as expected | Q1 | Decomposition orientation bugs; add a Wave 0 test |
| A4 | linesweeper uses no libm trig for line inputs | Q4 | Union candidate order could differ across platforms; mitigated by integer sort and the verifier |
| A5 | Performance figures and caps (all of Q5) | Q5 | Defaults may be too slow/low; benchmark spike first |
| A6 | SplitMix64 quality is enough for GA shuffling | Q4 | Negligible |
| A7 | Shape fill rule for normalisation (NonZero vs EvenOdd) | Q1 | Nested contours treated as filled or hole; confirm against how cut/fill treats nested subpaths (kerf uses containment) |
| A8 | Error mid-handler restores history cleanly | Q6 | Half-applied nest; confirm in `Engine::run` |
| A9 | Skyline's "no more sheet area" is measured as bbox anchored at the origin | Validation | Fixture assertions compare the wrong metric; define metric in plan |

## Open Questions (RESOLVED)

All ten are RESOLVED for planning: each was adopted as ASSUMPTION A-Q1..A-Q10 in `docs/nesting.md` (researcher recommendation), to be confirmed or revised at gate plan 05-10.

1. **Guarantee "not worse than skyline" (ROADMAP criterion 2).** The GA does not guarantee it. Options: (a) seed the first individual with area-descending order and also compute the skyline result, returning the better and reporting `algorithm_used`; (b) assert only on chosen fixtures. Recommendation: (a) cheap safety net, but it makes polygon mode silently return a skyline layout sometimes; needs operator OK (AGENTS 15: report it). **RESOLVED:** Adopted as A-Q1: also compute the skyline baseline, return the better layout, report `algorithm_used`.
2. **Spacing semantics:** effective gap = spacing + flatten allowance (up to 2*tol). Accept and document, or default tolerance 0.05 mm for the nester? **RESOLVED:** Adopted as A-Q2: keep the 0.1 mm tolerance; effective gap = spacing + up to 2 x tolerance, documented.
3. **Locked shapes and unselected group/attach mates:** reject the block, skip it, or move it? `edit_targets` currently checks only `ids`. **RESOLVED:** Adopted as A-Q3: a block with a locked or non-candidate member is not moved and is reported as skipped.
4. **Fill rule / nested contours** for part outlines (A7): outer plus holes by containment (as kerf) or EvenOdd normalise? **RESOLVED:** Adopted as A-Q4: EvenOdd by containment depth, as kerf.
5. **"Selectable visible" for empty selection (D-10):** hidden flag, locked layer, visible layer, shapes in no layer; align with the selection code (not read). **RESOLVED:** Adopted as A-Q5: same rule as `collect_pieces` (visible layer member, not hidden, not Guide, non-empty, not locked), deduped by id.
6. **Empty `ids` on `shapes.nest`** currently an error (`unique_ids`); polygon-only extension or also skyline? (NEST-02 argues polygon-only.) **RESOLVED:** Adopted as A-Q6: empty ids = all selectable visible shapes in polygon mode only; skyline keeps rejecting empty ids.
7. **Effect shape and consumers:** how MCP/CLI/control serialise `Effect`; whether a new variant breaks an exhaustive match in `apps/stencilcraft` or `crates/mcp` (not read). **RESOLVED:** Adopted as A-Q7: new `Effect::ShapesNested`; exact JSON shape fixed in 05-07 after reading mcp and control.
8. **Open-path-only shapes and engraved text** inside a block: bounding rectangle, or exclude from the polygon (they move with the block but do not count)? Recommendation: exclude from collision when part of a block that has a closed outline; bbox only when nothing closed exists. **RESOLVED:** Adopted as A-Q8: bounding rectangle for open-only shapes; open paths inside a closed-outline block excluded from collision.
9. **Where utilisation is measured:** against the page area (D-11), plus `used_bounds` fill. Confirm wording for the status bar. **RESOLVED:** Adopted as A-Q9: utilisation = placed solid area / page area, plus `used_bounds`.
10. **Are parts outside the sheet acceptable to the machine/export pipeline** (they sit off-page and could be exported)? Out of this phase, but the report must say they are off the page. **RESOLVED:** Adopted as A-Q10: parts outside sit off the page and the report says so.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | build, tests | yes | 1.100.1 | - |
| wasm32-unknown-unknown target | optional compile check | no (`rustup target list --installed` empty) | - | rely on "wasm-buildable on paper" CI, add manual check when installed |
| pathops checkout | source reading | yes (rev 6b3a6b8) | - | - |
| git in worktrees | - | broken (not used) | - | - |

No missing dependency blocks execution. Nothing was compiled or run in this session.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | `cargo test` (built-in); `serde_json` for command tests; integration binary per crate `tests/it/main.rs` (AGENTS 30) |
| Config file | none; lints via workspace (`clippy -D warnings`, no-panic) |
| Quick run command | `cargo test -p stencilcraft-nest` |
| Full suite command | `cargo xtask ci` |

### Phase Requirements -> Test Map
| Req ID | Behaviour (relation) | Test Type | Automated Command | File Exists? |
|--------|----------------------|-----------|-------------------|-------------|
| NEST-01 | no pair of placed parts overlaps (independent checker via `try_boolean` Intersect area <= eps, not via the nester's own predicates); pairwise distance >= spacing - tol (brute segment distance helper in test); every part inside the sheet | integration, fixtures + seeded random star polygons | `cargo test -p stencilcraft-nest --test it` | no, Wave 0 |
| NEST-01 | exact-fit and touching accepted (part equal to sheet; two squares tiling) | unit | same | no |
| NEST-02 | with `algorithm` absent/`skyline`, command and result equal to current behaviour (existing engine test untouched, plus JSON round-trip of the old payload) | unit | `cargo test -p stencilcraft-engine nesting` | partly (existing test) |
| NEST-03 | frame (outer square, square hole) + small square fits inside the hole; reported in `in_holes`; with `part_in_part=false` it is not | integration | `cargo test -p stencilcraft-nest part_in_part` | no |
| NEST-03 | concave fit: two L shapes use less used-bbox than skyline on the same page | integration | `cargo test -p stencilcraft-layout polygon` | no |
| NEST-04 | same input+seed+generations -> identical placements (run twice, and with a cache cap of 0); a cap (generations=1, time valve fired via `should_stop`) returns a valid non-empty result and `stopped_by` set; fitness never worsens across generations (elitism) | unit/integration | `cargo test -p stencilcraft-nest ga` | no |
| NEST-05 | one `engine.undo()` restores all positions after a polygon nest incl. outside parts; CLI/MCP/control give the same placements (same command JSON through `Engine::run`) | engine test + mcp test | `cargo test -p stencilcraft-engine nest` | no |
| NEST-06 | each affine has orthonormal linear part, det = 1 (relation, tolerance); shape paths after `vector_transform` equal `affine * original`; operations/memberships/groups of the document unchanged | engine test | same | no |
| NEST-07 | result lists `outside` ids and utilisation in (0,1]; outside parts do not overlap the sheet or each other; panel produces the status string (pure formatting function unit test, no screen) | unit | `cargo test -p stencilcraft nesting` | no |
| Blocks (D-09) | attach set and group move as one: relative offsets preserved after nest; shape in two layers moved once; hidden/Guide skipped; nested group uses outermost | unit | `cargo test -p stencilcraft-layout blocks` | no |
| Hostile input (AGENTS 29) | NaN/inf/huge coordinates, empty/1-2 point rings, duplicate points, bow-tie, zero-area, thousands of vertices, rotations list with NaN/huge/duplicates, `generations = u32::MAX`, negative/NaN spacing, `time_limit_s` NaN: all return `Err` or a valid result, never panic or hang (assert with a bounded caps counter, not timing) | sweep in `tests/it` | `cargo test -p stencilcraft-nest hostile` | no |

Fixtures generated in code (no files, AGENTS 24): rectangles, L shapes, frame with hole, circles via `kurbo::Circle` flattened, regular n-gons, random star-shaped polygons from the project's SplitMix64 (sorted angles, positive radii: simple by construction). "Not worse than skyline" fixture: a set where concave fit clearly helps (L pairs, thin diagonal bars rotated). Assert relations ("<=", "inside", "not overlapping"), not exact coordinates (AGENTS 28).

### Sampling Rate
- **Per task commit:** `cargo test -p stencilcraft-nest` (and `-p stencilcraft-layout` when touched)
- **Per wave merge:** `cargo test -p stencilcraft-nest -p stencilcraft-layout -p stencilcraft-engine`
- **Phase gate:** `cargo xtask ci` green, plus the benchmark recorded in the PR (AGENTS)

### Wave 0 Gaps
- [ ] `crates/nest` scaffold, manifest, `xtask` layers entry, `tests/it/main.rs`
- [ ] Benchmark spike (NFP union cost, `TooComplex` rate), results decide caps
- [ ] Test: pathops `try_normalize` orientation/holes on lattice input (A3)
- [ ] Test helpers: independent overlap/spacing checker, random star polygons
- [ ] Decide Open Q 1, 2, 3 before plans fix behaviour

## Security Domain

`security_enforcement` is not set in `.planning/config.json` (absent = enabled). Applicable controls are mainly input validation, since MCP/control messages are untrusted (AGENTS).

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2/V3 Authentication, Sessions | no | - |
| V4 Access Control | partial | MCP file roots are unchanged; locked shapes must not be moved |
| V5 Input Validation | yes | finite checks, range caps on every numeric and list field, coordinate cap, count caps before any loop |
| V6 Cryptography | no | (the RNG is not security-relevant; document that seed is not a secret) |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Resource exhaustion (huge parts/rotations/generations, quadratic NFP) | Denial of service | hard caps, `TooComplex` handling, time valve, NFP cache cap |
| Integer overflow in lattice math | Tampering/DoS | coordinate cap, `i128`, `checked_*` |
| Non-finite floats into casts/loops | DoS | `is_finite` before cast; reject |
| Panic on malformed geometry | DoS | no `unwrap`/index; `.get()`, `Result` |

## Sources

### Primary (HIGH)
- `$UI/crates/layout/src/mats.rs`, `crates/engine/src/lib.rs`, `apps/stencilcraft/src/effects.rs`, `crates/mcp/src/lib.rs`, `crates/kerf/src/lib.rs`, `crates/geom/src/lib.rs`, `xtask/src/main.rs`, root `Cargo.toml`, `NOTICE`, `AGENTS.md`, `docs/mcp.md`, `docs/development.md` (read)
- `vectorcraft-pathops` rev 6b3a6b8: `lib.rs`, `boolean.rs`, `budget.rs`, `offset.rs`
- `craft-stencilcraft-document` rev fdef1e0: `lib.rs`, `canvas.rs`, `production.rs`
- `kurbo-0.13.1/src/bezpath.rs` (`flatten`)
- https://doc.rust-lang.org/std/primitive.f64.html (sin/cos non-determinism)

### Secondary (MEDIUM)
- https://github.com/Jack000/SVGnest (README, MIT) and `LICENSE.txt` (MIT, Copyright (c) 2015 Jack Qiao); `svgnest.js` behaviour summary. `util/` not read.

### Tertiary (LOW)
- Textbook algorithm statements (ear clipping with holes, Hertel-Mehlhorn bound, Minkowski/NFP definition), performance estimates: training knowledge, UNVERIFIED.

## Metadata

**Confidence breakdown:**
- Standard stack / what exists: HIGH (read from source)
- Architecture and algorithms: MEDIUM (own design, textbook basis)
- Pitfalls: MEDIUM
- Performance and caps: LOW (nothing measured)

**Research date:** 2026-11-30
**Valid until:** 30 days (pathops rev is pinned, so the stack is stable; re-check if the rev moves)

## Project Constraints (from CLAUDE.md / AGENTS.md)

- No panics in shipped code (clippy denies `unwrap/expect/panic/todo/unimplemented/unreachable`); cap sizes and counts from input; finite checks before casts/loops.
- Everything is a command (documented params, serde-tagged) with tests; panels act only through `engine.run`; automation parity (rules 13-14).
- Layering by `cargo xtask layers`; nothing below `ui-egui` touches egui; units are mm, convert at one boundary through `stencilcraft_geom`.
- Never break wasm; keep dependencies wasm-buildable; Rust only.
- Clean room: no GPL/LGPL/AGPL source (LaserWeb4 untouched), no copying SVGnest code, record provenance; any new dependency licence must be on standards/licences.md (none added).
- Tests: relations not exact values, no timing assertions, one integration binary per crate `tests/it/main.rs`, bug fix adds a test, crash fix adds a hostile-input case.
- Docs move with code: ROADMAP.md, docs/gaps.md, docs/mcp.md, NOTICE in the same change; `cargo xtask ci` before commit; bench run before/after for performance-sensitive work.
- Triage note from the user's global rules: this is a `phase`; smallest change that works, so keep polygon code behind the opt-in and skip generalities (multi-sheet, general IFP) that D-11 defers.
