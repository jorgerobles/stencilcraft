# StencilCraft tooling contribution — findings and reformulation

(Formerly the LaserCraft idea.)

Status: proposal. Supersedes the "standalone companion" framing in `docs/PRD.md` once accepted.
Workspace root for evidence: `/home/r2d2/Sandbox/lasercraft` (`..`, `refs/…`).

## 1. Why the project changes

The original premise was a separate, no-editor CAM companion to VectorCraft, with StencilCraft as a
reference product. The investigation shows a better host already exists:

- StencilCraft is not an editor that duplicates VectorCraft. It **consumes VectorCraft crates**
  (`vectorcraft-engine`, `-geom`, `-pathops`, `-text`) pinned by git revision
  (`refs/stencilcraft/Cargo.toml:48-53`), and its document model now lives in
  **craft-libs** (`craft-stencilcraft-document`; `refs/stencilcraft/crates/doc/src/lib.rs:11`).
- StencilCraft already has a real machine layer: capabilities, validation, protocols and
  transports (`../../../refs/stencilcraft/crates/machine`), a real job planner with operations
  (`crates/layout`), kerf, tiling, CLI and MCP.
- LaserWeb's transport is not in LaserWeb4; it is `lw.comm-server` (AGPL-3.0), a real Node
  backend with serial/USB/telnet/WebSocket, a GRBL char window, pause/resume/abort and a
  firmware matrix.
- The current `rustfactor` prototype duplicates pieces that already work upstream:
  `lasercraft-core::emit` duplicates `craft-gcode::Writer`, and `lasercraft-grbl::BufferWindow`
  belongs in `craft-gcode`.

Conclusion: the valuable work is **upstream contribution**, not a fourth laser app. Keep
`rustfactor` only as a behaviour lab and conformance-vector set.

## 2. What was found

### 2.1 StencilCraft architecture

- Reuse-first: VectorCraft crates pinned at `refs/stencilcraft/Cargo.toml:48-53`; craft-libs for
  G-code (`craft-gcode`, `:37`) and UI/theme/control.
- Document model: `craft-stencilcraft-document` (in craft-libs). `Document { board, kerf, layers,
  images, pages, guides, grid, … }`.
- Per-shape production metadata already exists:
  `Operation { Cut, KissCut, DieCut, Draw, Score, Engrave, Perforate, PrintThenCut, Guide }`
  (`refs/craft-libs/crates/stencilcraft-document/src/production.rs:15`),
  `ShapeProduction { operation, line_color, fill_color, material, attach, mat, send, … }`
  (`:142`), and `SendAssign` tool assignments (`:39`).
- Job planner: `crates/layout` groups by operation/line colour/fill colour/layer
  (`CutBy`, `job.rs:16`), has group settings `{ tool, enabled, passes, overcut_mm }`
  (`GroupSetting`, `:28`), per-contour `CutOp { shape_id, group, operation, tool, passes,
  overcut, path }` (`:183`), mats, test cut, weed, ordering (`build_job`, `:290`).
  Exposed as engine/MCP `production.job` (`crates/engine/src/production.rs:180`).
- Machine job: a separate, flatter model — `Operation { kind, tool, holder, paths, settings,
  layer, color }` (`crates/machine/src/job.rs:43`), `split_layers` (`:244`), greedy
  nearest/interior-first ordering (`order_paths`, `:360`, no 2-opt).
- Hardware send builds **one** operation from all visible paths
  (`crates/engine/src/hardware.rs:146`), ignoring the layout operation grouping.
- Laser policy exists: `crates/gcode` (feed, cut/engrave power, passes, power ramp, M4/M3).
  But export iterates **layers** and uses only `CutStyle::{Cut,Engrave}`
  (`crates/gcode/src/lib.rs:76-97`); it ignores `shape.operation()` and group settings.
- Laser machine row: `grbl-laser`, `protocol = "gcode"`, tools `laser/drag-blade/pen`,
  force → `S` 0–1000, speed mm/min (`crates/machine/machines.toml:488-496`).
- G-code protocol: real M4/M3, `?`/`!`/`~`/`0x18`, error → M5 + abort, but **one line per
  `ok`**, no character/byte window (`crates/machine/src/protocol/gcode.rs:99-156`).
