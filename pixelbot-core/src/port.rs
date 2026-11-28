//! Pure Rust port of the original `pixelbot-core` native module.
//!
//! `PixelQueueCore` and `CoreHandle` are the library API. `run_ops` mirrors the
//! `rust/record-harness` characterization shim; it exists only under `#[cfg(test)]`
//! so the 40 recorded cases run against the library without any JS bindings.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[cfg(test)]
use serde_json::{json, Value};

const NOT_INIT: &str = "Core not initialized. Call init_core first.";

static INSTANCE: OnceLock<Arc<RwLock<PixelQueueCore>>> = OnceLock::new();

/// Creates the global singleton, mirroring the original `init_core`.
pub fn init_core(target_pps: u32, max_pps: u32, burst_window_ms: u32) {
    let _ = INSTANCE.set(Arc::new(RwLock::new(PixelQueueCore::new(
        target_pps,
        max_pps,
        burst_window_ms,
    ))));
}

/// Returns the global handle or the original's error.
pub fn get_instance() -> Result<CoreHandle, String> {
    INSTANCE
        .get()
        .cloned()
        .map(|inner| CoreHandle { inner })
        .ok_or_else(|| NOT_INIT.to_string())
}

/// Handle over the shared core instance, mirroring the original `CoreHandle`.
pub struct CoreHandle {
    inner: Arc<RwLock<PixelQueueCore>>,
}

impl CoreHandle {
    fn read(&self) -> RwLockReadGuard<'_, PixelQueueCore> {
        self.inner.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self) -> RwLockWriteGuard<'_, PixelQueueCore> {
        self.inner.write().unwrap_or_else(|e| e.into_inner())
    }

    pub fn pos_key(&self, x: u32, y: u32) -> u64 {
        self.read().pos_key(x, y)
    }

    pub fn dedup_lookup(&self, pos_key: u64) -> i32 {
        self.read().dedup_lookup(pos_key)
    }

    pub fn dedup_insert(&self, pos_key: u64, position: u32) {
        self.write().dedup_insert(pos_key, position);
    }

    pub fn dedup_remove(&self, pos_key: u64) {
        self.write().dedup_remove(pos_key);
    }

    pub fn burst_guard_delay(&self, now: u64, bot_rate: u32) -> u32 {
        self.write().burst_guard_delay(now, bot_rate)
    }

    pub fn record_send(&self, now: u64) -> u32 {
        self.write().record_send(now)
    }

    pub fn skip_ahead_check(&self, x: u32, y: u32, target_color: u8, canvas: &[u8]) -> u8 {
        self.read().skip_ahead_check(x, y, target_color, canvas)
    }

    pub fn queue_index_len(&self) -> u32 {
        self.read().queue_index.len() as u32
    }

    pub fn clear_queue_index(&self) {
        self.write().queue_index.clear();
    }

    pub fn clear_send_timestamps(&self) {
        self.write().send_timestamps.clear();
    }

    pub fn get_burst_guard_hits(&self) -> u32 {
        self.read().burst_guard_hits
    }

    pub fn get_pace_pps(&self) -> u32 {
        self.read().pace_pps
    }

    pub fn get_next_gap(&self) -> Option<f64> {
        self.read().next_gap
    }

    pub fn get_pace_overhead(&self) -> f64 {
        self.read().pace_overhead
    }

    pub fn get_target_pps(&self) -> u32 {
        self.read().target_pps
    }

    pub fn get_max_pps(&self) -> u32 {
        self.read().max_pps
    }

    pub fn get_bot_rate(&self) -> u32 {
        self.read().bot_rate
    }

    pub fn set_bot_rate(&self, rate: u32) {
        self.write().bot_rate = rate.clamp(10, 100);
    }

    pub fn get_min_pps(&self) -> u32 {
        self.read().min_pps
    }

    pub fn set_min_pps(&self, pps: u32) {
        self.write().min_pps = pps.max(1);
    }
}

