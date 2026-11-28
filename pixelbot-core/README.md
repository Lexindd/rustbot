# pixelbot-core-rs

Pure Rust library port of `pxpbot/resources/app/pixelbot-core`. No napi bindings and no
`.node` artifact: the crate is an `rlib`.

## Public API

- `PixelQueueCore` — queue/pacing state
- `CoreHandle` — shared handle over the singleton
- `init_core(target_pps, max_pps, burst_window_ms)`
- `get_instance() -> Result<CoreHandle, String>`

`run_ops` is a test-only replay helper (`#[cfg(test)]` in `src/port.rs`), not an export.
The 40 cases in `cases.jsonl` run as a Rust test (`recorded_cases_match`).

## Loop

```sh
cargo test                    # includes all 40 recorded cases
rust-anything gate .          # definition-of-done report
```

The original native module and `rust/record-harness` stay in place as references.
