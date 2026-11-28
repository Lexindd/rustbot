//! Port of `dist/bot/PixelQueue.js` (wave e).
//! `queueLoop` is a perpetual async loop; the shim stubs it, so this port
//! reproduces the deterministic queue state and helper results (ADR-033).

#![forbid(unsafe_code)]

mod pinned;

use serde_json::{json, Map, Value};

const UNDEF: &str = "\0__UNDEF__";

fn undef() -> Value {
    json!({ "$undefined": true })
}

fn is_undef(v: &Value) -> bool {
    v.is_null() || v.as_str() == Some(UNDEF)
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn i(v: &Value) -> i64 {
    n(v) as i64
}

fn bigint(value: u64) -> Value {
    json!({ "$bigint": value.to_string() })
}

fn pos_key(x: i64, y: i64) -> u64 {
    ((x as u64) << 32) | (y as u64)
}

fn populate(flags: &Value) -> Value {
    let mut out = flags.as_object().cloned().unwrap_or_default();
    for (key, value) in [
        ("async", json!(true)),
        ("brush", json!(1)),
        ("force", json!(false)),
        ("protect", json!(false)),
        ("side", json!(1)),
        ("wars", json!(false)),
        ("replaceProtection", json!(true)),
    ] {
        if out.get(key).is_none_or(is_undef) {
            out.insert(key.to_string(), value);
        }
    }
    Value::Object(out)
}

#[derive(Clone)]
struct Queued {
    data: Value,
    speed: Option<f64>,
    requeued: bool,
    resolve: bool,
}

fn queued_value(q: &Queued) -> Value {
    json!({
        "data": q.data,
        "speed": q.speed.map_or(Value::Null, |v| json!(v)),
        "requeued": q.requeued,
        "resolve": q.resolve,
    })
}

struct Queue {
    send: Vec<Queued>,
    paused_queue: Vec<Queued>,
    resend: Vec<Queued>,
    index: Vec<u64>,
    paused: bool,
    started: bool,
    prev_place: f64,
    rl_strikes: i64,
    rl_last_hit: f64,
    burst_hits: i64,
    draw_sent: i64,
    protect_sent: i64,
    preclaimed: i64,
    timestamps: Vec<f64>,
    logs: Vec<Value>,
    emits: Vec<Value>,
    bot_rate: f64,
    check_rate: f64,
    suppress: bool,
    max_pixel_wait: f64,
    ratelimited: bool,
    user_speed: f64,
    dedup: bool,
    preclaim: bool,
    protect_armed: bool,
    pixels: std::collections::BTreeMap<String, i64>,
}

impl Queue {
    fn new(spec: &Value) -> Self {
        let mut pixels = std::collections::BTreeMap::new();
        if let Some(map) = spec["pixels"].as_object() {
            for (key, value) in map {
                pixels.insert(key.clone(), i(value));
            }
        }
        Queue {
            send: Vec::new(),
            paused_queue: Vec::new(),
            resend: Vec::new(),
            index: Vec::new(),
            paused: false,
            started: false,
            prev_place: 0.0,
            rl_strikes: 0,
            rl_last_hit: 0.0,
            burst_hits: 0,
            draw_sent: 0,
            protect_sent: 0,
            preclaimed: 0,
            timestamps: Vec::new(),
            logs: Vec::new(),
            emits: Vec::new(),
            bot_rate: spec["rate"].as_f64().unwrap_or(11.0),
            check_rate: -2.0,
            suppress: false,
            max_pixel_wait: spec["maxPixelWait"].as_f64().unwrap_or(100.0),
            ratelimited: spec["ratelimited"].as_bool().unwrap_or(false),
            user_speed: 16.0,
            dedup: true,
            preclaim: true,
            protect_armed: true,
            pixels,
        }
    }

    fn state(&self) -> Value {
        let mut keys: Vec<u64> = self.index.clone();
        keys.sort_unstable_by_key(|v| v.to_string());
        json!({
            "send": self.send.iter().map(queued_value).collect::<Vec<_>>(),
            "paused": self.paused_queue.iter().map(queued_value).collect::<Vec<_>>(),
            "resend": self.resend.iter().map(queued_value).collect::<Vec<_>>(),
            "indexKeys": keys.into_iter().map(bigint).collect::<Vec<_>>(),
            "pausedFlag": self.paused,
            "started": self.started,
            "prevPlaceValue": self.prev_place,
            "counters": {
                "rlStrikes": self.rl_strikes, "rlLastHit": self.rl_last_hit,
                "burstHits": self.burst_hits, "drawSent": self.draw_sent,
                "protectSent": self.protect_sent, "preclaimed": self.preclaimed,
            },
            "timestamps": self.timestamps,
            "bot": {
                "rate": self.bot_rate, "checkRate": self.check_rate,
                "suppress": self.suppress, "maxPixelWait": self.max_pixel_wait,
            },
            "logs": self.logs,
        })
    }

    fn get_pixel(&self, x: i64, y: i64) -> i64 {
        *self.pixels.get(&format!("{x},{y}")).unwrap_or(&-1)
    }

    fn valid_pixel(data: &Value) -> bool {
        let x = i(&data["x"]);
        let y = i(&data["y"]);
        let col = i(&data["col"]);
        if !data["x"].is_i64() || !data["y"].is_i64() || x < 0 || y < 0 || x >= 10000 || y >= 10000
        {
            return false;
        }
        if !data["col"].is_i64() || !(0..=255).contains(&col) {
            return false;
        }
        if data
            .get("brush")
            .is_some_and(|b| !b.is_i64() || !(1..=4).contains(&i(b)))
        {
            return false;
        }
        for key in ["protect", "wars", "force"] {
            if data.get(key).is_some_and(|v| !v.is_boolean()) {
                return false;
            }
        }
        !data
            .get("side")
            .is_some_and(|v| !v.is_i64() || !(0..=1).contains(&i(v)))
    }

    fn add(&mut self, raw: &Value, resolve: bool) {
        let data = raw["data"].clone();
        if !Self::valid_pixel(&data) {
            self.logs.push(json!([
                "warn",
                "~~WARN~~ Invalid pixel data rejected: [object Object]"
            ]));
            return;
        }
        let x = i(&data["x"]);
        let y = i(&data["y"]);
        let key = pos_key(x, y);
        let force = data["force"].as_bool().unwrap_or(false);
        let requeued = raw["_requeued"].as_bool().unwrap_or(false);
        if self.dedup && !force && !requeued {
            if let Some(existing) = self
                .send
                .iter_mut()
                .find(|q| pos_key(i(&q.data["x"]), i(&q.data["y"])) == key)
            {
                if let Value::Object(map) = &mut existing.data {
                    map.insert("col".into(), data["col"].clone());
                    let left = map.get("protect").cloned();
                    let protect = if left.as_ref().and_then(Value::as_bool).unwrap_or(false) {
                        json!(true)
                    } else {
                        match data.get("protect") {
                            Some(v) if !is_undef(v) => v.clone(),
                            _ => undef(),
                        }
                    };
                    map.insert("protect".into(), protect);
                }
                if data["side"].as_i64() == Some(0) {
                    if let Some(idx) = self
                        .send
                        .iter()
                        .position(|q| pos_key(i(&q.data["x"]), i(&q.data["y"])) == key)
                    {
                        if idx > 0 {
                            let item = self.send.remove(idx);
                            self.send.insert(0, item);
                        }
                    }
                }
                return;
            }
            if !self.paused && !self.index.contains(&key) {
                self.index.push(key);
            }
        }
        let q = Queued {
            data,
            speed: raw["speed"].as_f64(),
            requeued,
            resolve,
        };
        let side = i(&q.data["side"]);
        let queue = if self.paused {
            &mut self.paused_queue
        } else {
            &mut self.send
        };
        if side == 0 {
            queue.insert(0, q);
        } else {
            queue.push(q);
        }
        if !self.started && !self.paused {
            self.started = true;
        }
    }

    fn placement_speed(&mut self) -> f64 {
        let next = self.user_speed;
        self.prev_place = next;
        next
    }

    fn rate_penalty(&mut self) -> i64 {
        let now = pinned::now_ms();
        let table = [100i64, 200, 400, 800, 1600, 2500];
        if self.ratelimited {
            if now - self.rl_last_hit > 500.0 {
                self.rl_strikes = (self.rl_strikes + 1).min(6);
                self.rl_last_hit = now;
            }
            return table[(self.rl_strikes - 1) as usize];
        }
        if self.rl_strikes > 0 && now - self.rl_last_hit > 8000.0 {
            self.rl_strikes -= 1;
            self.rl_last_hit = now;
        }
        if self.rl_strikes > 0 {
            self.rl_strikes * 15
        } else {
            0
        }
    }

    fn burst_delay(&mut self) -> i64 {
        let now = pinned::now_ms();
        let mut stale = 0;
        while stale < self.timestamps.len() && now - self.timestamps[stale] > 1000.0 {
            stale += 1;
        }
        if stale > 0 {
            self.timestamps.drain(0..stale);
        }
        let target = 90i64;
        let rate_allowed = if self.bot_rate > 0.0 {
            (1000.0 / self.bot_rate.clamp(10.0, 100.0)).ceil() as i64
        } else {
            (1000.0f64 / 90.0f64).ceil() as i64
        };
        let allowed = target.max(rate_allowed.min(120));
        if self.timestamps.len() as i64 > allowed {
            self.burst_hits += 1;
            (1000.0 - (now - self.timestamps[0]) + 1.0).max(0.0) as i64
        } else {
            0
        }
    }

    fn record_send(&mut self, protect: bool) {
        let now = pinned::now_ms();
        if protect {
            self.protect_sent += 1;
        } else {
            self.draw_sent += 1;
        }
        let mut stale = 0;
        while stale < self.timestamps.len() && now - self.timestamps[stale] > 1000.0 {
            stale += 1;
        }
        if stale > 0 {
            self.timestamps.drain(0..stale);
        }
        self.timestamps.push(now);
    }
}

fn presets() -> Value {
    json!({
        "FASTEST": { "barriers": [0,14,100], "increases": [-12,0,1], "reset": 600, "zeroAfter": 100, "failSafe": 200 },
        "FAST": { "barriers": [0,30,80,100], "increases": [-3,0,1,2], "reset": 800, "zeroAfter": 100, "failSafe": 200 },
        "DEFAULT": { "barriers": [0,50,250,500], "increases": [0,1,2,3], "reset": 1500, "zeroAfter": 0, "failSafe": 100 },
        "SAFE": { "barriers": [0,100,250,500,100], "increases": [0,1,3,4,5], "reset": 3000, "zeroAfter": 0, "failSafe": 100 },
    })
}

async fn run_one(op: &Value, q: &mut Queue) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    match name {
        "presets" => Ok(presets()),
        "add" => {
            q.add(&op["p"], op["p"]["resolve"].as_bool().unwrap_or(false));
            Ok(q.state())
        }
        "read" => Ok(Value::Array(
            q.send
                .iter()
                .map(|p| json!({ "data": p.data, "speed": p.speed }))
                .collect(),
        )),
        "pause" => {
            q.paused = true;
            q.paused_queue = q.send.clone();
            q.send.clear();
            Ok(q.state())
        }
        "start" => {
            q.paused = false;
            let merged = {
                let mut m = q.paused_queue.clone();
                m.extend(q.send.clone());
                m
            };
            q.send.clear();
            q.index.clear();
            for p in merged {
                q.add(
                    &json!({ "data": p.data, "speed": p.speed, "_requeued": p.requeued }),
                    p.resolve,
                );
            }
            q.paused_queue.clear();
            if !q.started {
                q.started = true;
            }
            Ok(q.state())
        }
        "clear" => {
            q.send.clear();
            q.index.clear();
            Ok(q.state())
        }
        "requeue" => {
            let raw = &op["qp"];
            if raw["data"].is_object() {
                let x = i(&raw["data"]["x"]);
                let y = i(&raw["data"]["y"]);
                let key = pos_key(x, y);
                if q.dedup && q.index.contains(&key) {
                    return Ok(q.state());
                }
                if q.dedup {
                    q.index.push(key);
                }
                q.send.insert(
                    0,
                    Queued {
                        data: raw["data"].clone(),
                        speed: raw["speed"].as_f64(),
                        requeued: true,
                        resolve: false,
                    },
                );
            }
            Ok(q.state())
        }
        "configure" => {
            let o = &op["opts"];
            if let Some(v) = o["dedup"].as_bool() {
                q.dedup = v;
            }
            if let Some(v) = o["preclaim"].as_bool() {
                q.preclaim = v;
            }
            Ok(q.state())
        }
        "setLoadData" => {
            Ok(json!({ "preset": op["preset"].as_str().unwrap_or("FAST"), "state": q.state() }))
        }
        "stats" => Ok(json!({
            "queued": q.send.len() as i64,
            "pausedQueued": q.paused_queue.len() as i64,
            "paused": q.paused,
            "pixelsLastSecond": q.timestamps.len() as i64,
            "rateLimitStrikes": q.rl_strikes,
            "ratelimited": q.ratelimited,
            "adaptiveSpeed": 16,
            "serverRate": q.bot_rate,
            "preclaimEnabled": q.preclaim,
            "preclaimed": q.preclaimed,
        })),
        "speed" => {
            q.suppress = op["suppress"].as_bool().unwrap_or(false);
            if let Some(v) = op["value"].as_f64() {
                if q.bot_rate == -1.0 {
                    q.logs.push(json!(["warn", "~~WARN~~ The rate_change packet has not been received yet, so the placement speed cannot be verified for if it works. You likely shouldn't be setting this value right now."]));
                } else if !q.suppress && v < q.bot_rate {
                    q.logs.push(json!(["warn", format!("~~WARN~~ Placement speed under {} (Current rate_change value) may lead to rate limit or even a ban! (Suppress with setPlacementSpeed({}, {}, true); not recommended)", q.bot_rate as i64, v as i64, op["autoFix"].as_bool().unwrap_or(true))]));
                }
                q.user_speed = v;
                q.check_rate = if op["autoFix"].as_bool().unwrap_or(true) {
                    -2.0
                } else {
                    v
                };
                if v > q.max_pixel_wait {
                    q.max_pixel_wait = v;
                }
            }
            let mut speeds = Vec::new();
            for _ in 0..op["times"].as_i64().unwrap_or(2) {
                speeds.push(q.placement_speed());
            }
            Ok(json!({ "speeds": speeds, "state": q.state() }))
        }
        "penalty" => {
            q.ratelimited = op["ratelimited"].as_bool().unwrap_or(false);
            let value = q.rate_penalty();
            Ok(json!({ "value": value, "state": q.state() }))
        }
        "burst" => {
            let value = q.burst_delay();
            Ok(json!({ "value": value, "state": q.state() }))
        }
        "record" => {
            q.record_send(op["protect"].as_bool().unwrap_or(false));
            Ok(q.state())
        }
        "place" => {
            let pixel = populate(&op["pixel"]);
            let x = i(&pixel["x"]);
            let y = i(&pixel["y"]);
            let col = i(&pixel["col"]);
            if x < 0 || y < 0 || x >= 10000 || y >= 10000 {
                q.logs.push(json!([
                    "log",
                    format!("~~WARN~~ Skipping invalid position:  {x} {y}")
                ]));
                return Ok(json!({ "result": Value::Null, "state": q.state(), "emits": q.emits }));
            }
            if !(0..=255).contains(&col) {
                q.logs.push(json!([
                    "log",
                    format!("~~WARN~~ Skipping invalid color:  {col} , at {x} {y}")
                ]));
                return Ok(json!({ "result": Value::Null, "state": q.state(), "emits": q.emits }));
            }
            let at = q.get_pixel(x, y);
            if at == 65535 {
                return Ok(json!({ "result": Value::Null, "state": q.state(), "emits": q.emits }));
            }
            if q.preclaim && q.protect_armed && pixel["protect"].as_bool().unwrap_or(false) {
                q.logs.push(json!(["protect", true, x, y, col]));
                q.preclaimed += 1;
            }
            let result = if q.send.is_empty() && at == col {
                json!({ "pixel": pixel, "oldColor": col })
            } else {
                let speed = q.placement_speed();
                let queued = json!({ "data": pixel, "speed": speed });
                q.add(&queued, false);
                json!({ "pixel": pixel, "oldColor": q.get_pixel(x, y) })
            };
            Ok(json!({ "result": result, "state": q.state(), "emits": q.emits }))
        }
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-pixelqueue`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let spec = ops
        .iter()
        .find(|op| op.get("bot").is_some_and(Value::is_object))
        .map(|op| &op["bot"])
        .unwrap_or(&Value::Null);
    let mut q = Queue::new(spec);
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op, &mut q).await?);
    }
    // `state()` copies the arrays but passes the timestamp array and queued
    // `data` objects by reference; those see later mutations (ADR-033).
    let final_state = q.state();
    fn patch(map: &mut Map<String, Value>, final_state: &Value) {
        let Some(final_map) = final_state.as_object() else {
            return;
        };
        if map.contains_key("timestamps") {
            map.insert("timestamps".into(), final_map["timestamps"].clone());
        }
        for field in ["send", "paused", "resend"] {
            if let (Some(items), Some(final_items)) = (
                map.get_mut(field).and_then(Value::as_array_mut),
                final_map.get(field).and_then(Value::as_array),
            ) {
                for (idx, item) in items.iter_mut().enumerate() {
                    if let Some(data) = item.get("data") {
                        let key = pos_key(i(&data["x"]), i(&data["y"]));
                        let live = final_items
                            .get(idx)
                            .filter(|f| {
                                f.get("data")
                                    .is_some_and(|d| pos_key(i(&d["x"]), i(&d["y"])) == key)
                            })
                            .or_else(|| {
                                final_items.iter().find(|f| {
                                    f.get("data")
                                        .is_some_and(|d| pos_key(i(&d["x"]), i(&d["y"])) == key)
                                })
                            });
                        if let (Some(live), Some(slot)) = (live, item.get_mut("data")) {
                            if let Some(live_data) = live.get("data") {
                                *slot = live_data.clone();
                            }
                        }
                    }
                }
            }
        }
    }
    fn finalize(value: &mut Value, state: &Value) {
        match value {
            Value::Array(items) => {
                for item in items {
                    finalize(item, state);
                }
            }
            Value::Object(map) => {
                if let Some(Value::Object(nested)) = map.get_mut("state") {
                    patch(nested, state);
                    return;
                }
                if map.contains_key("send") {
                    patch(map, state);
                    return;
                }
                for item in map.values_mut() {
                    finalize(item, state);
                }
            }
            _ => {}
        }
    }
    for item in &mut out {
        finalize(item, &final_state);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pos_key_and_bigint_marker() {
        assert_eq!(pos_key(1, 2), 4_294_967_298);
        assert_eq!(bigint(4_294_967_298), json!({ "$bigint": "4294967298" }));
    }
}
