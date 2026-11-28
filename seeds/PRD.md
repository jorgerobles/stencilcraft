# PRD — LaserCraft v0.1 (superseded)

> **Superseded 2026-11-23.** LaserCraft was an idea, not a product. See
> [`REFORMULATION.md`](REFORMULATION.md); this file is kept as the historical v0.1 draft.
> Its "no StencilCraft dependency" premise no longer applies.

- **Type**: CAM companion + machine runtime.
- **License**: MIT.
- **Stack**: pure Rust, no async, one binary, `egui` + `glow`.
- **Inspiration**: LaserWeb4 (behaviour only; it is AGPL and is not copied), StencilCraft (design reference, not a dependency).

## 1. Problem

VectorCraft designs, but does not know what a machine will do with the geometry. LaserWeb
solved this with Electron + a Node server + a browser, which is heavy, and its hardware
layer lives in a separate GPL repository. There is no small tool that **reads** the design,
**maps** operations and **executes** them reliably on an old PC.

## 2. Goal and non-goals

**Goal**: load a design without editing it, map operations per element/layer/swatch, generate
toolpaths, emit G-code and stream it to GRBL with safe pause/resume/recovery.

**Non-goals (v0.1)**: vector editor, text/fonts, import UI, nesting/tiling, print & cut,
camera/OMR, material database, macros, plugin host, webview/Electron, CAD/mill/V-carve/pocket,
3D engine, running as a VectorCraft plug-in. The plug-in form (when VectorCraft has plug-ins
with forms) is a later possibility; the job contract does not change for it.

**StencilCraft** is a sibling product. LaserCraft does not depend on `stencilcraft-*` crates.
Its machine ideas and its future G-code contribution to the monorepo are used **through
craft-libs**, never as an app dependency.

## 3. Users and flows

- **Preparer**: opens a `.vectorcraft`, sees read-only geometry, assigns operations
  (cut/engrave/raster) by swatch/layer/node, tunes kerf/tabs/passes/power, reviews preview and
  estimate, saves the job.
- **Operator**: connects, homes, sets work zero, frames, runs; pauses, resumes, aborts; recovers
  from a dropped connection without re-cutting.
- **Agent/automation** (later): headless CLI/MCP over the same core.

## 4. MVP scope and acceptance

| ID | Feature | Acceptance |
|---|---|---|
| F1 | Offline `.vectorcraft` ingest | Reads geometry, layers, swatches, ids and `pluginData`; modifies nothing |
| F2 | Operation map | Stable selector by `node_id`/`swatch_id`/layer; job reproduces after reopening |
| F3 | GRBL machine profile | Area, S min/max, max feed, RX buffer, M3/M4, air assist; preflight validation |
| F4 | Toolpath core | Kerf, tabs, overcut, multipass, Z/focus; deterministic G-code |
| F5 | Ordering | Nearest neighbour + 2-opt; interior before exterior; travel measured |
| F6 | Raster | Threshold/dithering, DPI, overscan, joinPixel, bidirectional |
| F7 | Emitter | Header/footer, A/B/C axes, configurable words; byte-stable golden files |
| F8 | Streamer | Character-count window; realtime out of queue; pause/resume/abort with M5 |
| F9 | Recovery | Checkpoint, reconnect, resume with beam off; no re-cut |
| F10 | 2D preview | Geometry by operation, rapids, animated head, estimated time |
| F11 | Headless CLI | `emit`, `dry-run`, `run --port`, `validate`, `simulate` |

## 5. Functionality seeds (references)

### LaserWeb4 — `LaserWeb4` (AGPL: behaviour only)

