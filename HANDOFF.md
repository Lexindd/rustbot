# Handoff — 2026-11-29

## Current state

- Waves 0, (a), (b), (c), (d parts 1-3), (e) and **(g1)**: **done**.
- Resize gap closed in (d) part 3: Jimp bilinear hand-ported, 0 differing pixels on 5 real-PNG scales.
- Wave (e) PixelQueue: full timing engine done; 36 cases, diff 36/36, gate 13/13, coverage 87%.
- Wave (g1) PacketHandler + InternalListeners: **done**.
  - Crate `rust/packet-flow`, harness `rust/record-harness-packetflow`.
  - 33 recorded cases (1 recorded error path), `diff` **33/33**, `fuzz --seed 42` **9/9**,
    pre-gate deviation hunt **20/20** (malformed/missing/out-of-order frames included),
    `gate` **13/13** with coverage **95%** (1184/1243 lines).
  - Real compiled modules loaded once via `load-compiled.js`; `ServerClient`, `ts-delegate`,
    socket and bot/connection are injected edges. Real ws/http implementations are deferred to
    integration (ADR-035). No local fake WebSocket server in the gate.
  - Recorder slowness root cause fixed: source-level require replacement prevents static
    resolution of the userscript chain; full record now takes ~1 s.
- (g2) Connection (including auth/token logic) — **next**, pending after g1 review.
- (g3) Bot — pending.
- (g4) browser client (`browser/client/ServerClient.js`, `SocketHook.js`, `RequestHandler.js`,
  `MenuParser.js`) — deferred after g3, listed in `MAP.md`. Legacy `browser/ServerClient.js`
  will never be ported.
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).

## Gate notes

- Gates pass for `util-net`, `util-data`, `util-canvas`, `draw-basic`, `draw-filter`, `draw-image`,
  `pixel-queue`, `packet-flow`.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..035), `GLOSSARY.md`.
- `record-harness-packetflow/` and `record-harness-packetflow-tools/`.
- `packet-flow/src/port.rs` — the port; `packet-flow/cases.jsonl` — 33 cases.
