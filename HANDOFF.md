# Handoff — 2026-11-28

## Current state

- Waves 0, (a), (b), (c) and all three parts of (d): **done** (`MAP.md` has per-unit numbers).
- Wave (d) part 3 (image/GIF): **done**.
  - Crate `rust/draw-image`, shim `rust/record-harness-draw3`; `gifuct-js` -> `gif` crate 0.13
    with RGBA output; compressed bytes never compared.
  - Real 16×16 PNG and three real GIF fixtures from the app's own `node_modules` were used via
    `--inputs`. Frame RGBA, delays and disposal types matched (ADR-032).
  - `diff` **10/10**, `fuzz --seed 42` **9/9**, pre-gate deviation hunt **9/9**, `gate` passed
    all 13 checks (coverage 42%).
  - Resize gap closed: Jimp bilinear (the only reachable mode) was hand-ported; five real-PNG
    scales match with 0 differing pixels (`verify-resize.js`). 15 cases now, gate passed.
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).
- Next: **(e) `dist/bot/PixelQueue.js`** (reuses `rust/pixelbot-core`). Wait for approval.

## Gate notes

- Gates pass for `util-net`, `util-data`, `util-canvas`, `draw-basic`, `draw-filter`, `draw-image`.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).

## Pending decisions before later waves

- (e) PixelQueue will consume the lifted `rust/pixelbot-core` crate.
- (g) Network: no live server; propose packet-flow or fake-WebSocket strategy and ask first.
- (h) Electron shell: wait for the Tauri decision; web UI stays.
- Resize interpolation parity (part 3 gap) needs a decision if image scaling must be ported.

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..032), `GLOSSARY.md`.
- `record-harness-draw3/` and `record-harness-draw3-tools/`.
- `draw-image/src/{port.rs,colors.rs}` — the port; `draw-image/cases.jsonl` — 10 cases.