/// The queue/pacing core state. Only fields the original observes are kept.
pub struct PixelQueueCore {
    send_timestamps: Vec<u64>,
    burst_window_ms: u64,
    target_pps: u32,
    max_pps: u32,
    min_pps: u32,
    bot_rate: u32,
    burst_guard_hits: u32,
    queue_index: HashMap<u64, u32>,
    pace_pps: u32,
    pace_window_ms: u64,
    pace_overhead: f64,
    next_gap: Option<f64>,
}

impl PixelQueueCore {
    pub fn new(target_pps: u32, max_pps: u32, burst_window_ms: u32) -> Self {
        Self {
            send_timestamps: Vec::new(),
            burst_window_ms: burst_window_ms as u64,
            target_pps,
            max_pps,
            min_pps: target_pps,
            bot_rate: 11,
            burst_guard_hits: 0,
            queue_index: HashMap::new(),
            pace_pps: 0,
            pace_window_ms: 1000,
            pace_overhead: 2.5,
            next_gap: None,
        }
    }

    fn pos_key(&self, x: u32, y: u32) -> u64 {
        ((x as u64) << 32) | (y as u64)
    }

    pub fn dedup_lookup(&self, pos_key: u64) -> i32 {
        self.queue_index
            .get(&pos_key)
            .map(|v| *v as i32)
            .unwrap_or(-1)
    }

    pub fn dedup_insert(&mut self, pos_key: u64, position: u32) {
        self.queue_index.insert(pos_key, position);
    }

    pub fn dedup_remove(&mut self, pos_key: u64) {
        self.queue_index.remove(&pos_key);
    }

    /// Drops timestamps older than the burst window.
    fn trim(&mut self, now: u64) {
        let stale = self
            .send_timestamps
            .iter()
            .take_while(|&&ts| now.wrapping_sub(ts) > self.burst_window_ms)
            .count();
        self.send_timestamps.drain(0..stale);
    }

    pub fn burst_guard_delay(&mut self, now: u64, bot_rate: u32) -> u32 {
        self.trim(now);
        let rate_allowed = (1000 / bot_rate.clamp(10, 100) as u64) as u32;
        let allowed = self.target_pps.max(1).max(rate_allowed).min(120);
        if self.send_timestamps.len() >= allowed as usize {
            self.burst_guard_hits += 1;
            return (self
                .burst_window_ms
                .saturating_sub(now.wrapping_sub(self.send_timestamps[0]))
                + 1) as u32;
        }
        0
    }

    pub fn record_send(&mut self, now: u64) -> u32 {
        self.trim(now);
        self.send_timestamps.push(now);
        self.pace_pps = self
            .send_timestamps
            .iter()
            .rev()
            .take_while(|&&ts| now.wrapping_sub(ts) <= self.pace_window_ms)
            .count() as u32;
        self.next_gap = Some(0.0);
        0
    }

    pub fn skip_ahead_check(&self, x: u32, y: u32, target_color: u8, canvas: &[u8]) -> u8 {
        let idx = (y as usize * 3000 + x as usize) * 2;
        if idx + 1 >= canvas.len() {
            return 2;
        }
        let color = u16::from_le_bytes([canvas[idx], canvas[idx + 1]]);
        if color == target_color as u16 {
            1
        } else {
            0
        }
    }
}

/// Replays one operation sequence against a fresh core, mirroring the harness.
/// Test-only: it is not part of the library's public API.
#[cfg(test)]
fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let mut init = [90, 90, 1000];
    let mut enabled = true;
    for op in ops {
        match op.get("op").and_then(Value::as_str) {
            Some("init") => {
                if let Some(args) = op.get("args").and_then(Value::as_array) {
                    init = [
                        u32_of(args.first()),
                        u32_of(args.get(1)),
                        u32_of(args.get(2)),
                    ];
                }
                break;
            }
            Some("noInit") => {
                enabled = false;
                break;
            }
            _ => {}
        }
    }
    let mut core = enabled.then(|| PixelQueueCore::new(init[0], init[1], init[2]));
    Ok(Value::Array(
        ops.iter()
            .map(|op| apply(&mut core, op))
            .collect::<Result<_, _>>()?,
    ))
}

