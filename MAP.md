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
- ADR-023 crate-level lift is manual; front-door/wire skipped for the core
- ADR-024 whole-app waves, legacy files and the `util/data` recording shim
- ADR-025 `formatTime` locale is recorded (tr-TR) and parameterized in Rust
- ADR-026 recorded deviations in `util/data`
- ADR-027 three deviations closed with recorded cases; 0x0 Hamiltonian stays intentional
- ADR-028 wave (b) shim, live-reference rule and deviation hunt
- ADR-029 wave (c) Canvas: flate2, flat ndarray, decompressed comparison
- ADR-030 scope exclusions and wave (d) part 1 (geometry/line/font/text)
- ADR-031 wave (d) part 2 (filter/dither) with real image pixels
- ADR-032 wave (d) part 3 (image/GIF) with the gif crate
- ADR-033 wave (e) PixelQueue deterministic surface
- ADR-034 wave (e) complete: trait-based runtime, full timing engine, real-time impl deferred
- ADR-035 wave (g) strategy and g1: injected ServerClient edge, real compiled packet formats, g4 deferred

## Units

| Unit | State | Notes |
| --- | --- | --- |
| `pxpbot/resources/app/pixelbot-core/index.ts` | claimed by build session 2026-11-28 | Main unit: public API and wrapper. |
| `pxpbot/resources/app/pixelbot-core/index.js` | glue, not ported | Native-binding loader; deleted at lift. |
| `rust/record-harness/index.js` | **ported, gated, lifted** 2026-11-28 | Characterization shim: `runOps` replays operation sequences against the original native core. Its 40 cases now run as Rust tests. |
| `pxpbot/resources/app/pixelbot-core/src/lib.rs` | reference | Original core, compile-fixed; behavior reference for `PixelQueueCore`. |
| `dist/util/data/{Data,Color,Errors,Statistics,Modes}.js` | **done 2026-11-28** | Wave (a). One crate `rust/util-data`, recorded through `rust/record-harness-data`; gate passed. |
| `dist/util/packets/*`, `NetUtil.js`, `UIDManager.js`, `Protector.js`, `Bounds.js`, `FlagUtil.js`, `Helper.js` | **done 2026-11-28** | Wave (b). One crate `rust/util-net`, recorded through `rust/record-harness-net`; gate passed. |
| `dist/util/canvas/Canvas.js` (+ `mapdata.bin`, `disttoocean.zbin`) | **done 2026-11-28** | Wave (c). Crate `rust/util-canvas`; flate2 replaces pako, flat `Vec<u16>` replaces ndarray; gate passed. |
| `dist/util/drawing/{GeometryDrawer,LineDrawer,fonts/Font,fonts/TextWriter}.js` | **done 2026-11-28** | Wave (d) part 1. Crate `rust/draw-basic`; gate passed. |
| `dist/util/drawing/{ImageEffects,ImageUtil}.js` | **done 2026-11-28** | Wave (d) part 2. Crate `rust/draw-filter`; real 16x16 PNG raw pixels; gate passed. |
| `dist/util/drawing/{ImageDrawer,AnimationDrawer}.js` | **done 2026-11-28** | Wave (d) part 3. Crate `rust/draw-image`; `gif` crate, raw RGBA frames; gate passed. |
| `dist/bot/PixelQueue.js` (full engine) | **done 2026-11-29** | Wave (e). Crate `rust/pixel-queue`; 36 cases, diff 36/36, gate passed with 87% coverage. Trait-based runtime; real-time impl deferred (ADR-034). |

## Ported unit

`rust/pixelbot-core` is the pure Rust port of the harness plus the core. After the crate-level
lift (ADR-023) it is an `rlib` with no napi bindings, no `cdylib` and no `.node` artifact.
Its public API is `PixelQueueCore`, `CoreHandle`, `init_core` and `get_instance`;
`run_ops` is `#[cfg(test)]` only.

- `cargo test`: 6 tests pass, including `recorded_cases_match` (all 40 recorded cases).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `rust-anything diff` (before the lift): 40/40 recorded cases match.
- `rust-anything gate` (before the lift): passed all checks.
- `rust-anything gate` (after the lift): all checks except `behavior` pass; `behavior` expects
  a freshly built napi `.node`, which no longer exists by design. See `HANDOFF.md`.
- Direct comparison against the original native module (before the lift): 40/40 cases agree.

See `core-parity.md` for the ADR-019 behavior analysis and boundary results.

## Findings

- The compiled app under `dist/` does not import `pixelbot-core`; the module is standalone.
- The Electron app has no TypeScript source and no source maps: only compiled `dist/` JS.
  The main-process port must be read from that output.
