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

## ADR-024: Whole-app waves, legacy scope and the `util/data` shim

Status: accepted (2026-11-28)
Context: `dist-assessment.md` maps 49 compiled files. Several are unreachable from the Electron
entry or are superseded copies. The five `dist/util/data` files export objects/classes, not
plain functions, so `rust-anything bridge` refuses them and `record` cannot call them directly.
Decision: Follow the user's wave order (a)..(h), one crate and one gate per wave. Exclude the
legacy/unreachable files listed in `MAP.md` from scope; they stay as reference. For wave (a),
use one crate `rust/util-data` for all five data files, bridged from
`rust/record-harness-data/index.js`, with `--end-state scaffold`, napi 2 and no `build.rs`
(ADR-021). That shim exposes one `runOps(ops)` that dispatches to the compiled modules, resets
stateful ModeConfigs before each op, builds the `{width,height,pixels}` shape used by
`PixelQueue.js:936`, and captures `setInterval`/stdout for `startStatPrinter`.
Consequences: `record --pin-clock` is mandatory because `Modes.RANDOM`, shuffle configs, DOODLE,
HUMAN and HAMILTONIAN_SNAKE use `Math.random`. `Modes.of` is characterized through
`Modes.toSort`; `record-harness-data/verify-of.js` proves the hook coordinate sequence is the
same before those cases are recorded (run result: 6/6 sequences identical).

## ADR-025: `formatTime` locale is recorded as tr-TR, not hardcoded

Status: accepted (2026-11-28)
Context: `Statistics.js:74-77` calls `s.toLocaleString()` inside `formatTime`; V8/ICU on this
machine resolves to `tr-TR`, so `(1234567).toLocaleString()` is `"1.234.567"`. The only caller
is `StatType.TIME` in `startStatPrinter`, whose line goes to stdout/console — display only, no
protocol or storage format depends on it.
Decision: Record the cases with the machine default locale and write the resolved locale in the
case op arguments and this ADR. The Rust `format_time(ms, locale)` takes `locale` as a parameter
with default `"tr-TR"`, deriving the group and decimal separators from it; it does not embed a
fixed formatted string.
Consequences: A machine with a different ICU locale would need its cases re-recorded; the
locale is part of the recorded contract, not an implementation detail.

## ADR-026: Recorded deviations in the `util/data` port

Status: accepted (2026-11-28); items 2-4 superseded by ADR-027
Context: The faithful translation of 1,606 compiled `Modes.js` lines exposed four branches the
first 54 recorded cases did not cover.
Decision: Four deviations were documented rather than silently changed:
1. `HAMILTONIAN_SNAKE` on `0×0`: **the original loops forever in its cycle-closing `while`;
   the port returns `Err("empty grid")`.** This is an intentional, permanent deviation — a
   Rust function cannot return what never returns. `record-harness-data-tools/hang-child.js`
   demonstrates the hang (killed after 3 s) and a Rust unit test asserts the port's error.
2. `FIBONACCI.center(x, y)` was unreachable in the first port — **fixed by ADR-027**.
3. `degrees`/`radians` were applied in fixed order — **fixed by ADR-027**.
4. `SORT_BY_COLOR` defaulted a missing row to `0.0` where JS throws — **fixed by ADR-027**.
Consequences: Only item 1 remains as a documented difference. The other three now have their
own recorded cases at the end of `cases.jsonl` (55-57).

## ADR-027: Close three ADR-026 gaps with recorded cases

Status: accepted (2026-11-28)
Context: The user asked that deviations 2-4 be removed rather than documented. The original
can produce outcomes for all three, so they can be characterized normally; item 1 cannot.
Decision:
- `base_with_opts(name, pixels, opts)` now carries `FIBONACCI.center(x, y)`; the shim sets and
  resets the static JS setter around the op. Case 55 records default → `center(5,3)` → default.
