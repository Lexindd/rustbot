# Handoff — 2026-11-28

## Current state

- Wave 0 (`pixelbot-core`): lifted to a pure Rust library earlier this session. Its post-lift
  `rust-anything gate` still fails only the napi `behavior` check by design (see below).
- Wave (a) `dist/util/data`: **done**. One crate `rust/util-data` (napi 2, no `build.rs`),
  recorded through `rust/record-harness-data` with 57 cases and `--pin-clock` (tr-TR).
  - `diff`: **57/57**; `fuzz --cases 30 --seed 42`: **9/9** fresh cases match.
  - `gate`: **passed** all 13 checks (fmt, clippy, tests, unsafe, lockfile, ported, size 1.1x,
    literals, tests, error cases, panics, build, coverage 95%, api, behavior).
  - ADR-024/025 document the shim and locale. ADR-026/027: three deviations closed with cases
    55-57 (FIBONACCI center, ROTATE setter order, SORT_BY_COLOR TypeError); the `0×0` Hamiltonian
    hang remains an intentional port difference, proven by a Rust test and `hang-child.js`.
- Next wave: **(b) packets, NetUtil, UIDManager, Protector, Bounds, FlagUtil, Helper**.
  Do not start without the user's go-ahead.

## Gate notes

- `rust/util-data` gate passes as-is.
- `rust/pixelbot-core` gate after its crate-level lift still reports `FAIL behavior` because it
  expects a freshly built napi `.node`; the 40 cases run as Rust tests instead. Do not fake the
  timestamp or restore napi.

## Pending decisions before later waves

- (f) PPScript: show the explicit evaluator design to the user before implementing `eval`.
- (g) Network: no live server exists. Propose a strategy based on recorded packet flows or a
  fake WebSocket server and ask the user before implementing.
- (h) Electron shell: wait for the Tauri decision; web UI stays.

## Git

- Repository is `D:\PxpReborn\rust` (origin `Lexindd/rustbot`). Commits happen there only.
- `pxpbot/` (the original app) is outside the repository and must never be committed.

## Links

- `MAP.md` — scope, out-of-scope legacy files, wave states.
- `DECISIONS.md` — ADR-001..026.
- `GLOSSARY.md` — shared domain names.
- `dist-assessment.md`, `dist-inventory.md` — compiled `dist/` map and file sizes.
- `record-harness-data/index.js` — wave (a) characterization shim; `inputs.jsonl` its inputs.
- `record-harness-data/verify-of.js` — proof that `Modes.of` yields `Modes.toSort` coordinates.
- `util-data/src/port.rs`, `util-data/src/port/modes.rs` — the port.
- `util-data/cases.jsonl` — 54 recorded cases (never edit).