| Seed | Reference |
|---|---|
| Cut pipeline + power | `src/lib/cam-gcode-laser-cut.js:35` |
| S power mapping | `src/lib/cam-gcode-laser-cut.js:48` |
| A axis / tangential | `src/lib/cam-gcode-laser-cut.js:51` |
| Multiple passes | `src/lib/cam-gcode-laser-cut.js:93` |
| Tabs / bridges | `src/lib/cam-gcode-laser-cut.js:112` |
| Z per pass | `src/lib/cam-gcode-laser-cut.js:123` |
| First move with S | `src/lib/cam-gcode-laser-cut.js:137` |
| Offset/pocket/fill | `src/lib/cam.js:157,176,228,245` |
| Geometric tabs | `src/lib/cam.js:343` (needs a missing `cam-cpp` WASM module: reimplement) |
| Raster core | `src/lib/lw.raster2gcode/raster-to-gcode.js:5`; settings `:22-32`; pixel power `:295`; overscan `:416`; joinPixel `:462` |
| Dithering/grayscale | `src/lib/lw.raster2gcode/canvas-filters.js:4,191` |
| G-code dialects | `src/lib/action2gcode/generators/default-generator.js:5`; `marlin-generator.js:5` |
| Time estimate | `src/lib/tmpParseGcode.js:18` |
| State/alarms | `src/lib/lw.comm-client.js:365` |
| G-code preview | `src/draw-commands/GcodePreview.js` |
| **Verified gaps** | no path ordering, no G2/G3; streaming lived in `lw.comm-server` (GPL, external) |

### StencilCraft — `stencilcraft` (MIT/Apache, reference)

| Seed | Reference |
|---|---|
| Job → protocol → transport pipeline | `docs/machine-architecture.md` |
| GRBL line-by-line (what is not enough) | `crates/machine/src/protocol/gcode.rs:99`; abort M5 `:151` |
| Greedy order + interior-first, no 2-opt | `crates/machine/src/job.rs:84,360` |
| Capabilities table | `crates/machine/src/capabilities.rs`, `machines.toml` |
| Serial transport | `crates/machine/src/transport/serial.rs` |
| Kerf offset | `crates/kerf/src/lib.rs:91,207` |
| G-code gaps | `docs/gaps.md` item 4 (presets, lead-in, Z) |

### craft-libs — `storytold/craft-libs@main` (MIT/Apache, real dependency)

| Seed | Reference |
|---|---|
| G-code writer + GRBL module | `crates/gcode/src/lib.rs`; `crates/gcode/src/grbl.rs:9-79` (realtime bytes, `parse_status`, `parse_ack`) |
| Read `.vectorcraft` | `crates/doc/README.md`; `crates/vectorcraft-format/README.md` |
| SVG paths / DXF / plotter | `crates/svg/src/lib.rs`, `crates/dxf/src/lib.rs`, `crates/plotter/README.md` |
| IPC push events | `crates/ipc/README.md`, `PROTOCOL.md` |
| UI/settings | `crates/ui/README.md`, `crates/settings/README.md` |
| Control + MCP | `crates/control/src/lib.rs`, `crates/control-protocol/src/lib.rs`, `crates/mcp*` |

### VectorCraft — `storytold/vectorcraft@main`

| Seed | Reference |
|---|---|
| Foreign data / pluginData | `crates/doc/src/plugin_data.rs:14` (`PLUGIN_DATA`), `Document::unknown` |
| Stable node/swatch ids | `crates/doc/src/node/ids.rs`, `crates/doc/src/swatches.rs` |
| Control inspect/node | `docs/control-protocol.md:94`; `apps/vectorcraft/src/control_server.rs` |
| No external `pluginData` write | verified: no command in `docs/control-protocol.md` |
| Plug-ins with forms | future; not now |

## 6. Contracts

