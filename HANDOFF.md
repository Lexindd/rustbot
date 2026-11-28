# Handoff — 2026-11-28

## Where the port stands

- First milestone, `pixelbot-core`, is **lifted to a pure Rust library**. No napi bindings,
  no `cdylib`, no `.node` artifact. `rust/pixelbot-core` is an `rlib`.
- Public API: `PixelQueueCore`, `CoreHandle`, `init_core`, `get_instance`.
  `run_ops` is `#[cfg(test)]` only, not exported.
- All 40 recorded cases run as the Rust test `port::tests::recorded_cases_match`
  (`include_str!("../cases.jsonl")`, file unchanged). `cargo test`: **6 passed, 0 failed**.
  `cargo clippy --all-targets -- -D warnings`: clean.
- Fallback rate: **not applicable**. `dist/` never imports `pixelbot-core`, so front-door/wire
  were skipped (ADR-023). There is no `rust/app` and no `app-cases`.
- Wave: wave 0 complete. **Next: Electron main-process, only after user approval.**

## Gate status (be precise)

`rust-anything gate rust/pixelbot-core` after the lift:

- pass: fmt, clippy, cargo test, unsafe, lockfile, ported, size, literals, tests, error cases,
  panics, build, coverage (12 checks).
- **FAIL: `behavior`** — "pixelbot_core_rs.node is older than the crate's sources". This is the
  gate's napi contract: it expects a freshly built `.node` to run `diff` against. The lift removed
  that artifact and the `runOps` binding on purpose, so this check cannot pass for a lifted
  library. It is not a recorded behavior mismatch: the last gate before the lift passed all
  checks, and the 40 cases now pass as Rust tests. Do not fake the timestamp or restore napi
  just to turn this check green.

## What is in progress / broken

- Nothing in the core port. The gate limitation above is documented, not a bug to fix.
- `rust/pixelbot-core/rust-anything.json` is kept as the historical bridge record
  (`kind: napi`, export `runOps`, `end_state: scaffold`). Do not re-bridge from it.
- The original native module and `rust/record-harness` remain as reference only.

## Next step

Wait for explicit approval to start the Electron main-process milestone. When approved, load the
`rust-anything` skill and read `whole-app.md` before choosing a front-door shape (the app is an
Electron desktop shell; see `dist-assessment.md` for the file map and estimates).

## Links

- `MAP.md` — unit states, ADR index, wave list.
- `DECISIONS.md` — ADR-017..023 (scope, first milestone, lift decision).
- `GLOSSARY.md` — API name mapping and lift term.
- `core-parity.md` — ADR-019 behavior analysis, boundary cases, 40/40 comparison.
- `dist-assessment.md` — compiled `dist/` inventory, module map, difficulty, front-door analysis.
- `dist-inventory.md` — per-file size/line table.
- `rust/pixelbot-core/src/port.rs` — the port and the recorded-cases test.
- `rust/pixelbot-core/cases.jsonl` — the 40 recorded cases (do not edit).