#[cfg(test)]
fn apply(core: &mut Option<PixelQueueCore>, op: &Value) -> Result<Value, String> {
    let name = op.get("op").and_then(Value::as_str).ok_or("invalid op")?;
    let args = op.get("args").and_then(Value::as_array);
    let v = |i: usize| args.and_then(|a| a.get(i));
    if matches!(name, "init" | "noInit") {
        return Ok(Value::Null);
    }
    if name == "getInstance" {
        return Ok(if core.is_some() {
            json!({ "ok": true })
        } else {
            json!({ "error": NOT_INIT })
        });
    }
    let c = core.as_mut().ok_or(NOT_INIT)?;
    Ok(match name {
        "posKey" => c.pos_key(u32_of(v(0)), u32_of(v(1))).to_string().into(),
        "dedupLookup" => c.dedup_lookup(key(v(0))?).into(),
        "dedupInsert" => {
            c.dedup_insert(key(v(0))?, u32_of(v(1)));
            Value::Null
        }
        "dedupRemove" => {
            c.dedup_remove(key(v(0))?);
            Value::Null
        }
        "burstGuardDelay" => c
            .burst_guard_delay(i64_of(v(0)) as u64, u32_of(v(1)))
            .into(),
        "recordSend" => c.record_send(i64_of(v(0)) as u64).into(),
        "skipAheadCheck" => c
            .skip_ahead_check(u32_of(v(0)), u32_of(v(1)), u8_of(v(2))?, &canvas(v(3)))
            .into(),
        "queueIndexLen" => (c.queue_index.len() as u32).into(),
        "clearQueueIndex" => {
            c.queue_index.clear();
            Value::Null
        }
        "clearSendTimestamps" => {
            c.send_timestamps.clear();
            Value::Null
        }
        "getBurstGuardHits" => c.burst_guard_hits.into(),
        "getPacePps" => c.pace_pps.into(),
        "getNextGap" => json!(c.next_gap),
        "getPaceOverhead" => json!(c.pace_overhead),
        "getTargetPps" => c.target_pps.into(),
        "getMaxPps" => c.max_pps.into(),
        "getBotRate" => c.bot_rate.into(),
        "setBotRate" => {
            c.bot_rate = u32_of(v(0)).clamp(10, 100);
            Value::Null
        }
        "getMinPps" => c.min_pps.into(),
        "setMinPps" => {
            c.min_pps = u32_of(v(0)).max(1);
            Value::Null
        }
        other => return Err(format!("unknown op: {other}")),
    })
}

#[cfg(test)]
fn u32_of(value: Option<&Value>) -> u32 {
    value
        .map(|v| {
            if let Some(i) = v.as_i64() {
                i as u32
            } else if let Some(u) = v.as_u64() {
                u as u32
            } else if let Some(f) = v.as_f64() {
                f as i64 as u32
            } else {
                0
            }
        })
        .unwrap_or(0)
}

#[cfg(test)]
fn u8_of(value: Option<&Value>) -> Result<u8, String> {
    match u32_of(value) {
        0..=255 => Ok(u32_of(value) as u8),
        _ => Err("Failed to convert u32 to u8".to_string()),
    }
}

#[cfg(test)]
fn i64_of(value: Option<&Value>) -> i64 {
    value
        .map(|v| {
            if let Some(i) = v.as_i64() {
                i
            } else if let Some(u) = v.as_u64() {
                u.min(i64::MAX as u64) as i64
            } else if let Some(f) = v.as_f64() {
                f as i64
            } else {
                0
            }
        })
        .unwrap_or(0)
}

#[cfg(test)]
fn key(value: Option<&Value>) -> Result<u64, String> {
    let value = value.ok_or_else(|| "invalid position key".to_string())?;
    if let Some(s) = value.as_str() {
        let digits = s.strip_prefix('-').unwrap_or(s);
        return digits
            .parse::<u64>()
            .map_err(|_| "invalid position key".to_string());
    }
    value
        .as_f64()
        .map(|f| f.trunc().abs() as u64)
        .ok_or_else(|| "invalid position key".to_string())
}