- Explicit gaps: no laser material presets, no separate first/last-pass, no Z knife/focus,
  no lead-in/out, no corner power compensation (`docs/gaps.md` item 4); per-layer controls
  missing in the desktop Send panel (item 21).

### 2.2 LaserWeb4 and lw.comm-server

- LaserWeb4 (AGPL) is real on raster and weak on movement:
  - Raster: `src/lib/lw.raster2gcode/raster-to-gcode.js` (987 lines; threshold, grayscale,
    dithering, overscan, joinPixel, per-pixel power), filters in `canvas-filters.js`.
  - Vector cut: `src/lib/cam-gcode-laser-cut.js` (passes, M3/M4, Z per pass, A axis,
    `separateTabs` calls), `src/lib/cam.js` (offset/pocket/fill; `separateTabs` at `:343`
    needs a missing `cam-cpp` WASM).
  - No path ordering: "GCODE Optimiser" is a README wishlist item. No G2/G3 arcs.
- `lw.comm-server` (AGPL-3.0, `package.json:4`) is the real transport backend:
  serial/USB (`serialport`), telnet, ESP8266 websocket, Socket.IO to the frontend;
  GRBL 128-char window (`server.js:81`, `grblBufferSpace:3432`, `send1Q:3456`),
  dequeue per `ok`; Smoothie 64-char, TinyG 24-line, RepRap 2-line windows;
  pause/resume/stop, 0x9E laser-off, feed/spindle override, laser test, firmware features.
  No checkpoint/reconnect recovery, no ordering, no raster (frontend).
- License: AGPL/GPL. Behaviour reference only; no translation or copying.

### 2.3 VectorCraft

- `.vectorcraft` document with stable node ids, swatches and `pluginData`
  (`crates/doc/src/plugin_data.rs:14`, `Document::unknown`).
- Control protocol exposes `document.inspect`/`document.node` but **no external
  `pluginData` write**. Any integration must stay read-only or go through a future plugin API.
- Its engine/geom/pathops/text crates are already the base of StencilCraft, so a new app would
  duplicate them.

### 2.4 Current LaserCraft prototype

- `rustfactor` has F1 only: `lasercraft-core` (IR, machine profile, emitter),
  `lasercraft-grbl` (`BufferWindow`), `lasercraft-io` (job JSON), `lasercraft-cli`
  (`emit`/`validate`), tests and CI.
- F1 is clean but duplicates `craft-gcode`; its job/binding schema has no StencilCraft
  equivalent yet.

### 2.5 Corrected capability view

Legend: real, partial, absent/planned.

| Capability | LaserWeb4 | StencilCraft | LaserCraft (prototype) |
|---|---|---|---|
| Editor | real (web) | real (native) | none by design |
| Vector cut, M3/M4 | real | real | real |
| Operations model | real (first-class list) | real at document + layout level; not wired to laser | schema only |
| Per-operation laser power/feed/passes | real | absent (global + layer style) | schema only |
| Raster engraving | real | absent | planned |
| Dither/overscan/joinPixel/per-pixel S | real | absent | planned |
| Path ordering | wishlist | greedy + interior, no 2-opt | planned |
| Kerf | mill/pocket offset only | real (`stencilcraft-kerf`) | planned |
| Tabs/bridges | partial (missing WASM) | absent | planned |
| Multipass / power ramp | passes | passes + ramp | passes only |
| Z / A / focus | real | cutter depth; no laser Z/focus | pass-through only |
| GRBL streaming | real, external AGPL (char window) | real, one line per ok | window only |
| Recovery/checkpoint | absent | absent | planned |
| Machine capabilities/presets | material DB + firmware matrix | TOML capabilities + validation; no laser presets | profile only |
| CLI / MCP | backend only | real CLI + MCP | emit/validate |
| Preview / time estimate | preview; elapsed only | kerf preview; no estimate | planned |
| Read `.vectorcraft` without editing | n/a | absent | planned |

## 3. Reformulated project

**Status: no LaserCraft product.** It was an idea, not an app, binary or fork. The project is a contribution programme: laser CAM and reliable GRBL execution for StencilCraft, with nesting, tangential-knife and milling tooling as later milestones. `rustfactor` is a local lab only. Work lands in:

- `storytold/craft-libs`: shared G-code writer/streaming, document operation model
  (`craft-stencilcraft-document`), no StencilCraft policy.
