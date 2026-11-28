# Whole-app port map: PxpReborn / pixelbot-core

Goal: a pure Rust library that does what `pxpbot/resources/app/pixelbot-core` does, with the
original JS/TS wrapper and the Electron app kept only as reference.

Shape: desktop main-process + core. The first milestone is a pure Rust `pixelbot-core` library;
the Electron main-process logic follows, with the web UI kept.

## ADR index

See `DECISIONS.md`.

- ADR-001 shape: library
- ADR-002 scope: full PixelQueueCore public API
- ADR-003 scope: drop unused dependencies
- ADR-004 keep units: none
- ADR-005 equivalence: numbers
- ADR-006 equivalence: errors
- ADR-007 compatibility: public API names/types
- ADR-008 end state: scaffold
- ADR-009 targets
- ADR-010 checkpoints
- ADR-011 cutover
- ADR-012 index.js is glue
- ADR-013 recording seeds
- ADR-014 extra compatibility: none
- ADR-015 singleton semantics
- ADR-016 original is not runnable (superseded)
- ADR-017 target scope: core + main-process, web UI stays
- ADR-018 first milestone: pixelbot-core
- ADR-019 minimal fixes to the original
- ADR-020 core recording strategy (accepted)
- ADR-021 harness crate settings
- ADR-022 `run_ops` leaves the public API at lift

## Units

| Unit | State | Notes |
| --- | --- | --- |
| `pxpbot/resources/app/pixelbot-core/index.ts` | claimed by build session 2026-11-28 | Main unit: public API and wrapper. |
| `pxpbot/resources/app/pixelbot-core/index.js` | glue, not ported | Native-binding loader; deleted at lift. |
| `rust/record-harness/index.js` | **ported and gated** 2026-11-28 | Characterization shim: `runOps` replays operation sequences against the original native core. |
| `pxpbot/resources/app/pixelbot-core/src/lib.rs` | reference | Original core, compile-fixed; behavior reference for `PixelQueueCore`. |

## Ported unit

`rust/pixelbot-core` is the pure Rust port of the harness plus the core. It exposes
`PixelQueueCore`, `CoreHandle`, `init_core`, `get_instance` and `run_ops`.

- `rust-anything diff`: 40/40 recorded cases match.
- `rust-anything gate`: passed (fmt, clippy, tests, unsafe, lockfile, ported, size, literals,
  error cases, panics, build, coverage 98%, api, behavior).
- Direct comparison against the original native module: 40/40 cases agree.

See `core-parity.md` for the ADR-019 behavior analysis and boundary results.

## Findings

- The compiled app under `dist/` does not import `pixelbot-core`; the module is standalone.
- The Electron app has no TypeScript source and no source maps: only compiled `dist/` JS.
  The main-process port must be read from that output.
- `rust/record-harness-tools/compare.js` compares the original `.node` with the ported crate on
  every recorded sequence.

## Waves

- wave 0: `index.ts` (the only portable unit)

## Open questions

- Port scope for the Electron app under `dist/` (compiled JS, no source): decided in ADR-017;
  units will be read from the compiled output when that milestone starts.

## Out of scope

- Dependencies of the Electron app that are not needed by the core (`gifuct-js`, `jimp`,
  `mime-types`, `ndarray`, `pako`, `ts-delegate`, `uuid`, `ws`).
- UI/editor code: none in the core unit.
- Config files, environment variables, on-disk and wire formats: none in the core unit.

## Checkpoints

- After the unit's gate passes.
- After `app lift`.