#[cfg(test)]
fn canvas(value: Option<&Value>) -> Vec<u8> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|i| i.as_u64().unwrap_or(0) as u8)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pos_key_and_dedup_round_trip() {
        let mut core = PixelQueueCore::new(90, 90, 1000);
        assert_eq!(core.pos_key(0, 0), 0);
        assert_eq!(core.pos_key(1, 2), 4_294_967_298);
        assert_eq!(core.pos_key(u32::MAX, u32::MAX), u64::MAX);
        assert_eq!(core.dedup_lookup(42), -1);
        core.dedup_insert(42, 7);
        assert_eq!(core.dedup_lookup(42), 7);
        core.dedup_remove(42);
        assert_eq!(core.dedup_lookup(42), -1);
    }

    #[test]
    fn skip_ahead_matches_canvas() {
        let core = PixelQueueCore::new(90, 90, 1000);
        assert_eq!(core.skip_ahead_check(0, 0, 5, &[5, 0]), 1);
        assert_eq!(core.skip_ahead_check(0, 0, 5, &[6, 0]), 0);
        assert_eq!(core.skip_ahead_check(0, 0, 5, &[5]), 2);
        assert_eq!(core.skip_ahead_check(1, 0, 5, &[0, 0, 5, 0]), 1);
    }

    #[test]
    fn record_send_sets_first_gap() {
        let mut core = PixelQueueCore::new(90, 90, 1000);
        assert_eq!(core.record_send(1000), 0);
        assert_eq!(core.next_gap, Some(0.0));
        assert_eq!(core.pace_pps, 1);
    }

    #[test]
    fn burst_guard_trips_after_allowed_sends() {
        let mut core = PixelQueueCore::new(90, 90, 1000);
        for i in 0..90 {
            core.record_send(1000 + i * 11);
        }
        assert!(core.burst_guard_delay(1000 + 90 * 11, 90) > 0);
        assert_eq!(core.burst_guard_hits, 1);
    }

    #[test]
    fn run_ops_replays_a_sequence() {
        let out = run_ops(json!([
            { "op": "init", "args": [90, 90, 1000] },
            { "op": "posKey", "args": [3, 4] },
            { "op": "dedupInsert", "args": ["12884901892", 7] },
            { "op": "dedupLookup", "args": ["12884901892"] },
            { "op": "queueIndexLen" }
        ]))
        .expect("run_ops");
        assert_eq!(out, json!([null, "12884901892", null, 7, 1]));
        assert_eq!(
            run_ops(json!({ "not": "an array" })),
            Err("ops must be an array".into())
        );
    }

    /// The 40 cases recorded from the original native module through
    /// `rust/record-harness/index.js`. No case file is edited; this reads it as-is.
    #[test]
    fn recorded_cases_match() {
        const CASES: &str = include_str!("../cases.jsonl");
        let mut failures = Vec::new();
        let mut count = 0usize;
        for (line_no, line) in CASES.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            count += 1;
            let case: Value =
                serde_json::from_str(line).unwrap_or_else(|e| panic!("case {}: {e}", line_no + 1));
            let ops = case["args"][0].clone();
            match run_ops(ops) {
                Ok(actual) => match case.get("ok") {
                    Some(expected) if values_equal(expected, &actual) => {}
                    Some(expected) => failures.push(format!(
                        "case {}: expected {expected}, got {actual}",
                        line_no + 1
                    )),
                    None => failures.push(format!("case {}: expected an error", line_no + 1)),
                },
                Err(err) => match case.get("error") {
                    Some(_) => {}
                    None => failures.push(format!("case {}: unexpected error: {err}", line_no + 1)),
                },
            }
        }
        assert_eq!(count, 40, "recorded case count changed");
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// ADR-005: integers match exactly, floats within 1e-9 relative / absolute below 1.
    /// `rust-anything diff` also treats `0` and `0.0` as equal; do the same here.
    fn values_equal(expected: &Value, actual: &Value) -> bool {
        match (expected, actual) {
            (Value::Array(a), Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| values_equal(x, y))
            }
            (Value::Object(a), Value::Object(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(k, v)| b.get(k).is_some_and(|w| values_equal(v, w)))
            }
            (Value::Number(_), Value::Number(_)) => {
                expected == actual
                    || match (expected.as_f64(), actual.as_f64()) {
                        (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * b.abs().max(1.0),
                        _ => false,
                    }
            }
            _ => expected == actual,
        }
    }
}