- `ConfigOpts` keeps the JSON object's key order in `order: Vec<String>`; `rotate` applies the
  `center`/`degrees`/`radians` setters in that order, matching `Object.entries` in the shim.
  Case 56 records both key orders.
- `sort_by_color` returns `Err("Cannot read properties of undefined (reading '0')")` for a
  missing outer row, matching the original `TypeError` (ADR-006). Case 57 records it.
- A Rust unit test covers `0×0` Hamiltonian; no fabricated case was added to `cases.jsonl`.
Consequences: The first 54 case lines are byte-identical to the previous recording; only three
lines were appended. Re-recorded: 57 cases, `diff` 57/57, `fuzz --seed 42` 9/9, `gate` passed
(13/13, coverage 95%). `show-deviations.js` now shows original == port for items 2-4.

## ADR-028: Wave (b) — packets, NetUtil, UIDManager, Protector, Bounds, FlagUtil, Helper

Status: accepted (2026-11-28)
Context: The compiled JS exports classes and enum objects, not plain functions, so recording goes
through `rust/record-harness-net`. NetUtil and UIDManager expose promises, so the shim's `runOps`
is async and the crate uses napi 2 with the `async` feature (no `build.rs`). `Protector` reads
`Canvas.isValidColor`; Canvas itself stays in wave (c), so only that static predicate is
reproduced here (integer 0..=63 or 65535, verified against the compiled module).
Decision: One crate `rust/util-net` ports all seven areas as one unit. `PacketSends.js` has no
exports and stays in the legacy list. HTTP is stubbed in the shim: cases carry the canned
`{ok, json, text}` response, and the port reproduces URL construction, caching, not-ok logging
and result shapes. Real network I/O belongs to the network wave. Timers in `getUsername` are
stubbed to resolve immediately. `--pin-clock` is mandatory (caches and repair cooldown use
`Date.now()`).
Consequences:
- `getUniquePlayerId` throws `Invalid UUID` in the original: `uuid@14` rejects the custom
  namespace `"pixelplacejs-new"`. Per ADR-006 the port returns `Err("Invalid UUID")`.
- The shim returns some state by live reference (`emits`, `logs`, `protectedPixels`, `stats`,
  `queue`) but snapshots others (`map`, `lastRepairKeys` via spread/`Object.keys`); the port
  reproduces that distinction at serialization time. `protUnprotectAll` replaces the object, so
  earlier results keep the pre-clear reference.
- A pre-gate deviation hunt (`record-harness-net-tools/deviation-hunt.js`) found and closed 8
  differences: JS numeric coercion in `isInBounds`, loose `canvasId == 0` for strings, omitted
  `undefined` result in `getAuctionData`, explicit-null vs undefined in `FlagUtil` ref chains,
  `uidRegister` keeping a string uid while `getUsername` parses it, and empty outer `x` keys in
  `protectedPixels`. Final hunt: **25/25 probes agree**.
- `diff` 22/22, `fuzz --seed 42` 9/9, `gate` passed all checks (coverage 78%; the denominator
  includes compiled Canvas.js lines loaded as a dependency but not executed here).

## ADR-029: Wave (c) — Canvas with flate2, flat ndarray replacement and decompressed comparison

Status: accepted (2026-11-28)
Context: `Canvas.js` (674 compiled lines, `caution`) depends on `pako`, `ndarray`, `jimp` and
`ts-delegate`. The real files are `mapdata.bin` (180.294 B RLE/varint regions) and
`disttoocean.zbin` (840.064 B, zlib header `78 9c`). No crate table entry exists for these deps.
Decision: One crate `rust/util-canvas`, recorded through `rust/record-harness-canvas`. Library
choices: `flate2` (pure-Rust rust_backend) replaces `pako.inflate`; a flat `Vec<u16>` with
`x * height + y` replaces `ndarray` (verified against real `loadFromCanvasData` input order);
Jimp PNG bytes are replaced by raw RGBA buffers, with `rgbaToInt`/`intToRGBA` ported exactly.
Cases compare the **decompressed** ocean width/height, sampled u16 values and an FNV checksum,
never the compressed bytes. Real region data enters through `--inputs` both as 8 KB / 32 KB
slices of `mapdata.bin` supplied to the shim's stubbed `fs.readFileSync` and as a full-file
decode summary (checksum over 2500×2088 cells). The shim stubs network image loading so no
live server is needed.
Consequences:
- `diff` 16/16 (the first 14 lines are byte-identical; 2 error cases were appended for ADR-006),
  `fuzz --seed 42` 9/9, `gate` passed all checks (coverage 74%).
