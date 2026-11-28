# Decisions

Numbered in order; never renumbered. A changed decision gets a new ADR that supersedes the old.

## ADR-001: Shape is a library

Status: accepted (2026-11-28)
Context: `analyze --whole-app` found no main and no server; the entry point is the public API of
`pxpbot/resources/app/pixelbot-core`.
Decision: Port it as a pure Rust library crate. The crate's public API becomes the front door.
Consequences: No CLI or HTTP front door; `app front-door` produces a library crate.

## ADR-002: Port the full PixelQueueCore public API

Status: accepted (2026-11-28)
Context: `index.ts` declares `CoreHandle` and the `PixelQueueCoreInstance` surface.
Decision: Port every method in the public interface, including duplicate declarations such as
`clearQueueIndex` and `clearSendTimestamps`.
Consequences: No dead or deprecated method is dropped in the first pass.

## ADR-003: Drop unused dependencies

Status: accepted (2026-11-28)
Context: The core uses only `std`; the six dependencies with fit `unknown` are declared for the
Electron app, not imported by the unit.
Decision: The Rust port is std-only. `gifuct-js`, `jimp`, `mime-types`, `ndarray`, `pako` and
`ts-delegate` are out of scope; `uuid` and `ws` are not needed either.
Consequences: No dependency research is required for this unit.

## ADR-004: No keep units

Status: accepted (2026-11-28)
Context: The unit is pure logic; there is no UI or editor code.
Decision: Nothing stays in the source language.
Consequences: The lift removes the JS/TS wrapper entirely.

## ADR-005: Numeric equivalence

Status: accepted (2026-11-28)
Context: `record_send` uses floating-point pace and overhead math.
Decision: Integers, strings, booleans and bigint keys match exactly. Floating-point results match
within `1e-9` relative (absolute below 1), recorded with `--float-tolerance 1e-9`.
Consequences: `record`, `diff` and `gate` use the same tolerance.

## ADR-006: Error equivalence

Status: accepted (2026-11-28)
Context: The core throws only `Core not initialized. Call init_core first.` from `get_instance`.
Decision: Rust returns errors where the original throws or returns an error. Error variants and
semantics stay the same; exact wording may be idiomatic unless a caller depends on it.
Consequences: A Rust panic never stands in for a recorded error.

## ADR-007: Keep public API names and types

Status: accepted (2026-11-28)
Context: Callers use `posKey`, `dedupLookup`, `recordSend`, etc.
Decision: Keep the existing method names and types in the Rust API; rename only where Rust idioms
require it, and document the mapping in `GLOSSARY.md`.
Consequences: The binding surface stays stable.

## ADR-008: End state is scaffold

Status: accepted (2026-11-28)
Context: This is a whole-app port; the lift deletes the bindings.
Decision: Bridge with `--end-state scaffold`.
Consequences: Bindings are temporary and removed at lift.

## ADR-009: Targets

Status: accepted (2026-11-28)
Context: `package.json` lists `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`; the crate
uses edition 2021.
Decision: Target Windows x86_64 and aarch64, Rust edition 2021, library crate, hot-path speed.
Consequences: No other platform is required for the first port.

## ADR-010: Checkpoints

Status: accepted (2026-11-28)
Context: One unit.
Decision: Stop for the user's go-ahead after the unit's gate passes and after `app lift`.
Consequences: No further unit starts without approval.

## ADR-011: Cutover

Status: accepted (2026-11-28)
Context: A library has no production traffic switch.
Decision: Lift to a pure Rust crate at the end; keep the original JS/TS as reference.
Consequences: The original package stays in place until the user says otherwise.

## ADR-012: index.js is glue

Status: accepted (2026-11-28)
Context: `index.js` only loads a native binding and re-exports types.
Decision: Do not port it; delete it at lift.
Consequences: It is not a unit in the port.

## ADR-013: Recording seeds

Status: accepted (2026-11-28)
Context: There are no tests.
Decision: Seed characterization cases from the current behavior plus edge cases, then review them
with the user. Real workloads can be added with `--inputs`.
Consequences: The recorded cases are the characterization suite.

## ADR-014: No extra compatibility surface

Status: accepted (2026-11-28)
Context: The core has no config files, environment variables, on-disk formats or wire formats.
Decision: Preserve nothing beyond the public API.
Consequences: No compatibility shims.

## ADR-015: Keep singleton semantics

Status: accepted (2026-11-28)
Context: The original uses a global `OnceCell` with `init_core` and `get_instance`.
Decision: Keep the singleton for the first port; refactor to constructible instances only in a
later reshape pass after replay passes.
Consequences: Behavior stays equivalent.

## ADR-016: Original is not runnable