- `rust/record-harness-tools/compare.js` compares the original `.node` with the ported crate on
  every recorded sequence.

## Waves

- wave 0: `index.ts` (done, lifted)
- (a) `dist/util/data` — **done**: 57 cases (3 appended for ADR-027), diff 57/57, fuzz 9/9 (seed 42), gate passed; ADR-024..027
- (b) packets, NetUtil, UIDManager, Protector, Bounds, FlagUtil, Helper — **done**: 22 cases, diff 22/22, fuzz 9/9, deviation hunt 25/25, gate passed; ADR-028
- (c) `dist/util/canvas/Canvas.js` — **done**: 16 cases, diff 16/16, fuzz 9/9, deviation hunt 17/17, gate passed; ADR-029
- (d) drawing + fonts — part 1 **done**: geometry/line/font/text, 15 cases, diff 15/15, fuzz 9/9, deviation hunt 15/15, gate passed; ADR-030. Part 2 **done**: filter/dither, 14 cases, diff 14/14, fuzz 9/9, deviation hunt 9/9, gate passed; ADR-031. Part 3 **done**: image/GIF, 15 cases (5 resize), diff 15/15, fuzz 9/9, deviation hunt 9/9, resize parity 0 differing pixels, gate passed; ADR-032.
- (e) `dist/bot/PixelQueue.js` - **full timing engine done** (supersedes the deterministic-surface scope): 36 cases, diff 36/36, fuzz 9/9 (seed 42), deviation hunt 12/12, gate 13/13 with coverage 87%; ADR-033 (initial boundary), ADR-034 (complete port, trait-based clock/scheduler and bot/connection, real-time implementation deferred). `queueLoop`, `sendPixel`, `goThroughPixels`, `sortQueue`, timeout/promise and resolve paths are ported. No direct `pixelbot-core` import exists in the original; no forced integration.
- (f) PPScript — **out of scope by user decision 2026-11-28**: `ppscript/*` and the `PPScript.js`
  CLI are not ported; no evaluator design/implementation.
- (g) Connection, PacketHandler, InternalListeners, Bot — strategy approved 2026-11-29:
  g1 PacketHandler+InternalListeners, g2 Connection, g3 Bot; recorded packet flows with an injected
  fake socket; real ws/http implementation is written at integration time (ADR-035). No local fake
  WebSocket server in the gate. `ServerClient` stays an injected edge in g1..g3.
  - (g1) PacketHandler+InternalListeners — **done 2026-11-29**: 33 cases (1 recorded error path), diff 33/33, fuzz 9/9 (seed 42), deviation hunt 20/20 (including malformed/out-of-order frames), gate 13/13 with 95% coverage; ADR-035. Crate `rust/packet-flow`; harness `rust/record-harness-packetflow`. Compiled modules are loaded once through `load-compiled.js` with injected edges replaced in source (fixes recorder slowness).
  - (g2) Connection (including auth/token logic) — pending.
  - (g3) Bot — pending.
- (g4) browser client — **deferred after g3** (not out of scope): `browser/client/ServerClient.js`,
  `browser/SocketHook.js`, `browser/client/RequestHandler.js`, `browser/menu/MenuParser.js`.
  Legacy `browser/ServerClient.js` (173 lines, no importers) will never be ported.
- (h) Electron shell + preload (Tauri decision afterwards)

## Legacy / unreachable files — out of scope

Not imported from `dist/electron/electron.js` (see `dist-assessment.md:49-64`); reference only,
never ported: `util/Canvas.js`, `util/drawing/TextWriter.js`, `browser/ServerClient.js`,
`browser/menu/MenuData.js`, `electron/html.js`, `util/Constant.js`,
`util/drawing/ImageFilter.js`, `util/packets/PacketResponses.js`,
`util/packets/PacketSends.js`, all `.yedek-*` files. `auth/Login.js` (separate Puppeteer login
tool) and the PPScript graph (`ppscript/*`, `PPScript.js`, `bot/Auth.js` via the CLI barrel) are
**out of scope by user decision 2026-11-28** — reference only, never ported.

## Open questions

- Port scope for the Electron app under `dist/` (compiled JS, no source): decided in ADR-017;
  units will be read from the compiled output when that milestone starts.

## Out of scope

- Dependencies of the Electron app that are not needed by the core (`gifuct-js`, `jimp`,
  `mime-types`, `ndarray`, `pako`, `ts-delegate`, `uuid`, `ws`).
- UI/editor code: none in the core unit.
- Config files, environment variables, on-disk and wire formats: none in the core unit.

## Checkpoints

- After the unit's gate passes (reached 2026-11-28; user approved the lift).
- After the crate-level lift (reached 2026-11-28; stop before main-process).
- `app lift` is not applicable to this unit (ADR-023).
