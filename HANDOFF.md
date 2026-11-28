# Handoff — 2026-11-28

## Current state

- Waves 0, (a), (b), (c): **done** (`MAP.md` has case/diff/fuzz/gate numbers).
- Wave (d) part 1 (geometry/line/font/text): **done** — `rust/draw-basic`, 15 cases, gate passed.
  The horizontal/vertical `LineDrawer` hang was verified with the **real** compiled module and
  a real `Bot` instance (not a shim artifact); documented in ADR-030.
- Wave (d) part 2 (filter/dither): **done**.
  - Crate `rust/draw-filter`, shim `rust/record-harness-draw2`, real 16×16 PNG from the app's
    `node_modules` decoded to raw RGBA by Jimp in `make-inputs.js`; compressed PNG bytes are
    never compared.
  - `diff` **14/14**, `fuzz --seed 42` **9/9**, pre-gate deviation hunt **9/9**, `gate` passed
    all 13 checks. One top-level error case appended, first 13 lines unchanged (ADR-006).
  - Jimp `intToRGBA` needed explicit `& 0xff` masks; no pixel-output disagreement remained.
- Out of scope by user decision: `ppscript/*`, `PPScript.js`, `auth/Login.js` (`MAP.md`).
- Next: **(d) part 3 — image/GIF** (`ImageDrawer.js`, `AnimationDrawer.js`). Wait for approval.

## Gate notes

- Gates pass for `util-net`, `util-data`, `util-canvas`, `draw-basic`, `draw-filter`.
- `rust/pixelbot-core` post-lift gate still reports `FAIL behavior` by design (no napi `.node`).

## Pending decisions before later waves

- (g) Network: no live server; propose packet-flow or fake-WebSocket strategy and ask first.
- (h) Electron shell: wait for the Tauri decision; web UI stays.
- Part 3: choose PNG/GIF decode crates; ask the user if Jimp/gifuct-js pixel output differs.

## Git

- Repository `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). `pxpbot/` is never committed.

## Links

- `MAP.md`, `DECISIONS.md` (ADR-001..031), `GLOSSARY.md`.
- `record-harness-draw2/` and `record-harness-draw2-tools/`.
- `draw-filter/src/{port.rs,colors.rs}` — the port; `draw-filter/cases.jsonl` — 14 cases.