Status: superseded by ADR-019 (2026-11-28)
Context: `src/lib.rs` had duplicate fields and methods, so `cargo build` failed. `index.ts`
imported a native module that was not present.
Decision: Fix the original minimally until it builds and runs.
Consequences: See ADR-019.

## ADR-017: Target scope is core + main-process, web UI stays

Status: accepted (2026-11-28)
Context: `analyze --whole-app pxpbot/resources/app` detects an Electron desktop shell and
recommends porting the main-process logic while keeping the web UI. The app's logic is in
compiled JS under `dist/`; the UI is HTML/CSS/JS.
Decision: The target is a Rust main-process/core with the existing web UI kept. `pixelbot-core`
is the first milestone; the Electron main, bot, connection, drawing and PPScript logic follow.
Consequences: The UI is not rewritten in the first pass. `dist` JS is ported by reading the
compiled output, because no TS source or source maps exist.

## ADR-018: First milestone is pixelbot-core

Status: accepted (2026-11-28)
Context: The core is already Rust and now builds; it is the smallest unit and the foundation for
the main-process port.
Decision: Finish `pixelbot-core` as a pure Rust library and pass its gate before starting the
Electron main-process units.
Consequences: No main-process unit starts before the core gate passes.

## ADR-019: Minimal fixes to the original

Status: accepted (2026-11-28)
Context: The original had to build and run before it could be recorded.
Decision: Removed duplicate struct fields and methods in `src/lib.rs`; fixed `BigInt` tuple
destructuring, `u64` NAPI parameters (`i64`), `dedup_lookup` cast and `next_gap` initializer;
added `js_name` for `init_core`/`get_instance`; removed the duplicate `CoreHandle` export in
`index.ts`; added a 4-line CommonJS loader `pixelbot-core.js` for the ESM import. No new features
and no new API surface were added.
Consequences: `cargo build --release` succeeds, the native module loads, and `record` runs.

## ADR-020: Core recording strategy

Status: accepted (2026-11-28)
Context: `record` only sees `createPixelQueueCore`; the real API is the native `CoreHandle`
methods, which the TS unit does not export. The 200 generated cases all throw
`Core not initialized`.
Decision: Add `rust/record-harness`, a characterization shim whose `runOps(ops)` replays an
operation sequence against a fresh native module process and returns the per-op results. Record
against it, then port `run_ops` plus the full core into `rust/pixelbot-core`.
Consequences: `diff` covers the full core behavior (40 cases); the shim is a test tool, not app
code.

## ADR-021: Harness crate settings

Status: accepted (2026-11-28)
Context: The generated crate used napi 3 and `napi-build`, which needs `libnode.dll` on Windows
and is not present. The original core uses napi 2 with no `build.rs`.
Decision: Use napi 2 (`napi8`), edition 2021, and no `build.rs`/`napi-build`, matching the
original crate.
Consequences: `rust-anything build` produces a loadable `.node` without extra tooling.

## ADR-022: `run_ops` leaves the public API at lift

Status: accepted (2026-11-28)
Context: `run_ops` exists only to replay characterization sequences against the core; it is the
unit that `rust-anything record` can see, not part of the original app API.
Decision: After `app lift`, the public API is `PixelQueueCore`, `CoreHandle`, `init_core` and
`get_instance`. `run_ops` and its `runOps` binding are removed (or kept strictly as a
test-only module, not exported by the crate front door).
Consequences: The front-door/wire stage must expose the real core API, not the harness.

## ADR-023: Crate-level lift for `pixelbot-core`; no front-door/wire

Status: accepted (2026-11-28)
Context: `dist/` never imports `pixelbot-core`, so the unit has no original call site, no app
fallback and no shadow to redirect. `rust-anything app front-door`, `app wire` and `app lift`
operate on `rust/app` and require an app replay; they would add ceremony, not coverage. There is
no standalone unit-level lift command; `whole-app.md:207-229` describes the lift checklist, and
line 221 requires a library's cases to become Rust tests.
Decision: Skip front-door/wire/app lift for this unit. Apply the lift checklist by hand to
`rust/pixelbot-core`: remove napi bindings, `cdylib`, `src/js.rs`, `src/wire.rs`, `index.cjs` and
the `.node` artifact; keep `port.rs` as an `rlib` re-exporting only `PixelQueueCore`,
`CoreHandle`, `init_core` and `get_instance`; make `run_ops` test-only; convert all 40 recorded
cases into the `recorded_cases_match` Rust test reading `cases.jsonl` unchanged.
Consequences: `cargo test` is the proof after the lift. `rust-anything gate` still checks the
old napi contract: its `behavior` check fails because no freshly built `.node` exists, even
though its other 12 checks pass. That is expected for a lifted library and is recorded in
`HANDOFF.md`; it is not a behavior mismatch. The Electron main-process milestone starts with
its own front-door decision after user approval.
