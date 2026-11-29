//! Port of `dist/bot/PixelQueue.js` (wave e, full timing engine).
//!
//! Clock/scheduling and bot/network sit behind traits so the same engine can
//! run against `VirtualRuntime` (recorded cases) and, later, a real-time
//! runtime. The real implementation is intentionally deferred (ADR-034).

#![forbid(unsafe_code)]

mod pinned;

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, VecDeque};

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

fn bigint(value: u128) -> Value {
    json!(value.to_string())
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

// ---- clock / scheduler traits ------------------------------------------------

/// Virtual or real clock. `now_ns` is monotonic and matches JS `hrtime.bigint()`.
pub trait Clock {
    fn now_ms(&self) -> f64;
    fn now_ns(&self) -> i128;
    fn advance_ms(&mut self, ms: f64);
}

/// Events the queue loop can schedule. A real runtime would deliver these on
/// tokio/std timers; the virtual one delivers them in deterministic order.
#[derive(Clone, Debug)]
pub enum Event {
    QueueLoop {
        start: bool,
    },
    Through,
    Send {
        qp: Queued,
    },
    Resolve {
        old: Value,
        qp: Queued,
    },
    AddQueued {
        qp: Queued,
    },
    VerifyRetry {
        qp: Queued,
    },
    NullRetry {
        qp: Queued,
        retry: i64,
    },
    Finish,
    LagResume,
    Noop,
    Accurate {
        call: Box<Event>,
        mode: &'static str,
    },
}

/// Scheduler used by the queue engine. `VirtualRuntime` implements it for
/// recording/tests; the production implementation is deferred (ADR-034).
pub trait Runtime: Clock + Send {
    fn push(&mut self, at_ns: i128, event: Event);
    fn push_immediate(&mut self, event: Event);
    fn pop(&mut self) -> Option<Event>;
    fn fired(&self) -> i64;
}

pub struct VirtualRuntime {
    now_ns: i128,
    seq: u64,
    timers: BTreeMap<(i128, u64), Event>,
    immediates: VecDeque<(u64, Event)>,
    fired: i64,
}

impl VirtualRuntime {
    pub fn new(now_ms: f64) -> Self {
        VirtualRuntime {
            now_ns: (now_ms * 1_000_000.0) as i128,
            seq: 0,
            timers: BTreeMap::new(),
            immediates: VecDeque::new(),
            fired: 0,
        }
    }
}

impl Clock for VirtualRuntime {
    fn now_ms(&self) -> f64 {
        self.now_ns as f64 / 1_000_000.0
    }
    fn now_ns(&self) -> i128 {
        self.now_ns
    }
    fn advance_ms(&mut self, ms: f64) {
        self.now_ns += (ms * 1_000_000.0) as i128;
    }
}

impl Runtime for VirtualRuntime {
    fn push(&mut self, at_ns: i128, event: Event) {
        self.seq += 1;
        self.timers
            .insert((at_ns.max(self.now_ns), self.seq), event);
    }
    fn push_immediate(&mut self, event: Event) {
        self.seq += 1;
        self.immediates.push_back((self.seq, event));
    }
    fn pop(&mut self) -> Option<Event> {
        if let Some((_, event)) = self.immediates.pop_front() {
            self.fired += 1;
            return Some(event);
        }
        let key = *self.timers.keys().next()?;
        let (at, _) = key;
        self.now_ns = self.now_ns.max(at);
        self.fired += 1;
        self.timers.remove(&key)
    }
    fn fired(&self) -> i64 {
        self.fired
    }
}

// ---- bot / connection traits -------------------------------------------------

/// Case-data implementation of the bot, used by both record and diff. The
/// network unit (g) will implement the same traits against a real connection.
pub trait BotPort: Send {
    fn pixel_at(&self, x: i64, y: i64) -> Value;
    fn valid_position(&self, x: i64, y: i64) -> bool;
    fn valid_color(&self, col: i64) -> bool;
    fn connected(&self) -> bool;
    fn war_occurring(&self) -> bool;
    fn in_war_zone(&self, x: i64, y: i64) -> bool;
    fn update_protection(&mut self, protect: bool, x: i64, y: i64, col: i64);
    fn stats(&mut self) -> &mut Value;
    fn emit(&mut self, packet: &str, data: Value) -> Result<Value, String>;
    fn log(&mut self, kind: &str, text: String);
    fn connection(&mut self) -> &mut dyn ConnectionPort;
}

pub trait ConnectionPort: Send {
    fn verify(&mut self) -> Result<(), String>;
    fn time_pixel(&mut self, x: i64, y: i64);
    fn time_since_confirm(&self) -> f64;
}

struct CaseConnection {
    verify_ok: bool,
    log: Vec<Value>,
    time_since_confirm: f64,
}

impl ConnectionPort for CaseConnection {
    fn verify(&mut self) -> Result<(), String> {
        self.log.push(json!(["verify"]));
        if self.verify_ok {
            Ok(())
        } else {
            Err("verify failed".into())
        }
    }
    fn time_pixel(&mut self, x: i64, y: i64) {
        self.log.push(json!(["timePixel", x, y]));
    }
    fn time_since_confirm(&self) -> f64 {
        self.time_since_confirm
    }
}

struct CaseBot {
    rate: f64,
    check_rate: f64,
    suppress: bool,
    max_pixel_wait: f64,
    ratelimited: bool,
    connected: bool,
    pixels: BTreeMap<String, i64>,
    null_pixels: bool,
    war: bool,
    war_zones: Vec<String>,
    stats: Value,
    logs: Vec<Value>,
    emits: Vec<Value>,
    emit_error: Option<String>,
    conn: CaseConnection,
}

impl CaseBot {
    fn new(spec: &Value) -> Self {
        let mut pixels = BTreeMap::new();
        if let Some(map) = spec["pixels"].as_object() {
            for (key, value) in map {
                pixels.insert(key.clone(), i(value));
            }
        }
        let war_zones = spec["warZones"]
            .as_object()
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        CaseBot {
            rate: spec["rate"].as_f64().unwrap_or(11.0),
            check_rate: -2.0,
            suppress: false,
            max_pixel_wait: spec["maxPixelWait"].as_f64().unwrap_or(100.0),
            ratelimited: spec["ratelimited"].as_bool().unwrap_or(false),
            connected: spec["connected"] != json!(false),
            null_pixels: spec["nullPixels"].as_bool().unwrap_or(false),
            war: spec["war"].as_bool().unwrap_or(false),
            war_zones,
            pixels,
            stats: default_stats(),
            logs: Vec::new(),
            emits: Vec::new(),
            emit_error: spec["emitError"].as_str().map(str::to_string),
            conn: CaseConnection {
                verify_ok: spec["verifyOk"] != json!(false),
                log: Vec::new(),
                time_since_confirm: spec["timeSinceConfirm"].as_f64().unwrap_or(0.0),
            },
        }
    }
}

fn s_or(v: &Value, default: &str) -> String {
    v.as_str().unwrap_or(default).to_string()
}

fn default_stats() -> Value {
    json!({
        "pixels": {
            "placing": { "placed": 0, "attempted": 0, "failed": 0, "first_time": -1,
                "per_second": -1, "continuous_per_second": -1, "last_pos": [-1, -1], "ping": -1 },
            "protection": { "protected": 0, "repaired": 0, "last_repair": -1 },
            "colors": {}
        },
        "images": { "drawing": 0, "finished": 0 },
        "text": { "drawing": 0, "finished": 0 },
        "animations": { "playing": 0, "finished": 0 },
        "lines": { "drawing": 0, "finished": 0 },
        "session": { "time": -1, "errors": 0, "beginTime": -1 },
        "socket": { "sent": -0, "received": 0 }
    })
}

impl CaseBot {
    fn apply_spec(&mut self, spec: &Value) {
        if let Some(v) = spec["connected"].as_bool() {
            self.connected = v;
        }
        if let Some(v) = spec["ratelimited"].as_bool() {
            self.ratelimited = v;
        }
        if let Some(v) = spec["nullPixels"].as_bool() {
            self.null_pixels = v;
        }
        if let Some(v) = spec["war"].as_bool() {
            self.war = v;
        }
        if let Some(v) = spec["verifyOk"].as_bool() {
            self.conn.verify_ok = v;
        }
        if let Some(v) = spec["emitError"].as_str() {
            self.emit_error = Some(v.to_string());
        }
        if let Some(v) = spec["timeSinceConfirm"].as_f64() {
            self.conn.time_since_confirm = v;
        }
        if let Some(map) = spec["pixels"].as_object() {
            for (key, value) in map {
                self.pixels.insert(key.clone(), i(value));
            }
        }
        if let Some(map) = spec["warZones"].as_object() {
            self.war_zones = map.keys().cloned().collect();
        }
    }
}

impl BotPort for CaseBot {
    fn pixel_at(&self, x: i64, y: i64) -> Value {
        let key = format!("{x},{y}");
        if self.null_pixels && !self.pixels.contains_key(&key) {
            return Value::Null;
        }
        json!(self.pixels.get(&key).copied().unwrap_or(-1))
    }
    fn valid_position(&self, x: i64, y: i64) -> bool {
        (0..10000).contains(&x) && (0..10000).contains(&y)
    }
    fn valid_color(&self, col: i64) -> bool {
        col == 65535 || (0..=63).contains(&col)
    }
    fn connected(&self) -> bool {
        self.connected
    }
    fn war_occurring(&self) -> bool {
        self.war
    }
    fn in_war_zone(&self, x: i64, y: i64) -> bool {
        self.war && self.war_zones.iter().any(|z| z == &format!("{x},{y}"))
    }
    fn update_protection(&mut self, protect: bool, x: i64, y: i64, col: i64) {
        self.logs.push(json!(["protect", protect, x, y, col]));
    }
    fn stats(&mut self) -> &mut Value {
        &mut self.stats
    }
    fn emit(&mut self, packet: &str, data: Value) -> Result<Value, String> {
        self.emits.push(json!([packet, data]));
        match &self.emit_error {
            Some(err) => Err(err.clone()),
            None => Ok(json!({ "ok": true })),
        }
    }
    fn log(&mut self, kind: &str, text: String) {
        self.logs.push(json!([kind, text]));
    }
    fn connection(&mut self) -> &mut dyn ConnectionPort {
        &mut self.conn
    }
}

// ---- queue state -------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Queued {
    pub data: Value,
    pub speed: Option<f64>,
    pub requeued: bool,
    pub resolve: bool,
    pub null_retry: i64,
}

