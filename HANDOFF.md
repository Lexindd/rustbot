# Handoff — 2026-11-28

## Current state

- Wave 0 (`pixelbot-core`): lifted to a pure Rust library. Its post-lift `rust-anything gate`
  still fails only the napi `behavior` check by design (see below).
- Wave (a) `dist/util/data`: **done** — 57 cases, diff 57/57, fuzz 9/9, gate passed.
- Wave (b) packets/NetUtil/UIDManager/Protector/Bounds/FlagUtil/Helper: **done** — 22 cases,
  diff 22/22, fuzz 9/9, deviation hunt 25/25, gate passed. Canvas.js excluded coverage 95.7%.
- Wave (c) `dist/util/canvas/Canvas.js`: **done**.
  - Crate `rust/util-canvas`, shim `rust/record-harness-canvas` (async), 16 cases with
    `--pin-clock`. Real `mapdata.bin` slices and full-file decode summary; `disttoocean.zbin`
    compared as **decompressed** width/height, samples and FNV checksum via flate2.
  - `diff` **16/16**, `fuzz --seed 42` **9/9**, pre-gate deviation hunt **17/17**, `gate` passed
    all 13 checks (coverage 74%).
  - `pako` -> `flate2` (rust_backend), `ndarray` -> flat `Vec<u16>` (`x*height+y`), Jimp PNG
    bytes -> raw RGBA buffers with exact `rgbaToInt`/`intToRGBA` (ADR-029).
- Next wave: **(d) drawing + fonts**. Do not start without the user's go-ahead.

## Gate notes

- `rust/util-net`, `rust/util-data` and `rust/util-canvas` gates pass as-is.
- `rust/pixelbot-core` gate after its crate-level lift still reports `FAIL behavior` because it
  expects a freshly built napi `.node`; the 40 cases run as Rust tests instead. Do not fake the
  timestamp or restore napi.

## Pending decisions before later waves

- (f) PPScript: show the explicit evaluator design to the user before implementing `eval`.
- (g) Network: no live server exists. Propose a strategy based on recorded packet flows or a
  fake WebSocket server and ask the user before implementing. Wave (b) stubbed HTTP only.
- (h) Electron shell: wait for the Tauri decision; web UI stays.

## Git

- Repository is `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). Commits happen there only.
- `pxpbot/` (the original app) is outside the repository and must never be committed.

## Links

- `MAP.md` — scope, out-of-scope legacy files, wave states.
- `DECISIONS.md` — ADR-001..029.
- `GLOSSARY.md` — shared domain names.
- `dist-assessment.md`, `dist-inventory.md` — compiled `dist/` map and file sizes.
- `record-harness-canvas/index.js` — wave (c) async characterization shim.
- `record-harness-canvas-tools/{make-inputs,gen-colors,deviation-hunt}.js` — inputs, generated
  color tables and the pre-gate hunt.
- `util-canvas/src/{port.rs,colors.rs}` — the port.
- `util-canvas/cases.jsonl` — 16 recorded cases (never edit).
