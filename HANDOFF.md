# Handoff — 2026-11-28

## Current state

- Waves 0, (a), (b), (c), (d parts 1-3) and the deterministic surface of (e): **done**.
- Resize gap closed in part 3: Jimp bilinear hand-ported, 0 differing pixels on 5 real-PNG scales.
- Wave (e) PixelQueue: **done (partial scope)**.
  - Crate `rust/pixel-queue`, shim `rust/record-harness-pixelqueue`, 17 cases with `--pin-clock`.
  - `diff` **17/17**, `fuzz --seed 42` **9/9**, pre-gate deviation hunt **12/12**, `gate` passed
    all 13 checks (coverage 60%).
  - Ported: add/read/dedup, pause/start/clear, requeue, configure, setLoadData, stats, speed,
    rate-limit penalty, burst guard, `_recordSend`, `placePixel`, load presets.
  - Not ported: perpetual `queueLoop`/timing engine, `sendPixel`, `goThroughPixels`, `sortQueue`,
    timeouts, `resolvePixel`, `placeTree`, `sendWarPackets`. Documented in ADR-033, not stubbed
    silently in the port.
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).
- Next candidates: (g) network, (h) Electron shell. Wait for approval and a strategy decision.

## Open decision

- The original `PixelQueue.js` has **no import of `pixelbot-core`**; its pacing helpers are
  separate. The "reuse `pixelbot-core`" instruction cannot be met as a real dependency without
  inventing a call site. Ask the user whether forced integration is still wanted.

## Gate notes

- Gates pass for `util-net`, `util-data`, `util-canvas`, `draw-basic`, `draw-filter`, `draw-image`,
  `pixel-queue`.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..033), `GLOSSARY.md`.
- `record-harness-pixelqueue/` and `record-harness-pixelqueue-tools/`.
- `pixel-queue/src/port.rs` — the port; `pixel-queue/cases.jsonl` — 17 cases.
