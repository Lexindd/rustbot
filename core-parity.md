# Core parity notes

## ADR-019 fixes: behavioral effect

| Fix | Effect on behavior |
| --- | --- |
| Duplicate struct fields / methods removed | Compile-time only; the surviving definitions are the ones the code already used. No runtime change. |
| `BigInt::get_u64()` destructured as `let (_, pk, _)` | napi 2 returns `(lossless, value, sign)`. The old destructuring was a compile error. Taking the value word makes dedup keys above `i32`/`i64` range exact. The sign flag stays ignored, so `-1n` maps to key `1` (verified against the original). |
| `u64` NAPI parameters changed to `i64` | N-API has no `u64`; JS numbers become `i64`. Values up to `2^53` are exact. Above `2^53` the JS number is already rounded before the call, so the original and the port see the same double. Above `i64::MAX` napi clamps to `i64::MAX`; the original then does `as u64`, and the port clamps the same way. Negative values wrap two's-complement (`-1 as u64 == u64::MAX`); the port does the same. |
| `dedup_lookup` return `u32` -> `i32` | The `-1` "not found" sentinel stays `-1`. A stored position above `i32::MAX` also reads back negative (e.g. `4294967295 -> -1`), matching the original's `*v as i32`. |
| `next_gap: None` initializer | `getNextGap` returns `null` before the first `recordSend`, matching the original. |

No large-number divergence was found inside the JS-number domain: the JS-to-native boundary
rounds/clamps before the core sees the value, and the port reproduces the same `u32` modulo,
`i64` clamp and `u8` range check. Dedup keys travel as BigInt strings, so they stay exact through
`u64`.

## Recording scope

40 recorded cases, 98% of the harness lines (134/136). The two unexecuted lines are the
child-process `argv` guard (`index.js:140-141`), which the library entry point never reaches.

Boundary cases include:

- `posKey(-1, 0) = 18446744069414584320`, `posKey(4294967296, 1) = 1` (`u32` wrap)
- dedup keys `u64::MAX`, `u64::MAX - 1`, `2^63`, and `"-1"` (magnitude `1`)
- dedup position `-1` reads back as `-1`
- `recordSend` beyond `i64::MAX` (napi clamp)
- pace window at 1000 ms (kept) and 1001 ms (dropped)
- burst window 0 and exact-boundary repeated hits
- bot rate `0, 9, 10, 100, 101, u32::MAX, -1, 2^32`
- min pps `0, 1, u32::MAX, -1`
- singleton order: `init` then `init`, `init` then `noInit`, `noInit` then `init`

## Original native module vs ported crate

Before the lift, `rust/record-harness-tools/compare.js` ran every recorded sequence through both:

- original: `pxpbot/resources/app/pixelbot-core/pixelbot-core.node` (through the harness)
- ported: `rust/pixelbot-core/pixelbot_core_rs.node`

Result: **40/40 cases agree, 0 differ**.

After the crate-level lift (ADR-023) the `.node` artifact and bindings are gone. The same
`cases.jsonl` is replayed by the Rust test `port::tests::recorded_cases_match` inside
`cargo test`; no case was edited.

The compiled app under `dist/` does not import `pixelbot-core` at all; the module is standalone.

## Electron main-process source

There is no TypeScript source for the Electron app. `pxpbot/resources/app` contains only
`dist/`, `node_modules/` and `pixelbot-core/`; there are no `.ts`, `.tsx` or `.map` files outside
`pixelbot-core`. `package.json` points at the compiled `dist/electron/electron.js`. The
main-process port must therefore be read from the compiled `dist/` JS.