- Pre-gate deviation hunt `record-harness-canvas-tools/deviation-hunt.js`: **17/17** agree after
  fixing image scaling (`scale.amount`, `scale.width`), `getItemData`'s TypeError when no
  painting data is loaded, and normalizing the bridge's `undefined` marker in the comparison.
- Jimp image scaling uses nearest-neighbour resize in the port; recorded cases use uniform
  pixels, so interpolation differences are not observable. Real PNG byte parity is out of
  scope; wave (d) will handle image drawing semantics.

## ADR-030: Scope exclusions and wave (d) part 1 — geometry, line, font, text

Status: accepted (2026-11-28)
Context: The user excluded `ppscript/*`, `PPScript.js` and `auth/Login.js` from the port; that is
recorded in `MAP.md` (no evaluator work). Wave (d) is split into geometry/line/text/font first,
then filter/dither, then image/GIF. The compiled drawing modules import `Bot.js` only for tsc
`__metadata` decorators, but that dependency chain took ~4 s to load per case and made the
first gate run exceed 50 minutes.
Decision: One crate `rust/draw-basic` for part 1, recorded through `rust/record-harness-draw1`.
The shim compiles the four original drawing files after replacing only their `Bot.js` require
with a lightweight stub (`load-compiled.js`), so the drawing logic is unchanged while the
module chain loads once in ~0.3 s. `--float-tolerance 1e-9` is used. Font tables are generated
from the compiled `Font.Font` as three compact `name||height||glyphs` strings and parsed in
Rust, keeping the crate at 658 lines (2.5x the measured JS) instead of one line per glyph.
Consequences:
- Compiled `LineDrawer` never terminates on purely horizontal/vertical lines. Verified with
  the **real, stub-free** compiled `LineDrawer` and a **real `Bot` instance**
  (`new Bot({boardID: 6}, {})`), replacing only `placePixel` with a recorder; three hook return
  shapes (`Promise.resolve`, plain value, thenable) and a timer-resolving promise all stalled
  after the first `PLACE 0 0`. A traced copy of the real module showed `BEGIN->H 4 1` then
  `PLACE 0 0` and no further generator step. This is a genuine original bug in isolation, not
  an artifact of the shim's `Bot.js` stub. Recorded cases use diagonal and single-point lines
  only; the port returns an error for that branch rather than hanging (same pattern as
  ADR-026 item 1).
- Pre-gate deviation hunt `record-harness-draw1-tools/deviation-hunt.js`: **15/15** agree after
  fixing empty-geometry results (`[]`, not an error) and tab/CR handling in text.
- `diff` 15/15, `fuzz --seed 42` 9/9, `gate` passed all 13 checks with a single bounded run
  (<10 min). Next sub-part: filter/dither; then image/GIF.

## ADR-031: Wave (d) part 2 — filter/dither with real image pixels

