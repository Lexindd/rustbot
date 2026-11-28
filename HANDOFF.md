# Handoff — 2026-11-28

## Current state

- Waves 0, (a), (b), (c): **done** (see `MAP.md` for case/diff/fuzz/gate numbers).
- Wave (d) part 1 (geometry/line/font/text): **done**.
  - Crate `rust/draw-basic`, shim `rust/record-harness-draw1` with a lightweight `Bot.js` stub so
    the compiled drawing modules load once (~0.3 s) instead of pulling the full Bot chain
    (~4 s/case, which had stalled the first gate for >50 min).
  - 15 cases with `--float-tolerance 1e-9`; `diff` **15/15**, `fuzz --seed 42` **9/9**,
    pre-gate deviation hunt **15/15**, `gate` passed all 13 checks (size 2.5x).
  - Font glyph tables are generated as compact strings (ADR-030).
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).
- Next: **(d) part 2 — filter/dither** (`ImageFilter.js`, `ImageEffects.js`, `ImageUtil.js`),
  then part 3 image/GIF (`ImageDrawer.js`, `AnimationDrawer.js`). Wait for approval.

## Gate notes

- `rust/util-net`, `rust/util-data`, `rust/util-canvas`, `rust/draw-basic` gates pass.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).
- Do not fake timestamps or restore napi to green that check.

## Pending decisions before later waves

- (g) Network: no live server; propose packet-flow or fake-WebSocket strategy and ask first.
- (h) Electron shell: wait for the Tauri decision; web UI stays.
- If Jimp/gifuct-js pixel output differs in part 3, ask the user (do not guess).

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..030), `GLOSSARY.md`.
- `record-harness-draw1/{index.js,load-compiled.js,stub-bot.js}` and
  `record-harness-draw1-tools/{make-inputs,gen-fonts,deviation-hunt}.js`.
- `draw-basic/src/{port.rs,fonts_data.rs}` — the port; `draw-basic/cases.jsonl` — 15 cases.