impl Queued {
    fn from_value(v: &Value) -> Self {
        Queued {
            data: v["data"].clone(),
            speed: v["speed"].as_f64(),
            requeued: v["_requeued"].as_bool().unwrap_or(false),
            resolve: v["resolve"].as_bool().unwrap_or(false),
            null_retry: i(&v["_nullRetry"]),
        }
    }
    fn value(&self) -> Value {
        let mut out = Map::new();
        out.insert("data".into(), self.data.clone());
        out.insert("speed".into(), self.speed.map_or(Value::Null, |v| json!(v)));
        out.insert("_requeued".into(), json!(self.requeued));
        out.insert("resolve".into(), json!(self.resolve));
        out.insert("_nullRetry".into(), json!(self.null_retry));
        Value::Object(out)
    }
    fn public(&self) -> Value {
        json!({
            "data": self.data,
            "speed": self.speed.map_or(Value::Null, |v| json!(v)),
            "requeued": self.requeued,
            "resolve": self.resolve,
        })
    }
}

struct Queue {
    rt: Box<dyn Runtime + Send>,
    bot: CaseBot,
    send: Vec<Queued>,
    paused_queue: Vec<Queued>,
    resend: Vec<Queued>,
    after_war: Vec<Value>,
    index: Vec<u64>,
    paused: bool,
    started: bool,
    processing: bool,
    prev_place: f64,
    user_speed: f64,
    rl_strikes: i64,
    rl_last_hit: f64,
    burst_hits: i64,
    draw_sent: i64,
    protect_sent: i64,
    preclaimed: i64,
    timestamps: Vec<f64>,
    /// Live `data` objects whose fields JS mutates after a snapshot was taken.
    data_mutations: BTreeMap<u64, Value>,
    /// Effects that run after the current harness snapshot (microtask boundary).
    deferred_record: Vec<bool>,
    finish_resolves: i64,
    emit_error: Option<String>,
    resolves: Vec<Value>,
    last_queue_time: f64,
    last_verification: f64,
    queue_off: f64,
    queue_off_time: f64,
    cont_off: f64,
    last_lag: f64,
    lag_count: i64,
    last_pixel: f64,
    last_protect_at: f64,
    special_info: Value,
    slowest_ns: Option<i128>,
    accurate_mode: &'static str,
    dedup: bool,
    preclaim: bool,
    protect_armed: bool,
    last_was_protect: bool,
}