Status: accepted (2026-11-28)
Context: `ImageEffects.js` (FilterMode STANDARD/FLOYD_STEINBERG, EffectMode NONE/GREYSCALE/INVERT)
and `ImageUtil.js` are the active filter/dither path; `ImageFilter.js` stays out of scope
(`fan_in=0`, already listed in `MAP.md`). Jimp is the external dependency; real PNG bytes are not
a stable comparison target for this port.
Decision: One crate `rust/draw-filter` recorded through `rust/record-harness-draw2`. A real
16×16 PNG from the app's own `node_modules` is decoded once by Jimp in `make-inputs.js` and fed
as raw RGBA through `--inputs`; the port compares **pixel arrays**, never compressed bytes.
Jimp's `intToRGBA` is ported with explicit `& 0xff` masks (a missing mask produced a wrong
palette id during the first diff). `getPixelData` supports the `pixels` and local `buffer`
branches plus their error paths; remote `path`/`url` image decoding is deferred to part 3.
Consequences:
- `diff` 14/14 (first 13 case lines byte-identical; one top-level error case appended for
  ADR-006), `fuzz --seed 42` 9/9, pre-gate deviation hunt 9/9, `gate` passed all 13 checks.
- The real PNG's filtered output matched the original for every mode/effect combination; no
  Jimp pixel-output question was needed.
- Part 3 (image/GIF) will choose the PNG/GIF decode crates and revisit real image bytes.

## ADR-032: Wave (d) part 3 — ImageDrawer/AnimationDrawer with the gif crate

Status: accepted (2026-11-28)
Context: `ImageDrawer.js` and `AnimationDrawer.js` are the final drawing units. `gifuct-js` has
no crate-table entry; Jimp interpolation (bilinear/bicubic/nearest) is not guaranteed to match a
Rust crate. GIF frames were compared as raw RGBA canvases, with delay and disposal metadata.
Decision: One crate `rust/draw-image` recorded through `rust/record-harness-draw3`.
`gifuct-js` -> `gif` crate 0.13 with `ColorOutput::RGBA`; compressed GIF bytes are never compared.
Disposal method and delay are parsed from the GIF Graphic Control Extension and checked beside
the RGBA frames. The shim stubs `Bot.js` only for tsc metadata and serves GIF bytes from a fake
path so `AnimationDrawer.playGif()` runs unchanged. The default animation `mode` is a function
that `AnimationDrawer.get()` calls with the frame index, producing a Promise that the original
rejects as an invalid mode; recorded animation cases therefore supply a frame-indexed ROWS mode
through `modeKind`, and the original error path is recorded too.
Consequences:
- Resize gap closed 2026-11-28 at the user's request: `electron.js:278-289` really calls
  `drawImage({width,height})`, and the only reachable mode is `Jimp.RESIZE_BILINEAR`
  (`ImageUtil.js:55/58/61`); no bicubic/nearest/hermite/bezier call exists in `dist/`.
  `AnimationDrawer` passes no width/height, so it never resizes. Instead of choosing an `image`
  crate filter with different weights, the port hand-copies Jimp's `bilinearInterpolation`
  from `@jimp/plugin-resize/src/modules/resize2.js:50-104` (floor/ceil neighbours,
  `(k-kMin)*vMax+(kMax-k)*vMin`, `Math.round`). Five cases with the real 16×16 PNG were recorded
  (8×8, 24×24, 32×16, 16×32 and AUTO width). `verify-resize.js` reports **0 differing pixels,
  0 differing channels, max abs diff 0** for all five; no user decision on interpolation was
  needed and no shortcut was taken.

## ADR-033: Wave (e) — PixelQueue deterministic surface

Status: accepted (2026-11-28)
Context: `PixelQueue.js` is a 1,177-line compiled class with a perpetual async `queueLoop`,
34 async risk sites and 25 clock/random sites. The file does **not** import `pixelbot-core`; its
rate-limit, burst and pacing helpers are separate implementations. Forcing the lifted
`rust/pixelbot-core` crate into this unit would change behavior rather than reuse an existing call
site.
Decision: Crate `rust/pixel-queue` ports the deterministic public surface through
`rust/record-harness-pixelqueue`: add/read/dedup, pause/start/clear, requeue, configure,
setLoadData, stats, placement speed, `_rateLimitPenalty`, `_burstGuardDelay`, `_recordSend`,
`placePixel` and the load presets. `queueLoop` is stubbed in the shim so the perpetual loop
cannot dominate the recording; `--pin-clock` fixes `Date.now()`. The shim's `state()` copies the
queue arrays but passes `data` objects and `timestamps` by reference; the port reproduces that at
serialization time.
Consequences:
- `diff` 17/17, `fuzz --seed 42` 9/9, pre-gate deviation hunt 12/12, `gate` passed all 13 checks.
- Not ported in this unit (out of recorded scope): the perpetual `queueLoop`/`sendPixel`/
  `goThroughPixels` timing engine, `sortQueue`, `benchmarkTimeout`/`accurateTimeout`,
  `resolvePixel`, `placeTree`, `sendWarPackets` and the promise-resolution paths. Gate coverage
  is 60%; those lines are honestly unexecuted, not silently stubbed in the port.