```rust
// Input (read-only)
ManufacturingDocument { units: Mm, bounds, objects: [ManufacturingObject] }
ManufacturingObject { node_id, layer_id, swatch_id?, name?, kind, geometry: Vec<Polyline>, bbox }

// Owned and persisted by LaserCraft
JobFile { version, design: { path, revision?, hash? }, operations: [Operation], bindings: [Binding], toolpaths: [Toolpath] }
Operation { id, kind: Cut|Engrave|Score|Raster, feed, power, passes, kerf, tabs, overcut, focus_z, air }
Binding { selector: Node(NodeId) | Swatch(SwatchId) | Layer(LayerId), operation: OperationId }

// Intermediate
Toolpath { points: [Point { x, y, z?, a?, power? }], kind, closed, power?, source? }
```

`JobFile` is the source of truth for the mapping. It may be mirrored into
`Document::unknown["pluginData"]["lasercraft"]` once a write channel exists; today it does not.

## 7. Architecture

Crates: `lasercraft-core` (IR, operations, routing, raster, emitter; no I/O) ·
`lasercraft-grbl` (profiles, session, queue/streamer) · `lasercraft-io` (craft-doc ingest, job
file) · `lasercraft-cli` · `lasercraft-app` (egui, later) · `lasercraft-mcp` (later).

Allowed dependencies: `craft-gcode` (standard case only), `craft-doc`, `craft-svg`,
`craft-ui`, `craft-settings`, `craft-ipc` (later), `image`/`craft-image-codecs`, `serialport`,
`clap`, `serde`, `thiserror`. **Not** `stencilcraft-*`.

Threads: UI + serial + toolpath worker over `std::sync::mpsc`, no Tokio. Our emitter covers
A/B/C axes, header/footer and machine words; `craft-gcode` is one dialect, not the only output.

## 8. VectorCraft integration

- **MVP**: open `.vectorcraft` offline with `craft-doc`; read `pluginData` when present; map by
  stable ids, not only by colour.
- **v1**: live link through `--control` (poll `document.inspect`/`document.node`), then
  `craft-ipc` (push, no port).
- **Future**: if VectorCraft exposes foreign-data writes and plug-in forms, LaserCraft can live
  inside it; `JobFile`/`OperationMap` stays the same.

## 9. Non-functional requirements

- The in-flight queue never exceeds the firmware RX buffer; its size is per profile.
- Realtime commands (`?`, `!`, `~`, `0x18`, jog cancel) never wait behind the queue.
- Abort always leaves the beam off (M5) and a known state.
- Recovery is tested at a random line, on disconnect and on alarm.
- A GRBL simulator (buffer 128, ok/error/ALARM, status) runs in CI.
- Parsers are fuzzed; no `unwrap`/`panic` on hardware paths.
- Starts and completes a job on old hardware with OpenGL (`glow`).

## 10. License and clean-room posture

MIT. Behaviour and public documentation (GRBL v1.1) are studied. No AGPL/GPL code is
translated or copied, including LaserWeb and `lw.comm-server`. Ideas (character-count buffer,
tabs, overscan) are free; the code is written from scratch and checked against recorded
behaviour.

## 11. Phases

- **F0**: `git init`, MIT, this PRD, reference clones + `codegraph init`, workspace and CI.
- **F1**: core IR + profile + emitter + CLI `emit/dry-run`; golden G-code.
- **F2**: GRBL simulator + windowed streamer + pause/resume/abort + recovery; fuzz.
- **F3**: real serial; home/jog/frame/zero; real job with pause/abort.
- **F4**: kerf/tabs/overcut/multipass; 2-opt; raster; recorded parity.
- **F5**: `egui`/`glow` app + 2D preview + estimate.
- **F6**: offline VectorCraft ingest + `JobFile` + read-only `pluginData`.
- **F7**: live control/ipc link; MCP/headless; tangential/A; 2.5D; WASM postprocessors.

## 12. Decisions

1. Raster is in the MVP (F4): it is one of the few capabilities no sibling crate covers.
2. The MVP links to VectorCraft offline only; the live link waits for v1.
3. `JobFile` is a sidecar next to the design, keyed by path + content hash. `pluginData` is
   read-only until a write channel exists.