impl Queue {
    fn new(spec: &Value, now_ms: f64) -> Self {
        let now = now_ms;
        Queue {
            rt: Box::new(VirtualRuntime::new(now)),
            bot: CaseBot::new(spec),
            send: Vec::new(),
            paused_queue: Vec::new(),
            resend: Vec::new(),
            after_war: Vec::new(),
            index: Vec::new(),
            paused: false,
            started: false,
            processing: false,
            prev_place: 0.0,
            user_speed: 16.0,
            rl_strikes: 0,
            rl_last_hit: 0.0,
            burst_hits: 0,
            draw_sent: 0,
            protect_sent: 0,
            preclaimed: 0,
            timestamps: Vec::new(),
            data_mutations: BTreeMap::new(),
            deferred_record: Vec::new(),
            finish_resolves: 0,
            emit_error: None,
            resolves: Vec::new(),
            last_queue_time: now,
            last_verification: now,
            queue_off: 0.0,
            queue_off_time: now,
            cont_off: 0.0,
            last_lag: 0.0,
            lag_count: 1,
            last_pixel: now,
            last_protect_at: 0.0,
            special_info: Value::Null,
            slowest_ns: None,
            accurate_mode: "immediate",
            dedup: true,
            preclaim: true,
            protect_armed: true,
            last_was_protect: false,
        }
    }

    fn key_of(q: &Queued) -> u64 {
        pos_key(i(&q.data["x"]), i(&q.data["y"]))
    }

    fn state(&self) -> Value {
        let mut keys = self.index.clone();
        keys.sort_unstable();
        json!({
            "send": self.send.iter().map(Queued::public).collect::<Vec<_>>(),
            "paused": self.paused_queue.iter().map(Queued::public).collect::<Vec<_>>(),
            "resend": self.resend.iter().map(Queued::public).collect::<Vec<_>>(),
            "afterWar": self.after_war,
            "indexKeys": keys.into_iter().map(|v| bigint(v as u128)).collect::<Vec<_>>(),
            "pausedFlag": self.paused,
            "started": self.started,
            "processing": self.processing,
            "lastQueueTime": self.last_queue_time,
            "lastVerification": self.last_verification,
            "queueOff": self.queue_off,
            "contOff": self.cont_off,
            "lastLag": self.last_lag,
            "lagCount": self.lag_count,
            "lastPixel": self.last_pixel,
            "lastProtectAt": self.last_protect_at,
            "rlStrikes": self.rl_strikes,
            "rlLastHit": self.rl_last_hit,
            "burstHits": self.burst_hits,
            "drawSent": self.draw_sent,
            "protectSent": self.protect_sent,
            "preclaimed": self.preclaimed,
            "benchmark": self.slowest_ns.map(|v| json!(v as f64)),
            "timestamps": self.timestamps,
            "bot": {
                "rate": self.bot.rate, "checkRate": self.bot.check_rate,
                "suppress": self.bot.suppress, "maxPixelWait": self.bot.max_pixel_wait,
                "connected": self.bot.connected(), "special": self.special_info,
            },
            "stats": self.bot.stats,
            "logs": self.bot.logs,
            "emits": self.bot.emits,
            "connection": self.bot.conn.log.clone(),
            "fired": self.rt.fired(),
        })
    }