- The user's "reuse `pixelbot-core`" instruction cannot be satisfied as a direct dependency
  without inventing a call site the original does not have; a decision is needed if forced
  integration is still wanted.
- Real PNG (16×16 icon) and three real GIF fixtures from the app's `node_modules` were used with
  `--inputs`. `gif` matched gifuct-js frame RGBA, delays and disposal types for all of them; no
  pixel-output question was needed. Transparent pixels are normalized to `(0,0,0,0)` because
  gifuct-js starts from a zeroed canvas.
- `diff` 10/10, `fuzz --seed 42` 9/9, pre-gate deviation hunt 9/9, `gate` passed all 13 checks
  (coverage 42%; the denominator includes the un-executed Modes/Canvas/NetUtil dependency chain).

## ADR-034: Wave (e) complete — trait-based runtime and full timing engine

Status: accepted (2026-11-29)
Context: ADR-033 deliberately left the perpetual `queueLoop`, `sendPixel`, `goThroughPixels`,
`sortQueue`, timeout/promise logic and resolve paths out of recorded scope. The user asked for the
full engine and approved the design with two conditions: the clock/scheduler must sit behind a
trait (virtual implementation now, real-time implementation deferred to a note), and the bot /
connection dependencies must sit behind traits implemented by case-data stubs so wave (g) can
later implement them against a real connection.
Decision: `rust/pixel-queue/src/port.rs` now ports the whole engine. `Clock`, `Runtime` and
`VirtualRuntime` provide virtual `Date.now()`, `setTimeout`, `setImmediate` and hrtime; a
real-time implementation is explicitly deferred and documented here, not written. `BotPort` and
`ConnectionPort` are implemented by `CaseBot` / `CaseConnection` from case data only; wave (g)
will implement the same traits for the real connection. No `pixelbot-core` dependency is forced:
the compiled `PixelQueue.js` has no such import and ADR-033's boundary stays valid.
The harness `rust/record-harness-pixelqueue/index.js` loads the real compiled modules (no fake
substitution), installs a non-writable virtual `Date`, pins the CPU-dependent `hrtime` benchmark
to 1 ms, and drives every awaited operation with `settle()` so virtual timers advance while JS
awaits. The harness installs no-op instance overrides for the perpetual `queueLoop` and for
`accurateTimeout` (which records the callback in a deterministic pending-call queue), while the
`loop`/`through` ops call the real prototype methods so the engine bodies are really executed and
counted in coverage. The port reproduces the harness's observable snapshot rules: `timestamps`, `emits`,
`stats`, `data` objects and `resolves` are live references, while `logs` and `connection` are
copies; microtask-boundary effects (send completion after `await resolvePixel`/`await emit`) are
deferred to `flush_deferred()` so they appear only in live-reference fields. `accurateTimeout`
clamps invalid times, advances the virtual clock and schedules the callback; `queueLoop` and
the lag callback are driven by virtual timers; `goThroughPixels` includes skip-ahead, lag
detection, war skipping, dedup index updates and FRONT repair interleave.
Consequences:
- 36 sequences in `inputs.jsonl`; none skipped or reduced. `diff` **36/36**, `fuzz --seed 42`
  **9/9**, pre-gate deviation hunt **12/12**, `gate` passed all 13 checks with coverage
  **87%** (1560/1775 original lines) — above the user's >85% requirement.
