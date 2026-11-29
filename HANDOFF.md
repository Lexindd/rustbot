# Handoff — 2026-11-29

## Current state

- Waves 0, (a), (b), (c), (d parts 1-3) and **(e) complete**: **done**.
- Resize gap closed in (d) part 3: Jimp bilinear hand-ported, 0 differing pixels on 5 real-PNG scales.
- Wave (e) PixelQueue: **done (full timing engine, supersedes the earlier partial scope)**.
  - Crate `rust/pixel-queue`, shim `rust/record-harness-pixelqueue`, **36 cases** with `--pin-clock`;
    no cases skipped or reduced, `cases.jsonl` never hand-edited.
  - `diff` **36/36**, `fuzz --seed 42` **9/9**, pre-gate deviation hunt **12/12**, `gate` passed
    **13/13** checks with coverage **87%** (1560/1775 original lines; user required >85%).
  - Ported: full `queueLoop`, `goThroughPixels`, `sendPixel`, `sortQueue`, `accurateTimeout` /
    `benchmarkTimeout`, `resolvePixel`, `placePixel`, `placeTree`, `sendWarPackets`, dedup index,
    skip-ahead, lag detection, war skipping, FRONT repair interleave, rate-limit/burst/pacing.
  - Design per user approval: `Clock`/`Runtime`/`VirtualRuntime` and `BotPort`/`ConnectionPort`
    traits; a real-time runtime and real network-backed bot are explicitly deferred (ADR-034).
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).
- Next: show the (g) network test strategy and wait for approval before implementing it.

## Open decision

- Wave (g): test strategy must be shown and approved before starting. Options to present: recorded
  packet flows through `Connection`/`PacketHandler` versus a local fake WebSocket server.
- The original `PixelQueue.js` has **no import of `pixelbot-core`** (ADR-033/034). No forced
  integration; `(g)` will implement `BotPort`/`ConnectionPort` against the real connection.

## Gate notes

- Gates pass for `util-net`, `util-data`, `util-canvas`, `draw-basic`, `draw-filter`, `draw-image`,
  `pixel-queue`.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..034), `GLOSSARY.md`.
- `record-harness-pixelqueue/` and `record-harness-pixelqueue-tools/`.
- `pixel-queue/src/port.rs` — the port; `pixel-queue/cases.jsonl` — 36 cases.
