# Nesting — design note (SVGnest reference)

Status: M2, after the M1 laser/GRBL core. Reference: [SVGnest](https://github.com/Jack000/SVGnest) (MIT). Reuse decision: direct Rust port with attribution.

## Licence

Root `LICENSE.txt`: MIT, Copyright (c) 2015 Jack Qiao. Direct use, copy, modification, distribution and commercial use are allowed; keep the copyright and MIT text in copies or substantial portions. No warranty.

Bundled files have their own terms: `util/clipper.js` is Boost Software License 1.0 (Angus Johnson); `util/filesaver.js` and `util/matrix.js` (svgpath) are MIT; `util/pathsegpolyfill.js` is the Chromium BSD-3-Clause text. Keep every notice for the files actually reused.

So cleanroom is a project choice, not a licence requirement. Direct reuse is legal; a Rust port is a derivative work and must carry the notices. A WASM bundle must ship the same notices.

## Reuse decision

**Direct port, option 2.** Translate the placement and GA core (`svgnest.js`, `util/geometryutil.js`, `util/placementworker.js`) into Rust, adapted to StencilCraft's geometry and `MatPlan`. Keep the SVGnest MIT notice in `THIRD_PARTY_NOTICES.md` and in each ported source file. If `util/clipper.js` is translated too, add its Boost 1.0 notice. Do not vendor unneeded browser utilities (`pathsegpolyfill`, `filesaver`, `domparser`, `json`).

Port rules: keep the algorithm semantics and cite the source file and commit in a header; do not import a JS runtime; replace browser geometry with StencilCraft/VectorCraft types; keep tests in our own corpus. Do not vendor the whole repository.

## Behaviour contract

Inputs: closed part outlines (with holes), one or more rectangular bins (mats, sheets, roll), spacing at least the kerf plus clearance, a rotation set, curve tolerance, optional part-in-part, and a deterministic seed/time budget.

Outputs: one placement per part (bin, translation, rotation), bins used, used width/length, unplaced parts.

Rules:

- No two parts overlap; every part is inside its bin; spacing is respected.
- Holes are void unless part-in-part is on; then smaller parts may nest inside them.
- Material, colour and print-then-cut grouping is decided before packing; an Attach group is one part.
- Mirror and grain constraints are inputs, not suggestions; rotation candidates must honour them.
- The same seed and inputs produce the same layout.

Optimization order: fewest unplaced parts, then fewest bins, then least used width/length. Start from first-fit-decreasing (largest first) and improve order plus rotations with a seeded genetic algorithm. Keep a per-part cache of placement geometry so evaluations stay cheap.

## Implementation options

1. No-Fit Polygon (NFP) placement: orbit a part around each placed part, union the NFPs, intersect with the bin's Inner-Fit Polygon, and choose a candidate point (lowest-left, then minimum used length). This is the SVGnest-family approach and the one to target for concave parts.
2. First-fit-decreasing insertion plus seeded GA over insertion order and rotation, with the fitness above. Cap by time and generations; expose both.
3. Flatten curves at the requested tolerance and use StencilCraft/VectorCraft booleans for overlap and union. The missing primitive is the NFP itself; no Minkowski/no-fit implementation exists in the current crates, so that is the main new geometry work.
4. Keep the existing skyline packer as the fast mode. Polygon nesting is opt-in; default output must not change silently.

## Integration

- Extend `MatOptions` with `nest_algorithm` (`off` / `skyline` / `polygon`), rotations, population, mutation, seed, time budget, part-in-part and curve tolerance. Keep the current `nest` field working during migration.
- Reuse `MatPlan` and `Placement`; add utilization and solver-stop metrics for tests and the UI.
- Run the packer after material/colour grouping and attach resolution; manual mat assignment still wins.
- Expose through the existing `production.mats` path first. Desktop preview and hardware validation remain separate work.
- Never block the UI: run polygon nesting with a budget on a worker thread or in the CLI/MCP path, and show skyline immediately.

## Validation

- Invariants: no overlap, inside bin, spacing, rotation constraints, holes respected, deterministic seed.
- Corpus: concave C/U shapes, letters, rings and holes, near-duplicates, one huge part, many small parts, part-in-part on/off.
- Regression: polygon mode uses no more bins than skyline on the corpus and reports utilization; no silent regressions when off.
- Robustness: timeout returns the best layout so far, never a panic; fuzz malformed/self-intersecting outlines at the boundary.
- Performance: separate preview budget from optimize budget; record solver time and improvement.

## Out of scope for M2

3D nesting, cloth simulation, arbitrary non-rectangular bins, and automatic kerf/grain inference. Continuous roll nesting can follow once rectangular mats are correct.
