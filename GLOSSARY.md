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
| virtual clock | Deterministic `Date.now`/`setTimeout`/`setImmediate`/hrtime used while recording; a real-time implementation is deferred. | `Clock`, `Runtime`, `VirtualRuntime` (ADR-034) |
| bot / connection ports | Case-data stubs now; wave (g) implements the same traits against the real connection. | `BotPort`, `ConnectionPort`, `CaseBot`, `CaseConnection` |
| crate-level lift | Manual application of the lift checklist to a standalone library crate. | no rust-anything command; see ADR-023 |
| pixels (mode input) | `{width, height, pixels[x][y]}` grid built by `PixelQueue.sortQueue`. | `Pixels` in `util-data/port.rs` |
| base mode | Coordinate traversal (ROWS, HILBERT, RANDOM, ...). | `modes::base` |
| config modifier | Post-processing of a coordinate list (REVERSE, OFFSET, ROTATE, ...). | `modes::config`, `ConfigOpts` |
| stat resolver | Formats one `StatType` into a status-line part. | `stat_line` |
| `toLocaleString` | Locale-aware grouping used by `formatTime`; recorded as tr-TR. | `format_time(ms, locale)`, ADR-025 |
| uidMap | Ordered uid → username map in UIDManager. | `Ctx.uid_map` |
| paintingCache / userCache | NetUtil caches with a 300000 ms expiry. | `Ctx.painting_cache`, `Ctx.user_cache` |
| `_lastRepairAt` | Protector repair cooldown by `"x,y"` key. | `ProtectorState.last_repair` |
| live-reference result | Shim arrays/objects returned by reference, so earlier results see final state. | ADR-028 |
| mapdata.bin | RLE/varint region grid (2500×2088) for world-war canvases. | `decode_varint`, `decode_region` |
| disttoocean.zbin | zlib-compressed u16 distance grid; compared after inflate. | `inflate_ocean` (flate2), ADR-029 |
| ndarray replacement | Flat u16 buffer indexed `x * height + y`. | `Canvas.data` in `util-canvas` |
