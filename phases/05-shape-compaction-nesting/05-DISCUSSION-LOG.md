# Phase 5: Shape Compaction (Nesting) - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions captured in `05-CONTEXT.md`.

**Date:** 2026-11-30
**Phase:** 05-shape-compaction-nesting
**Mode:** interactive (default). Areas: Origin of the algorithm, Geometry core, Search and reproducibility, Command and UI.

## Origin of the algorithm
| Question | Options | Chosen |
| --- | --- | --- |
| Where does the nester live? | New crate in StencilCraft / new crate in craft-libs / inside crates/layout | New crate in StencilCraft |
| How is the code obtained? | Reimplement in Rust / port svgnest.js with MIT attribution / hybrid | Reimplement in Rust |

## Geometry core
| Question | Options | Chosen |
| --- | --- | --- |
| NFP method | Minkowski over convex parts / orbiting / decide in research | Minkowski over convex parts |
| Primitives | Reuse the workspace / add a polygon crate | Reuse the workspace |
| Curves | Flatten and transform the exact path / flatten and inflate by the tolerance | Flatten, transform the exact path |
| Spacing source | Fixed mm value / derived from kerf | Fixed mm value |

## Search and reproducibility
| Question | Options | Chosen |
| --- | --- | --- |
| Determinism vs time cap | Seed + generations / time as main limit / two modes | Seed + generations |
| Piece unit | Shape or rigid group / always loose shapes | Shape or rigid group |
| Scope | Selection, or all if none / selection only | Selection, or all if none |
| Sheet | One sheet, the current mat / several sheets | One sheet (corrected later to the design page after reviewing `nest_on_page`) |

## Command and UI
| Question | Options | Chosen |
| --- | --- | --- |
| Command | Extend shapes.nest / new command | Extend shapes.nest |
| UI | Existing Nesting... panel / own action in the selection bar | Existing Nesting... panel |
| Parts that do not fit | Partial in polygon mode only / opt-in checkbox for both / always fail | Free text: place the ones that fit, leave the rest outside the mat |
| Rigid block | Both document groups and attach / attach only / document groups only | Both count as a block |

## Mid-discussion findings
- The operator asked whether nesting already existed: it does (`shapes.nest`, skyline on bounding boxes,
  Object > Replicate > Nesting...), but the menu is only drawn in the macOS system menu bar, so it was not visible.
- Review of the implemented nesting against the proposal corrected the sheet (design page, not mat), the
  rotation range ([0,360)), the contract for parts that do not fit, and the piece unit.

## Deferred ideas
Multiple sheets, kerf-derived spacing, LaserWeb-style operation types, macOS menu visibility.