- `storytold/stencilcraft`: machine protocol/transport, layout job planner, G-code policy,
  CLI/MCP/UI, laser operation wiring.
- `rustfactor` (local): prototypes, conformance vectors, golden files. No shipping code that
  duplicates upstream.

### 3.1 Goals

1. One operation model, persisted with the design: per-operation type, power, feed, passes,
   mode, enabled, grouping by operation/line/fill/layer.
2. Laser-correct toolpaths: kerf (reuse), tabs, overcut, focus/Z, multipass.
3. Movement: 2-opt + start-point selection, interior-first preserved, measured travel.
4. Reliable GRBL: byte-accurate in-flight window, ack/error handling, pause/resume/abort with
   beam off, reconnect/checkpoint without re-cut.
5. Raster parity (behaviour, not code): threshold/dither/DPI/overscan/joinPixel/bidirectional,
   per-pixel power, material presets.
6. Surfaces: CLI/MCP `emit`/`dry-run`/`validate`/`simulate`, preview and time estimate.

### 3.2 Non-goals

- No new editor, document format, UI fork or app shell.
- No duplicate G-code writer, IR, machine stack or transport.
- No AGPL/GPL translation.
- No writes into VectorCraft documents.
- Not a general multi-firmware server; GRBL-class lasers first.
- No tangential knife or milling in M1; they are later milestones and must not distort the laser operation model.

### 3.3 Workstreams

| ID | Workstream | Upstream home | First deliverable |
|---|---|---|---|
| P0 | Baseline | both repos | decide fork/branch flow; `cargo xtask ci` green; rev pin policy |
| P1 | Operation → laser | stencilcraft (`layout`, `gcode`, `machine`) + document | 3-op job (cut/engrave/score) emits per-op power/feed/passes; desktop and CLI produce identical bytes; job reopens identically |
| P2 | Planning | `machine/src/job.rs` or `layout` | 2-opt + start-point choice, travel metric test; tabs/overcut/focus |
| P3 | Streaming | `craft-gcode` + `machine` | byte window (port `BufferWindow`), session state machine, `GcodeProtocol` uses it; mock-transport tests |
| P4 | Recovery | `machine` + job persistence | checkpoint line index, reconnect beam-off, resume without re-cut |
| P5 | Raster | new `craft-gcode` module or shared crate | dither/overscan/joinPixel/bidirectional parity on golden images |
| P6 | VectorCraft ingest (optional) | `craft-doc` + stencilcraft import | read-only `.vectorcraft` → operations/bindings, no write path |
| P7 | Polygon nesting | `stencilcraft-layout` + `stencilcraft-geom`/kerf | opt-in NFP packer with spacing, rotations, part-in-part, seeded GA; skyline stays the fast default |

### 3.4 Order and rationale

Start with P3 (self-contained, immediately useful to StencilCraft, ports existing tested
`BufferWindow`) and P2 (small, testable). P1 is architectural and needs a persistence decision
(document field vs sidecar) plus maintainer input. P5 is the largest surface; only start once
P1 gives raster a place in the operation model.

### 3.5 Milestones

| Milestone | Scope | Exit criterion |
|---|---|---|
| M1 | Laser CAM + reliable GRBL: P1–P5 (P6 optional) | one persisted per-op laser job emits from CLI/MCP; byte-window streaming, pause/abort/recovery on GRBL; raster parity on golden images |
| M2 | Polygon nesting: P7, SVGnest direct port (MIT) | opt-in packer beats or matches skyline on the corpus, no overlaps/spacing violations, deterministic seed, bounded time |
| M3 | Tangential knife | tangent-orientation planner, lift/plunge and corner rules, at least one controller/post; drag-knife output unchanged; golden vectors for corners, arcs and closed contours |
| M4 | Milling, 2.5D profile first | Z depth passes, work origin, spindle `M3/M4/S`, ramp entry, tool table/change, tabs; one GRBL-class post; pocketing only after profiles are proven |

M2 is the material-utilization step and stays adjacent to M1 because it consumes the same document. M3 is the smaller machine step: StencilCraft already has `DragBlade`, `KnifeBlade`, blade offset, overcut and corner sharpening, but no driven-axis/tangent kinematics. M4 is a new CAM surface: StencilCraft and `craft-gcode` are 2D and have no Z/work-origin/tool-change model. Park M2–M4 as design notes until M1 lands; see [`NESTING.md`](NESTING.md).

