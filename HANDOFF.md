# Handoff — 2026-11-28

## Current state

- Wave 0 (`pixelbot-core`): lifted to a pure Rust library. Its post-lift `rust-anything gate`
  still fails only the napi `behavior` check by design (see below).
- Wave (a) `dist/util/data`: **done** — 57 cases, diff 57/57, fuzz 9/9, gate passed.
- Wave (b) packets/NetUtil/UIDManager/Protector/Bounds/FlagUtil/Helper: **done**.
  - One crate `rust/util-net` (napi 2 + `async`, no `build.rs`), recorded through the async
    shim `rust/record-harness-net` with 22 cases and `--pin-clock`.
  - `diff`: **22/22**; `fuzz --cases 30 --seed 42`: **9/9**.
  - Pre-gate deviation hunt `record-harness-net-tools/deviation-hunt.js`: **25/25** agree after
    closing 8 unrecorded-branch differences (ADR-028).
  - `gate`: **passed** all 13 checks (coverage 78%; Canvas.js lines loaded as a dependency are
    in the denominator but not executed in this wave).
- Next wave: **(c) `dist/util/canvas/Canvas.js`**. Do not start without the user's go-ahead.

## Gate notes

- `rust/util-net` and `rust/util-data` gates pass as-is.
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
- `DECISIONS.md` — ADR-001..028.
- `GLOSSARY.md` — shared domain names.
- `dist-assessment.md`, `dist-inventory.md` — compiled `dist/` map and file sizes.
- `record-harness-net/index.js` — wave (b) async characterization shim.
- `record-harness-net-tools/{make-inputs,gen-enums,deviation-hunt}.js` — inputs, enum source
  generator and the pre-gate hunt.
- `util-net/src/port.rs`, `util-net/src/enums.rs` — the port.
- `util-net/cases.jsonl` — 22 recorded cases (never edit).