- A pre-gate deviation probe (`speed` below `bot.rate`) exposed a missing warning; it was fixed
  against the original, and the hunt now agrees 12/12. No recorded answer was hardcoded and
  `cases.jsonl` was never hand-edited.
- The remaining unexecuted lines are documented by the gate report (invalid-timeout clamp,
  benchmark loop internals, rare branch guards). They are real code paths not reached by the
  current sequences, not silent stubs in the port.
- Real-time `Clock`/`Runtime` and real `BotPort` implementations are intentionally deferred;
  this ADR is the note required by the user's approval.

## ADR-035: Wave (g) network strategy and g1 boundary

Status: accepted (2026-11-29)
Context: The user approved the network strategy after (e): sub-waves g1 PacketHandler +
InternalListeners, g2 Connection, g3 Bot; recorded packet flows with an injected fake socket and
external edges; no local fake WebSocket server in the gate; each sub-wave gets diff, fuzz,
deviation hunt, gate and commit+push, and g1 stops for review. The approved additions were to
identify the exact `ServerClient` import, to derive packet flows from real compiled formats rather
than invented bytes, to include malformed/missing/out-of-order frames in the deviation hunt, and
to record that real ws/http implementations must be written at integration time.
Decision: `Connection.js`, `PacketHandler.js` and `InternalListeners.js` import
`dist/browser/client/ServerClient.js` (the active 254-line class), not the legacy
`dist/browser/ServerClient.js` (173 lines, no importers). The bot path only uses `instanceof`
checks; real ServerClient instances belong to `browser/SocketHook.js`. Per the user's follow-up,
ServerClient remains an **injected edge** in g1..g3, is listed as **deferred (not out of scope)**
g4 in `MAP.md` together with `SocketHook.js`, `RequestHandler.js` and `MenuParser.js`, and is never
loaded into g1's coverage denominator. Auth/token logic lives in `Connection.js` and is ported in
g2. Legacy `browser/ServerClient.js` will never be ported.
Crate `rust/packet-flow` (g1) ports `PacketHandler.js` and `InternalListeners.js` with the
`PAlive` helpers. The harness `rust/record-harness-packetflow` drives the real compiled modules
through Engine.IO frames `0`/`40`/`2` and PXP frames `42["key",value]` — the exact format
`Connection.send` builds with `42["type",JSON.stringify(value)]` — and records send/emit/listener
effects from case-data bot/connection stubs. Frames cover handshake, auth, errors, rate changes,
keepalive, pixels, canvas, areas/war, chat and malformed/duplicate/out-of-order input.
Consequences:
- Real `ws` and `http` implementations are **not** written here; they must be written when the
  bot is integrated with the live connection, behind the same injected edges. No local fake
  WebSocket server is part of the gate.
- The harness pins clock and random exactly as recorded, so `PAlive`'s random keepalive string is
  reproducible; `process.exit` is injected as a recorded call so fatal error branches can be
  characterized without ending the recording process.
- g1 is intentionally limited to these two files (plus PAlive). `Connection`, `Bot` and the
  browser client stay out of this crate and are covered by later sub-waves.
- Recorder performance root cause (found by measuring per case, then isolating each require in a
  throwaway harness): runtime `Module._load` interception is not enough, because the recorder
  resolves `require()` strings statically and scanned the userscript chain (`ws`, `Bot`,
  `RequestHandler`, `MenuParser`) behind `ServerClient` — about 100 s per case. `load-compiled.js`
  now writes source-replaced copies under the harness root with static `require` strings and
  requires them once; full recording of 33 cases takes ~1 s. The harness installs its virtual
  clock/timers once and resets only mutable state per case; no real timers or sockets are left
  open. `diff` 33/33, `fuzz --seed 42` 9/9, deviation hunt 20/20, `gate` 13/13 with coverage 95%
  (1184/1243 lines). A recorded `unknown op` case satisfies the recorder's error-path check.
