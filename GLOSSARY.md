# Glossary

| Term | Meaning | Rust name |
| --- | --- | --- |
| PixelQueueCore | The queue/pacing core state. | `PixelQueueCore` |
| CoreHandle | Handle that wraps the shared core instance. | `CoreHandle` |
| `init_core` | Creates the global singleton. | `init_core` |
| `get_instance` | Returns the global handle or an error. | `get_instance` |
| pos_key | Packs `(x, y)` into one `u64`: `x << 32 | y`. | `pos_key` |
| dedup | Queue-index lookup by position key. | `dedup_lookup`, `dedup_insert`, `dedup_remove` |
| burst guard | Rate guard over a time window. | `burst_guard_delay` |
| burst window | Window in milliseconds for burst accounting. | `burst_window_ms` |
| pace | Pacing math for send intervals. | `record_send`, `next_gap`, `pace_pps` |
| target pps | Requested pixels per second. | `target_pps` |
| max pps | Upper pps bound. | `max_pps` |
| min pps | Lower pps bound. | `min_pps` |
| bot rate | Caller-supplied rate, clamped to 10..=100. | `bot_rate` |
| pace overhead | Measured overhead in milliseconds. | `pace_overhead` |
| skip-ahead | Checks whether a canvas pixel already has the target color. | `skip_ahead_check` |
| canvas | Row-major 16-bit color buffer, 3000 pixels per row. | `canvas: &[u8]` |
| queue index | Map from position key to queue position. | `queue_index` |
| `runOps` / `run_ops` | Characterization replay of an operation sequence; not app API. | test-only `run_ops` in `port.rs` |
| crate-level lift | Manual application of the lift checklist to a standalone library crate. | no rust-anything command; see ADR-023 |