    fn valid_pixel(data: &Value) -> bool {
        let x = i(&data["x"]);
        let y = i(&data["y"]);
        let col = i(&data["col"]);
        if !data["x"].is_i64()
            || !data["y"].is_i64()
            || !(0..10000).contains(&x)
            || !(0..10000).contains(&y)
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
            self.bot.log(
                "warn",
                "~~WARN~~ Invalid pixel data rejected: [object Object]".into(),
            );
            return;
        }
        let x = i(&data["x"]);
        let y = i(&data["y"]);
        let key = pos_key(x, y);
        let force = data["force"].as_bool().unwrap_or(false);
        let requeued = raw["_requeued"].as_bool().unwrap_or(false);
        if self.dedup && !force && !requeued {
            if let Some(existing) = self.send.iter_mut().find(|q| Self::key_of(q) == key) {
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
                let key = Self::key_of(existing);
                let final_data = existing.data.clone();
                self.data_mutations.insert(key, final_data);
                if data["side"].as_i64() == Some(0) {
                    if let Some(idx) = self.send.iter().position(|q| Self::key_of(q) == key) {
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
            null_retry: i(&raw["_nullRetry"]),
        };
        let side = i(&q.data["side"]);
        let target = if self.paused {
            &mut self.paused_queue
        } else {
            &mut self.send
        };
        if side == 0 {
            target.insert(0, q);
        } else {
            target.push(q);
        }
        if !self.started && !self.paused {
            self.started = true;
        }
    }

    fn unindex(&mut self, q: &Queued) {
        if !self.dedup {
            return;
        }
        let key = Self::key_of(q);
        if self.index.last() == Some(&key) || self.index.contains(&key) {
            self.index.retain(|k| *k != key);
        }
    }

    fn placement_speed(&mut self) -> f64 {
        let next = self.user_speed();
        self.prev_place = next;
        next
    }

    fn user_speed(&self) -> f64 {
        self.user_speed
    }

    fn rate_penalty(&mut self) -> i64 {
        let now = self.rt.now_ms().floor();
        let table = [100i64, 200, 400, 800, 1600, 2500];
        if self.bot.ratelimited {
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
        let now = self.rt.now_ms().floor();
        let mut stale = 0;
        while stale < self.timestamps.len() && now - self.timestamps[stale] > 1000.0 {
            stale += 1;
        }
        if stale > 0 {
            self.timestamps.drain(0..stale);
        }
        let target = 90i64;
        let rate_allowed = if self.bot.rate > 0.0 {
            (1000.0 / self.bot.rate.clamp(10.0, 100.0)).ceil() as i64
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
        let now = self.rt.now_ms().floor();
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

    fn apply_speed(&mut self, qp: &mut Queued) -> f64 {
        let mut speed = 1000.0 / 90.0;
        speed += self.burst_delay() as f64;
        if self.bot.ratelimited {
            speed = speed.max(250.0);
        }
        if !self.special_info.is_null() {
            let amount = n(&self.special_info["amount"]).clamp(-5000.0, 5000.0);
            let time = n(&self.special_info["time"]);
            let start = n(&self.special_info["start"]);
            let elapsed = self.rt.now_ms().floor() - start;
            if elapsed < time {
                if amount < 0.0 {
                    let retry = qp.clone();
                    self.rt.push(
                        self.rt.now_ns() + (time * 1_000_000.0) as i128,
                        Event::AddQueued { qp: retry },
                    );
                    return f64::INFINITY;
                }
                speed += amount;
            } else {
                self.special_info = Value::Null;
            }
        }
        qp.speed = Some(speed.max(0.0));
        qp.speed.unwrap_or(0.0)
    }

    fn resolve_pixel(&mut self, old: Value, qp: Queued) {
        self.unindex(&qp);
        if qp.resolve {
            self.resolves
                .push(json!({ "pixel": qp.data, "oldColor": old }));
        }
        self.rt.push_immediate(Event::Through);
    }

    fn queue_loop(&mut self, start: bool) {
        if !self.send.is_empty() {
            self.last_queue_time = self.rt.now_ms().floor();
            self.through_pixels();
            return;
        }
        if self.finish_resolves > 0
            && self.send.is_empty()
            && self.paused_queue.is_empty()
            && self.resend.is_empty()
            && self.after_war.is_empty()
        {
            // The promise resolves on a microtask; the harness snapshots it
            // before that microtask runs, so nothing is recorded here yet.
            self.finish_resolves = 0;
        }
        if start {
            self.queue_off_time = self.rt.now_ms().floor();
        }
        self.queue_off = self.rt.now_ms().floor() - self.queue_off_time;
        let at = self.rt.now_ns() + 1_000_000;
        self.rt.push(at, Event::QueueLoop { start: false });
    }

    fn through_pixels(&mut self) {
        if self.processing {
            return;
        }
        self.processing = true;
        let now = self.rt.now_ms().floor();
        if self.send.is_empty() {
            self.last_verification = now;
            self.processing = false;
            return;
        }
        if now - self.last_queue_time > 400.0
            && now - self.bot.connection().time_since_confirm() > 1000.0
        {
            self.bot.log("log", "~~PIXELPLACE LAGGING~~".into());
            if now - self.last_lag < self.lag_count as f64 * 2000.0 + 2000.0 {
                self.lag_count += 1;
            } else {
                self.lag_count = (self.lag_count - 1).max(0);
            }
            let delay = self.lag_count as f64 * 2000.0;
            self.rt.push(
                self.rt.now_ns() + (delay * 1_000_000.0) as i128,
                Event::LagResume,
            );
            self.last_lag = now;
            self.processing = false;
            return;
        }
        let mut skip = 0usize;
        while skip < 24 && skip < self.send.len() {
            let at = self
                .bot
                .pixel_at(i(&self.send[skip].data["x"]), i(&self.send[skip].data["y"]));
            let force = self.send[skip].data["force"].as_bool().unwrap_or(false);
            if !(!force && at == self.send[skip].data["col"]) {
                break;
            }
            skip += 1;
        }
        if skip > 0 {
            for _ in 0..skip {
                let qp = self.send.remove(0);
                self.unindex(&qp);
                if qp.resolve {
                    self.resolves.push(json!({ "pixel": qp.data, "oldColor": self.bot.pixel_at(i(&qp.data["x"]), i(&qp.data["y"])) }));
                }
            }
            if self.send.is_empty() {
                self.last_verification = self.rt.now_ms().floor();
                self.processing = false;
                return;
            }
        }
        let mut old = Value::Null;
        let mut qp: Option<Queued> = None;
        loop {
            if let Some(previous) = qp.take() {
                self.unindex(&previous);
                if previous.resolve {
                    self.resolves
                        .push(json!({ "pixel": previous.data, "oldColor": old }));
                }
            }
            let Some(next) = self.send.first().cloned() else {
                break;
            };
            self.send.remove(0);
            old = self.bot.pixel_at(i(&next.data["x"]), i(&next.data["y"]));
            let force = next.data["force"].as_bool().unwrap_or(false);
            if (force || old != next.data["col"]) || self.send.is_empty() {
                qp = Some(next);
                break;
            }
            qp = Some(next);
        }
        let Some(mut queued) = qp else {
            self.last_verification = self.rt.now_ms().floor();
            self.processing = false;
            return;
        };
        let x = i(&queued.data["x"]);
        let y = i(&queued.data["y"]);
        let protect = queued.data["protect"].as_bool().unwrap_or(false);
        let wars = queued.data["wars"].as_bool().unwrap_or(false);
        self.last_was_protect = protect;
        let skipped_war = !wars && self.bot.war_occurring() && self.bot.in_war_zone(x, y);
        if skipped_war {
            if protect {
                if let Some(entry) = self
                    .after_war
                    .iter_mut()
                    .find(|p| i(&p["x"]) == x && i(&p["y"]) == y)
                {
                    entry["col"] = queued.data["col"].clone();
                } else {
                    self.after_war.push(queued.data.clone());
                }
            }
            self.resolve_pixel(old, queued);
            self.processing = false;
            return;
        }
        let speed = self.apply_speed(&mut queued);
        if speed.is_infinite() {
            self.processing = false;
            return;
        }
        self.cont_off += self.queue_off;
        self.queue_off = 0.0;
        self.accurate_timeout(
            Event::Send { qp: queued },
            self.bot.max_pixel_wait.min(speed).max(0.0),
        );
    }

    fn accurate_timeout(&mut self, call: Event, time: f64) {
        if !time.is_finite() || time < 0.0 {
            self.bot.log("error", format!("~~WARN~~ Invalid sleep time ({time}), clamped to 0. Check custom speed functions."));
        }
        if time <= 0.0 {
            self.dispatch(call);
            return;
        }
        let target = self.rt.now_ns() + (time * 1_000_000.0) as i128;
        let mode = if target - self.rt.now_ns() > 500_000 {
            "timeout"
        } else {
            "immediate"
        };
        self.accurate_mode = mode;
        // The shim pins the hrtime benchmark and advances the virtual clock
        // by the requested delay before calling back (ADR-034).
        self.rt.advance_ms(time);
        self.rt.push(
            self.rt.now_ns(),
            Event::Accurate {
                call: Box::new(call),
                mode,
            },
        );
    }

    fn benchmark_timeout(&mut self) {
        // The shim pins the CPU-dependent hrtime benchmark to 1 ms.
        if self.slowest_ns.is_none() {
            self.slowest_ns = Some(1_000_000);
        }
    }

    /// `finish` is false when the call comes from a virtual timer: the JS
    /// counterpart suspends at `await resolvePixel` and only continues on a
    /// microtask, which the harness snapshots before it runs.
    fn send_pixel(&mut self, qp: Queued, finish: bool) {
        let mut qp = qp;
        if !self.bot.connected() {
            match self.bot.connection().verify() {
                Ok(()) => {
                    self.last_verification = self.rt.now_ms().floor();
                    self.rt.push_immediate(Event::AddQueued { qp });
                }
                Err(_) => {
                    let at = self.rt.now_ns() + 2_000_000_000;
                    self.rt.push(at, Event::VerifyRetry { qp });
                }
            }
            return;
        }
        let front = self.send.first().cloned();
        if !qp.data["protect"].as_bool().unwrap_or(false) {
            if let Some(repair) = front.filter(|q| q.data["protect"].as_bool().unwrap_or(false)) {
                self.send.remove(0);
                self.unindex(&repair);
                let mut draw = qp.clone();
                draw.speed = Some(0.0);
                draw.requeued = true;
                self.add(&draw.value(), draw.resolve);
                qp = repair;
            }
        }
        let x = i(&qp.data["x"]);
        let y = i(&qp.data["y"]);
        let col = i(&qp.data["col"]);
        let old = self.bot.pixel_at(x, y);
        if old.is_null() {
            self.resolve_pixel(old, qp.clone());
            let retry = qp.null_retry + 1;
            if retry > 5 {
                self.bot.log(
                    "warn",
                    format!("~~WARN~~ Null pixel max retries reached, dropping: {x} {y}"),
                );
                return;
            }
            let delay = (100 * retry).min(2000) as f64;
            qp.null_retry = retry;
            qp.speed = Some(delay);
            qp.resolve = false;
            qp.requeued = true;
            let at = self.rt.now_ns() + (delay * 1_000_000.0) as i128;
            self.rt.push(at, Event::AddQueued { qp });
            return;
        }
        let force = qp.data["force"].as_bool().unwrap_or(false);
        let wars = qp.data["wars"].as_bool().unwrap_or(false);
        let skipped = (!force && old == json!(col))
            || old == json!(65535)
            || (!wars && self.bot.war_occurring() && self.bot.in_war_zone(x, y));
        self.resolve_pixel(old, qp.clone());
        if skipped {
            return;
        }
        let brush = qp.data["brush"].as_i64().unwrap_or(1);
        qp.data["brush"] = json!(brush);
        let key = Self::key_of(&qp);
        self.data_mutations.insert(key, qp.data.clone());
        if !finish {
            self.deferred_record.push(self.last_was_protect);
            return;
        }
        self.bot.connection().time_pixel(x, y);
        let protect = qp.data["protect"].as_bool().unwrap_or(false);
        self.bot
            .update_protection(protect && self.protect_armed, x, y, col);
        self.record_send(self.last_was_protect);
        let packet_col = if col == 65535 { -100 } else { col };
        if let Err(err) = self.bot.emit("p", json!([x, y, packet_col, brush])) {
            self.emit_error = Some(err);
        }
        let now = self.rt.now_ms().floor();
        self.last_pixel = now;
        let stats = self.bot.stats();
        stats["pixels"]["placing"]["attempted"] =
            json!(n(&stats["pixels"]["placing"]["attempted"]) + 1.0);
        stats["pixels"]["placing"]["last_pos"] = json!([x, y]);
        let key = col.to_string();
        stats["pixels"]["colors"][&key] = json!(n(&stats["pixels"]["colors"][&key]) + 1.0);
        if n(&stats["pixels"]["placing"]["first_time"]) == -1.0 {
            stats["pixels"]["placing"]["first_time"] = json!(now);
        }
        if protect {
            self.last_protect_at = now;
            stats["pixels"]["protection"]["repaired"] =
                json!(n(&stats["pixels"]["protection"]["repaired"]) + 1.0);
            stats["pixels"]["protection"]["last_repair"] = json!(now);
        }
    }

    fn sort_queue(&mut self) {
        if self.send.is_empty() {
            return;
        }
        let mut min_x = i64::MAX;
        let mut min_y = i64::MAX;
        let mut max_x = i64::MIN;
        let mut max_y = i64::MIN;
        for q in &self.send {
            let (x, y) = (i(&q.data["x"]), i(&q.data["y"]));
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        let mut seen = Vec::new();
        let mut sorted = Vec::new();
        for x in 0..width {
            for y in 0..height {
                let (px, py) = (min_x + x, min_y + y);
                let key = pos_key(px, py);
                if seen.contains(&key) {
                    continue;
                }
                if let Some(qp) = self
                    .send
                    .iter()
                    .find(|q| i(&q.data["x"]) == px && i(&q.data["y"]) == py)
                {
                    seen.push(key);
                    sorted.push(qp.clone());
                }
            }
        }
        if sorted.len() < self.send.len() {
            for qp in &self.send {
                let key = Self::key_of(qp);
                if !seen.contains(&key) {
                    seen.push(key);
                    sorted.push(qp.clone());
                }
            }
        }
        self.send = sorted;
    }

    fn dispatch(&mut self, event: Event) {
        match event {
            // The loop reschedules itself from inside queueLoop; the timer
            // callback just invokes that method, which the shim steps explicitly.
            Event::QueueLoop { .. } => {}
            Event::Through => self.through_pixels(),
            Event::Send { qp } => self.send_pixel(qp, false),
            Event::Noop => {}
            Event::Resolve { old, qp } => self.resolve_pixel(old, qp),
            Event::AddQueued { qp } => self.add(&qp.value(), qp.resolve),
            Event::VerifyRetry { qp } => {
                self.last_verification = self.rt.now_ms().floor();
                self.add(&qp.value(), qp.resolve);
            }
            Event::LagResume => self.last_verification = self.rt.now_ms().floor(),
            Event::NullRetry { .. } => {}
            Event::Finish => self.finish_resolves = 0,
            Event::Accurate { call, .. } => self.dispatch(*call),
        }
    }

    fn flush_deferred(&mut self) {
        for protect in std::mem::take(&mut self.deferred_record) {
            self.record_send(protect);
        }
    }

    fn run_steps(&mut self, limit: usize) -> usize {
        let mut count = 0;
        while count < limit {
            let Some(event) = self.rt.pop() else { break };
            self.dispatch(event);
            count += 1;
        }
        count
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
        "bot" => {
            if let Some(spec) = op.get("bot") {
                q.bot.apply_spec(spec);
                if !spec["specialQueueInfo"].is_null() {
                    q.special_info = spec["specialQueueInfo"].clone();
                }
            }
            Ok(q.state())
        }
        "presets" => Ok(presets()),
        "add" => {
            q.add(&op["p"], false);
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
                q.add(&json!({ "data": p.data, "speed": p.speed }), p.resolve);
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
                let key = pos_key(i(&raw["data"]["x"]), i(&raw["data"]["y"]));
                if q.dedup && q.index.contains(&key) {
                    return Ok(q.state());
                }
                if q.dedup {
                    q.index.push(key);
                }
                let mut qp = Queued::from_value(raw);
                qp.requeued = true;
                q.send.insert(0, qp);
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
        "setLoadData" => Ok(json!({ "preset": s_or(&op["preset"], "FAST"), "state": q.state() })),
        "stats" => Ok(json!({
            "queued": q.send.len() as i64, "pausedQueued": q.paused_queue.len() as i64,
            "paused": q.paused, "pixelsLastSecond": q.timestamps.len() as i64,
            "rateLimitStrikes": q.rl_strikes, "ratelimited": q.bot.ratelimited,
            "adaptiveSpeed": 16, "serverRate": q.bot.rate,
            "preclaimEnabled": q.preclaim, "preclaimed": q.preclaimed,
        })),
        "speed" => {
            q.bot.suppress = op["suppress"].as_bool().unwrap_or(false);
            if let Some(v) = op["value"].as_f64() {
                if q.bot.rate == -1.0 {
                    q.bot.log("warn", "~~WARN~~ The rate_change packet has not been received yet, so the placement speed cannot be verified for if it works. You likely shouldn't be setting this value right now.".into());
                } else if !q.bot.suppress && v < q.bot.rate {
                    q.bot.log(
                        "warn",
                        format!("~~WARN~~ Placement speed under {} (Current rate_change value) may lead to rate limit or even a ban! (Suppress with setPlacementSpeed({}, {}, true); not recommended)", q.bot.rate, v, op["autoFix"].as_bool().unwrap_or(true)),
                    );
                }
                q.user_speed = v;
                q.bot.check_rate = if op["autoFix"].as_bool().unwrap_or(true) {
                    -2.0
                } else {
                    v
                };
                if v > q.bot.max_pixel_wait {
                    q.bot.max_pixel_wait = v;
                }
                q.special_info = op["special"].clone();
            }
            let mut speeds = Vec::new();
            for _ in 0..op["times"].as_i64().unwrap_or(2) {
                speeds.push(q.placement_speed());
            }
            Ok(json!({ "speeds": speeds, "state": q.state() }))
        }
        "penalty" => {
            q.bot.ratelimited = op["ratelimited"].as_bool().unwrap_or(false);
            Ok(json!({ "value": q.rate_penalty(), "state": q.state() }))
        }
        "burst" => Ok(json!({ "value": q.burst_delay(), "state": q.state() })),
        "record" => {
            q.record_send(op["protect"].as_bool().unwrap_or(false));
            Ok(q.state())
        }
        "place" => {
            let pixel = populate(&op["pixel"]);
            let x = i(&pixel["x"]);
            let y = i(&pixel["y"]);
            let col = i(&pixel["col"]);
            if !q.bot.valid_position(x, y) {
                q.bot.log(
                    "log",
                    format!("~~WARN~~ Skipping invalid position:  {x} {y}"),
                );
                return Ok(
                    json!({ "result": Value::Null, "state": q.state(), "resolves": q.resolves }),
                );
            }
            if !q.bot.valid_color(col) {
                q.bot.log(
                    "log",
                    format!("~~WARN~~ Skipping invalid color:  {col} , at {x} {y}"),
                );
                return Ok(
                    json!({ "result": Value::Null, "state": q.state(), "resolves": q.resolves }),
                );
            }
            let at = q.bot.pixel_at(x, y);
            if at == json!(65535) {
                return Ok(
                    json!({ "result": Value::Null, "state": q.state(), "resolves": q.resolves }),
                );
            }
            if q.preclaim && q.protect_armed && pixel["protect"].as_bool().unwrap_or(false) {
                q.bot.update_protection(true, x, y, col);
                q.preclaimed += 1;
            }
            let result = if q.send.is_empty() && at == json!(col) {
                json!({ "pixel": pixel, "oldColor": col })
            } else {
                let speed = q.placement_speed();
                let queued = json!({ "data": pixel, "speed": speed });
                q.add(&queued, false);
                json!({ "pixel": pixel, "oldColor": q.bot.pixel_at(x, y) })
            };
            Ok(json!({ "result": result, "state": q.state(), "resolves": q.resolves }))
        }
        "loop" => {
            q.queue_loop(op["start"].as_bool().unwrap_or(false));
            Ok(q.state())
        }
        "through" => {
            q.through_pixels();
            q.run_steps(1);
            Ok(q.state())
        }
        "send" => {
            q.send_pixel(Queued::from_value(&op["qp"]), true);
            q.run_steps(2);
            match q.emit_error.take() {
                Some(err) => Err(err),
                None => Ok(q.state()),
            }
        }
        "finishQueue" => {
            q.finish_resolves += 1;
            Ok(json!({ "state": q.state(), "resolves": q.resolves }))
        }
        "sort" => {
            q.sort_queue();
            Ok(q.state())
        }
        "applySpeed" => {
            if !op["special"].is_null() {
                q.special_info = op["special"].clone();
            }
            let mut qp = Queued::from_value(&op["qp"]);
            if qp.data["side"].is_null() {
                qp.data["side"] = json!(1);
            }
            q.send.push(qp.clone());
            let value = q.apply_speed(&mut qp);
            if let Some(item) = q.send.last_mut() {
                item.speed = Some(value);
            }
            let state = q.state();
            q.send.clear();
            Ok(
                json!({ "value": if value.is_finite() { json!(value) } else { json!("Infinity") }, "state": state }),
            )
        }
        "timeout" => {
            q.bot.logs.push(json!(["timeout-called"]));
            q.rt.push_immediate(Event::Noop);
            let _ = q.rt.pop();
            let time = op["time"].as_f64().unwrap_or(0.0);
            q.accurate_timeout(
                Event::Resolve {
                    old: Value::Null,
                    qp: Queued::from_value(&json!({ "data": { "x": 0, "y": 0, "col": 0 } })),
                },
                time,
            );
            Ok(json!({ "result": Value::Null, "state": q.state() }))
        }
        "benchmark" => {
            q.benchmark_timeout();
            Ok(q.state())
        }
        "resolvePixel" => {
            q.resolve_pixel(op["oldCol"].clone(), Queued::from_value(&op["qp"]));
            Ok(json!({ "state": q.state(), "resolves": q.resolves }))
        }
        "sendWar" => {
            for p in q.after_war.drain(..) {
                q.resend.push(Queued::from_value(&json!({ "data": p })));
            }
            Ok(q.state())
        }
        "tree" => {
            let (x, y) = (i(&op["x"]), i(&op["y"]));
            let c1 = i(&op["col1"]);
            let c2 = i(&op["col2"]);
            for dy in 0..3 {
                let pixel = json!({ "async": false, "x": x, "y": y + dy, "col": if dy == 2 { c2 } else { c1 } });
                let data = populate(&pixel);
                let speed = q.placement_speed();
                q.add(&json!({ "data": data, "speed": speed }), false);
            }
            Ok(q.state())
        }
        "tick" => {
            q.rt.advance_ms(n(&op["ms"]));
            Ok(json!({ "now": q.rt.now_ms() as i64, "fired": q.rt.fired() }))
        }
        "step" => {
            let count = q.run_steps(op["n"].as_i64().unwrap_or(20).max(0) as usize);
            Ok(
                json!({ "count": count, "now": q.rt.now_ms() as i64, "fired": q.rt.fired(), "state": q.state(), "resolves": q.resolves }),
            )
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
    let mut q = Queue::new(spec, pinned::now_ms());
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op, &mut q).await?);
    }
    // Arrays are snapshots but `timestamps`, `logs`, `emits`, stats, resolves
    // and the `data` objects inside queued items are live references in the shim.
    q.flush_deferred();
    let final_state = q.state();
    let mutations = std::mem::take(&mut q.data_mutations);
    fn patch(map: &mut Map<String, Value>, final_state: &Value, mutations: &BTreeMap<u64, Value>) {
        let Some(f) = final_state.as_object() else {
            return;
        };
        for key in ["timestamps", "emits", "stats"] {
            if map.contains_key(key) {
                map.insert(key.to_string(), f[key].clone());
            }
        }
        if map.contains_key("resolves") {
            map.insert("resolves".into(), json!(q_resolves(final_state)));
        }
        for field in ["send", "paused", "resend"] {
            if let Some(items) = map.get_mut(field).and_then(Value::as_array_mut) {
                for item in items.iter_mut() {
                    if let Some(data) = item.get("data") {
                        let key = pos_key(i(&data["x"]), i(&data["y"]));
                        if let Some(final_data) = mutations.get(&key) {
                            if let Some(slot) = item.get_mut("data") {
                                *slot = final_data.clone();
                            }
                        }
                    }
                }
            }
        }
    }
    fn q_resolves(final_state: &Value) -> Value {
        final_state.get("resolves").cloned().unwrap_or(Value::Null)
    }
    // `resolves` is not part of `state()`; keep a separate final copy.
    let final_resolves = Value::Array(q.resolves.clone());
    fn finalize(
        value: &mut Value,
        state: &Value,
        resolves: &Value,
        mutations: &BTreeMap<u64, Value>,
    ) {
        match value {
            Value::Array(items) => {
                for item in items {
                    finalize(item, state, resolves, mutations);
                }
            }
            Value::Object(map) => {
                if let Some(Value::Object(nested)) = map.get_mut("state") {
                    patch(nested, state, mutations);
                    return;
                }
                if map.contains_key("send") {
                    patch(map, state, mutations);
                }
                if map.contains_key("resolves") {
                    map.insert("resolves".into(), resolves.clone());
                }
                for item in map.values_mut() {
                    finalize(item, state, resolves, mutations);
                }
            }
            _ => {}
        }
    }
    for item in &mut out {
        finalize(item, &final_state, &final_resolves, &mutations);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_runtime_delivers_by_due_time() {
        let mut rt = VirtualRuntime::new(1000.0);
        rt.push(rt.now_ns() + 2_000_000, Event::QueueLoop { start: false });
        rt.push_immediate(Event::Through);
        assert!(matches!(rt.pop(), Some(Event::Through)));
        let _ = rt.pop();
        assert_eq!(rt.now_ms(), 1002.0);
    }

    #[test]
    fn pos_key_and_bigint_marker() {
        assert_eq!(pos_key(1, 2), 4_294_967_298);
        assert_eq!(bigint(4_294_967_298), json!("4294967298"));
    }
}