### 3.6 Decisions still open

1. Contribution target order: `craft-gcode` first, or `stencilcraft-machine` first?
2. Keep `rustfactor` as a lab, or archive it after porting tests?
3. Operation persistence: document field (versioned) or sidecar job file (the `JobFile` idea)?
4. Is read-only `.vectorcraft` ingest in scope, or is StencilCraft's import surface enough?
5. GRBL only, or the firmware matrix (Smoothie/TinyG) as in `lw.comm-server`?
6. M3 target: generic G-code with a tangent axis first, or a vendor tangential protocol?
7. M4 first cut: 2.5D profiles only, or include pocketing/adaptive clearing?
8. Nesting surface: reuse `MatOptions.nest` with an algorithm enum, or a separate planning API?
9. Nesting budget: preview-only fast mode plus explicit optimize, or one time-capped run?
10. SVGnest reuse: **decided — direct Rust port with attribution** (see [`NESTING.md`](NESTING.md)).

## 4. Immediate next actions

1. Confirm M1 as the only active milestone; LaserCraft stays an idea, not a product.
2. P3 seed: move `lasercraft-grbl::BufferWindow` semantics into `craft-gcode` as a byte-accurate
   window with tests, then switch `GcodeProtocol::send` from one-line-per-`ok`.
3. P2 seed: add 2-opt to the existing orderer and a travel-distance regression test.
4. Write the P1 design note (operation persistence + laser fields + mapping) before code.
5. Retire `lasercraft-core::emit` once `craft-gcode` covers the golden cases; keep the golden
   files as conformance vectors.
6. M2 seed: port SVGnest core to Rust with attribution per [`NESTING.md`](NESTING.md); implement
   the opt-in polygon packer only after M1, with skyline untouched as the default.

## 5. Evidence index

- `refs/stencilcraft/Cargo.toml:37,48-53` — craft-gcode and pinned VectorCraft crates.
- `refs/stencilcraft/crates/doc/src/lib.rs:11` — document model re-exported from craft-libs.
- `refs/craft-libs/crates/stencilcraft-document/src/production.rs:15,39,142` — operations,
  send assignments, production metadata.
- `refs/stencilcraft/crates/layout/src/job.rs:16,28,183,290` — grouping, group settings,
  cut ops, job build.
- `refs/stencilcraft/crates/machine/src/job.rs:43,244,360` — machine operation, layer split,
  ordering.
- `refs/stencilcraft/crates/machine/src/protocol/gcode.rs:99-156` — line-per-ok send.
- `refs/stencilcraft/crates/machine/machines.toml:488-496` — grbl-laser capabilities.
- `refs/stencilcraft/crates/gcode/src/lib.rs:76-97` — layer-only laser export.
- `refs/stencilcraft/crates/engine/src/hardware.rs:146` — single-operation hardware send.
- `refs/stencilcraft/crates/layout/src/mats.rs:76,251,276,298,391` — skyline nesting,
  `MatOptions.nest`, rotation candidates, packer.
- SVGnest `readme.md` + `LICENSE.txt` (MIT) — nesting behaviour: NFP/IFP, FD ordering,
  seeded GA, part-in-part, spacing, rotation, curve tolerance. `util/clipper.js` is Boost
  1.0; direct reuse is permitted with notices. Sources not yet studied.
- `../../../refs/stencilcraft/docs/gaps.md` items 4, 21 — laser policy and per-layer UI gaps.
- `../../../refs/LaserWeb4/src/lib/lw.raster2gcode/raster-to-gcode.js` — raster engine.
- `../../../refs/LaserWeb4/src/lib/cam-gcode-laser-cut.js` — laser cut pipeline.
- `../../../refs/LaserWeb4/README.md` — GCODE optimiser wishlist; supported firmwares.
- `refs/lw.comm-server/package.json:4`, `server.js:81,3432,3456,3151,3230` — AGPL backend,
  buffer window, sender, pause/stop.
- `refs/vectorcraft/crates/doc/src/plugin_data.rs:14` — pluginData namespace.
- `rustfactor/crates/*` — current prototype and tests.
