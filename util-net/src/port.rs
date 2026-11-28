//! Port of wave (b) compiled JS: packets, NetUtil, UIDManager, Protector,
//! Bounds, FlagUtil and Helper. `run_ops` mirrors the async characterization
//! shim in `rust/record-harness-net`.

#![forbid(unsafe_code)]

#[path = "enums.rs"]
mod enums;
mod pinned;

use enums::{AUCTION_FRAME_TYPE, FIGHT_LOCATION, FIGHT_TYPE, RECEIVED, SENT};
use serde_json::{json, Map, Value};

type PairList = &'static [(&'static str, &'static str)];

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(x) => x.as_f64().is_some_and(|f| f != 0.0),
        Value::String(t) => !t.is_empty(),
        _ => true,
    }
}

fn map_set(map: &mut Map<String, Value>, key: &str, value: Value) {
    map.insert(key.to_string(), value);
}

fn js_round(x: f64) -> f64 {
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

fn num_value(x: f64) -> Value {
    if x.fract() == 0.0 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

fn number_string(x: f64) -> String {
    if x == 0.0 {
        "0".into()
    } else if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

/// JS `parseFloat` on the prefix of a string.
fn parse_float(text: &str) -> f64 {
    let t = text.trim_start();
    let mut end = 0usize;
    let bytes = t.as_bytes();
    if end < bytes.len() && (bytes[end] == b'+' || bytes[end] == b'-') {
        end += 1;
    }
    let mut digits = false;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
        digits = true;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
            digits = true;
        }
    }
    if digits && end < bytes.len() && (bytes[end] == b'e' || bytes[end] == b'E') {
        let mut e = end + 1;
        if e < bytes.len() && (bytes[e] == b'+' || bytes[e] == b'-') {
            e += 1;
        }
        let start = e;
        while e < bytes.len() && bytes[e].is_ascii_digit() {
            e += 1;
        }
        if e > start {
            end = e;
        }
    }
    if digits {
        t[..end].parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

// ---- enums ------------------------------------------------------------------

fn enum_lookup(def: PairList, key: Option<&str>, value: Option<&Value>) -> Value {
    if let Some(k) = key {
        return def
            .iter()
            .find(|(name, _)| *name == k)
            .map_or(Value::Null, |(_, v)| json!(v));
    }
    if let Some(v) = value {
        let target = v
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| number_string(n(v)));
        return def
            .iter()
            .find(|(_, val)| *val == target)
            .map_or(Value::Null, |(name, _)| json!(*name));
    }
    Value::Null
}

fn response_enum(name: &str) -> Option<PairList> {
    match name {
        "AuctionFrameType" => Some(AUCTION_FRAME_TYPE),
        "FightType" => Some(FIGHT_TYPE),
        "FightLocation" => Some(FIGHT_LOCATION),
        _ => None,
    }
}

// ---- state ------------------------------------------------------------------

#[derive(Default)]
struct ProtectorState {
    protected: Vec<(f64, f64, Value)>,
    /// JS keeps the outer `protectedPixels[x]` object even after its last y is deleted.
    x_keys: Vec<f64>,
    side: f64,
    last_repair: Vec<(String, f64)>,
    alerted: bool,
}

struct Ctx {
    premium: bool,
    board_id: f64,
    bounds: (f64, f64, f64, f64),
    confirm_ping: f64,
    warn_rule_breakage: bool,
    headers: Option<Value>,
    stats: Value,
    emits: Vec<Value>,
    queue: Vec<Value>,
    uid_map: Vec<(Value, Value)>,
    painting_cache: Vec<(String, (f64, Value))>,
    user_cache: Vec<(String, (f64, Value))>,
    logs: Vec<String>,
    request: Option<Value>,
    protector: ProtectorState,
}

impl Ctx {
    fn new(ops: &[Value]) -> Self {
        let spec = ops
            .iter()
            .find(|op| op.get("pp").is_some_and(Value::is_object))
            .map(|op| &op["pp"]);
        let b = spec.map(|p| &p["bounds"]);
        let bounds = (
            b.map_or(0.0, |x| n(&x["minX"])),
            b.map_or(0.0, |x| n(&x["minY"])),
            b.map_or(3000.0, |x| n(&x["maxX"])),
            b.map_or(3000.0, |x| n(&x["maxY"])),
        );
        let stats = spec.map_or_else(default_stats, |p| p["stats"].clone());
        Ctx {
            premium: spec.is_none_or(|p| p["premium"].as_bool().unwrap_or(true)),
            board_id: spec.map_or(6.0, |p| n(&p["boardId"])),
            bounds,
            confirm_ping: spec.map_or(12.0, |p| n(&p["confirmPing"])),
            warn_rule_breakage: spec.is_some_and(|p| {
                p["sysParams"]["warnRuleBreakage"]
                    .as_bool()
                    .unwrap_or(false)
            }),
            headers: spec.and_then(|p| p.get("headers").filter(|h| !h.is_null()).cloned()),
            stats,
            emits: Vec::new(),
            queue: Vec::new(),
            uid_map: Vec::new(),
            painting_cache: Vec::new(),
            user_cache: Vec::new(),
            logs: Vec::new(),
            request: None,
            protector: ProtectorState {
                protected: Vec::new(),
                x_keys: Vec::new(),
                side: 1.0,
                last_repair: Vec::new(),
                alerted: false,
            },
        }
    }

    fn valid_position(&self, x: f64, y: f64) -> bool {
        let (min_x, min_y, max_x, max_y) = self.bounds;
        x >= min_x && x <= max_x && y >= min_y && y <= max_y
    }

    fn headers(&self, kind: &str) -> Value {
        self.headers
            .clone()
            .unwrap_or_else(|| json!({ "kind": kind, "boardId": self.board_id as i64 }))
    }

    fn protection_stats(&self) -> Value {
        let p = &self.stats["pixels"]["protection"];
        json!({
            "protected": p["protected"].clone(),
            "repaired": p["repaired"].clone(),
            "last_repair": p["last_repair"].clone(),
        })
    }

    fn protected_color(&self, x: f64, y: f64) -> Option<Value> {
        if !self.valid_position(x, y) {
            return None;
        }
        self.protector
            .protected
            .iter()
            .find(|(px, py, _)| *px == x && *py == y)
            .map(|(_, _, c)| c.clone())
    }

    fn prot_state(&self) -> Value {
        let mut outer = Map::new();
        for x in &self.protector.x_keys {
            map_set(&mut outer, &number_string(*x), Value::Object(Map::new()));
        }
        for (x, y, col) in &self.protector.protected {
            let key = number_string(*x);
            let inner = outer
                .entry(key)
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(m) = inner {
                map_set(m, &number_string(*y), col.clone());
            }
        }
        json!({
            "protectedPixels": Value::Object(outer),
            "stats": self.protection_stats(),
            "side": self.protector.side as i64,
            "lastRepairKeys": self.protector.last_repair.iter().map(|(k, _)| json!(k)).collect::<Vec<_>>(),
            "queue": self.queue,
        })
    }

    fn uid_state(&self, result: Option<Value>) -> Value {
        let has_result = result.is_some();
        let mut out = Map::new();
        if let Some(r) = result {
            map_set(&mut out, "result", r);
        }
        map_set(
            &mut out,
            "map",
            Value::Array(self.uid_map.iter().map(|(k, v)| json!([k, v])).collect()),
        );
        map_set(&mut out, "emits", Value::Array(self.emits.clone()));
        if has_result {
            map_set(
                &mut out,
                "logs",
                Value::Array(self.logs.iter().map(|l| json!(l)).collect()),
            );
        }
        Value::Object(out)
    }

    fn net_state(&self, result: Value) -> Value {
        self.net_state_opt(Some(result))
    }

    /// JS object literals omit keys whose value is `undefined` when serialized.
    fn net_state_opt(&self, result: Option<Value>) -> Value {
        let mut out = Map::new();
        if let Some(value) = result {
            map_set(&mut out, "result", value);
        }
        map_set(
            &mut out,
            "request",
            self.request.clone().unwrap_or(Value::Null),
        );
        map_set(
            &mut out,
            "logs",
            Value::Array(self.logs.iter().map(|l| json!(l)).collect()),
        );
        Value::Object(out)
    }

    fn not_okay(&mut self, text: Option<&str>) -> Value {
        match text {
            None => self
                .logs
                .push("Error occured when getting auth data!".into()),
            Some(t) if t.contains("Just a moment...") => self
                .logs
                .push("Cloudflare authentication is invalid! pp#setCFClearance('cookie')".into()),
            Some(t) => self.logs.push(format!("Invalid user data received!!\n{t}")),
        }
        Value::Null
    }

    fn fetch(&mut self, op: &Value, url: String, kind: &str) -> Value {
        let headers = self.headers(kind);
        self.request = Some(json!({
            "url": url,
            "headers": headers,
            "method": "GET",
            "body": Value::Null,
        }));
        let reply = &op["fetch"];
        let ok = reply["ok"].as_bool().unwrap_or(true);
        if !ok {
            let text = reply["text"].as_str().unwrap_or("");
            return self.not_okay(Some(text));
        }
        reply["json"].clone()
    }
}

fn default_stats() -> Value {
    json!({ "pixels": { "placing": { "placed": 0, "attempted": 0, "failed": 0 }, "protection": { "protected": 0, "repaired": 0, "last_repair": -1 } } })
}

// ---- Bounds / Helper / FlagUtil ---------------------------------------------

/// JS relational coercion: non-numeric strings become NaN (all comparisons false).
fn js_coerce(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Null => 0.0,
        Value::String(t) => {
            if t.trim().is_empty() {
                0.0
            } else {
                parse_float(t)
            }
        }
        _ => f64::NAN,
    }
}

fn is_in_bounds(args: &[Value]) -> bool {
    if args.len() < 6 {
        return false;
    }
    let vals: Vec<f64> = args.iter().take(6).map(js_coerce).collect();
    vals[4] >= vals[0] && vals[4] <= vals[2] && vals[5] >= vals[1] && vals[5] <= vals[3]
}

fn helper_constant(op: &Value) -> Value {
    let mut inst = op["inst"].as_object().cloned().unwrap_or_default();
    map_set(&mut inst, s(&op["key"]), op["value"].clone());
    json!({
        "inst": Value::Object(inst),
        "writable": false,
        "enumerable": true,
        "configurable": false,
    })
}

/// Internal marker for a JS `undefined` assignment that JSON.stringify omits.
const UNDEF: &str = "\0__UNDEF__";

fn is_undef(v: &Value) -> bool {
    v.is_null() || v.as_str() == Some(UNDEF)
}

fn truthful(flags: &Value) -> Value {
    let mut out = flags.as_object().cloned().unwrap_or_default();
    let has_ref = out.get("ref").is_some_and(|v| !v.is_null());
    if has_ref {
        let base = truthful(&out["ref"]);
        let mut nested = base.as_object().cloned().unwrap_or_default();
        // Fields assigned `undefined` disappear when JSON.stringify runs;
        // the top-level `populate` fills them, a nested `ref` does not.
        nested.retain(|_, v| v.as_str() != Some(UNDEF));
        map_set(&mut out, "ref", Value::Object(nested));
        if let Value::Object(m) = &base {
            for key in [
                "async",
                "brush",
                "protect",
                "force",
                "side",
                "wars",
                "replaceProtection",
            ] {
                // JS assigns every field, even when the ref lacks it; the
                // assignment creates the key in this order with undefined.
                let value = m.get(key).cloned().unwrap_or_else(|| json!(UNDEF));
                map_set(&mut out, key, value);
            }
        }
    }
    Value::Object(out)
}

fn populate(flags: &Value) -> Value {
    let mut out = truthful(flags).as_object().cloned().unwrap_or_default();
    let defaults: [(&str, Value); 7] = [
        ("async", json!(true)),
        ("brush", json!(1)),
        ("force", json!(false)),
        ("protect", json!(false)),
        ("side", json!(1)),
        ("wars", json!(false)),
        ("replaceProtection", json!(true)),
    ];
    for (key, value) in defaults {
        if out.get(key).is_none_or(is_undef) {
            map_set(&mut out, key, value);
        }
    }
    if let Some(v) = out.get("fullProtect").cloned() {
        if v.as_str() == Some(UNDEF) {
            out.remove("fullProtect");
        } else if truthy(&v) {
            let protect = out.get("protect").cloned().unwrap_or(json!(false));
            map_set(&mut out, "fullProtect", protect);
        }
    }
    Value::Object(out)
}

// ---- Protector ---------------------------------------------------------------

fn valid_color(col: &Value) -> bool {
    match col.as_f64() {
        Some(c) if c.fract() == 0.0 && (0.0..=63.0).contains(&c) => true,
        Some(65535.0) => true,
        _ => false,
    }
}

fn protector_protect(ctx: &mut Ctx, op: &Value) -> Value {
    let a = op["args"].as_array().cloned().unwrap_or_default();
    let (x, y, col) = (
        n(a.first().unwrap_or(&Value::Null)),
        n(a.get(1).unwrap_or(&Value::Null)),
        a.get(2).cloned().unwrap_or(Value::Null),
    );
    if !valid_color(&col) || !ctx.valid_position(x, y) {
        return ctx.prot_state();
    }
    let replace = op["replaceProtection"].as_bool().unwrap_or(true);
    let previous = ctx.protected_color(x, y);
    if previous.is_some() && !replace {
        return ctx.prot_state();
    }
    if previous.as_ref().is_some_and(|c| c == &col) {
        return ctx.prot_state();
    }
    let was_missing = previous.is_none();
    if !ctx.protector.x_keys.contains(&x) {
        ctx.protector.x_keys.push(x);
    }
    ctx.protector
        .protected
        .retain(|(px, py, _)| *px != x || *py != y);
    ctx.protector.protected.push((x, y, col));
    if was_missing {
        let count = ctx.stats["pixels"]["protection"]["protected"]
            .as_i64()
            .unwrap_or(0)
            + 1;
        ctx.stats["pixels"]["protection"]["protected"] = json!(count);
    }
    ctx.prot_state()
}

fn protector_unprotect(ctx: &mut Ctx, op: &Value) -> Value {
    let a = op["args"].as_array().cloned().unwrap_or_default();
    let (x, y) = (
        n(a.first().unwrap_or(&Value::Null)),
        n(a.get(1).unwrap_or(&Value::Null)),
    );
    if !ctx.valid_position(x, y) || ctx.protected_color(x, y).is_none() {
        return ctx.prot_state();
    }
    ctx.protector
        .protected
        .retain(|(px, py, _)| *px != x || *py != y);
    let count = ctx.stats["pixels"]["protection"]["protected"]
        .as_i64()
        .unwrap_or(0)
        - 1;
    ctx.stats["pixels"]["protection"]["protected"] = json!(count);
    ctx.prot_state()
}

fn protector_detect(ctx: &mut Ctx, op: &Value) -> Value {
    let now = pinned::now_ms();
    let pixels = op["pixels"].as_array().cloned().unwrap_or_default();
    for pixel in pixels {
        let a = pixel.as_array().cloned().unwrap_or_default();
        if a.len() < 3 {
            continue;
        }
        let (x, y, col) = (n(&a[0]), n(&a[1]), a[2].clone());
        let protect_color = match ctx.protected_color(x, y) {
            Some(c) if c != col => c,
            _ => continue,
        };
        let key = format!("{},{}", number_string(x), number_string(y));
        if let Some(last) = ctx
            .protector
            .last_repair
            .iter()
            .find(|(k, _)| k == &key)
            .map(|(_, t)| *t)
        {
            let cp = js_round(ctx.confirm_ping * 1.5).clamp(8.0, 20.0);
            if now - last < cp {
                if let Some(entry) = ctx
                    .protector
                    .last_repair
                    .iter_mut()
                    .find(|(k, _)| k == &key)
                {
                    entry.1 = last;
                }
                continue;
            }
            ctx.protector.last_repair.retain(|(k, _)| k != &key);
        }
        if !ctx.protector.alerted && ctx.board_id == 7.0 && ctx.warn_rule_breakage {
            ctx.protector.alerted = true;
        }
        ctx.protector.last_repair.push((key.clone(), now));
        if ctx.protector.last_repair.len() > 10_000 {
            ctx.protector.last_repair.remove(0);
        }
        ctx.queue.push(json!({
            "data": {
                "x": x as i64, "y": y as i64, "col": protect_color,
                "protect": true, "brush": 1, "wars": false, "force": false,
                "side": ctx.protector.side as i64,
            },
            "speed": 0,
            "resolve": Value::Null,
        }));
    }
    ctx.prot_state()
}

// ---- UIDManager --------------------------------------------------------------

/// `register` keeps the JS value as-is; only `getUsername` parses a string uid.
fn uid_key(uid: &Value) -> Value {
    uid.clone()
}

fn uid_register(ctx: &mut Ctx, uid: &Value) {
    let key = uid_key(uid);
    if ctx.uid_map.iter().any(|(k, _)| k == &key) {
        return;
    }
    ctx.uid_map.push((key.clone(), json!("-")));
    let username_packet = SENT
        .iter()
        .find(|(k, _)| *k == "USERNAME")
        .map_or("", |(_, v)| *v);
    ctx.emits.push(json!([username_packet, key]));
}

fn uid_get_username(ctx: &mut Ctx, uid: &Value) -> Value {
    if !ctx.premium {
        ctx.logs
            .push("~~ERROR~~ getUsername() called but the account is not premium!".into());
        return json!("");
    }
    let key = if let Some(t) = uid.as_str() {
        num_value(parse_float(t))
    } else {
        num_value(n(uid))
    };
    let mut retries = 50i64;
    let mut val = ctx
        .uid_map
        .iter()
        .find(|(k, _)| k == &key)
        .map(|(_, v)| v.clone());
    if val.is_none() {
        uid_register(ctx, &key);
    }
    while (val.is_none() || val.as_ref().is_some_and(|v| v.as_str() == Some("-"))) && retries > 0 {
        retries -= 1;
        val = ctx
            .uid_map
            .iter()
            .find(|(k, _)| k == &key)
            .map(|(_, v)| v.clone());
    }
    match val {
        Some(v) if v.as_str().is_some_and(|t| t != "-") => v,
        _ => json!(""),
    }
}

// ---- NetUtil -----------------------------------------------------------------

fn cache_get(cache: &[(String, (f64, Value))], key: &str, now: f64) -> Option<Value> {
    cache
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, (t, v))| (now - *t < 300000.0).then(|| v.clone()))
}

fn net_painting(ctx: &mut Ctx, op: &Value) -> Value {
    let id = number_string(n(&op["canvasId"]));
    let reload = op["reload"].as_bool().unwrap_or(false);
    let connected = op["connected"].as_bool().unwrap_or(true);
    let now = pinned::now_ms();
    if !reload {
        if let Some(v) = cache_get(&ctx.painting_cache, &id, now) {
            return ctx.net_state(v);
        }
    }
    let url = format!(
        "https://pixelplace.io/api/get-painting.php?id={id}&connected={}",
        if connected { 1 } else { 0 }
    );
    let data = ctx.fetch(op, url, "get-painting");
    if data.is_null() {
        return ctx.net_state(Value::Null);
    }
    let cache_key = id.clone();
    ctx.painting_cache.retain(|(k, _)| k != &cache_key);
    ctx.painting_cache.push((cache_key, (now, data.clone())));
    ctx.net_state(data)
}

fn net_user(ctx: &mut Ctx, op: &Value) -> Value {
    let name = s(&op["name"]).to_lowercase();
    let reload = op["reload"].as_bool().unwrap_or(false);
    let now = pinned::now_ms();
    if !reload {
        if let Some(v) = cache_get(&ctx.user_cache, &name, now) {
            return ctx.net_state(v);
        }
    }
    let url = format!("https://pixelplace.io/api/get-user.php?username={name}");
    let data = ctx.fetch(op, url, "get-data");
    if data.is_null() {
        return ctx.net_state(Value::Null);
    }
    let cache_key = name.clone();
    ctx.user_cache.retain(|(k, _)| k != &cache_key);
    ctx.user_cache.push((cache_key, (now, data.clone())));
    ctx.net_state(data)
}

fn net_coin(ctx: &mut Ctx, op: &Value) -> Value {
    let island = number_string(n(&op["island"]));
    let url = format!("https://pixelplace.io/api/get-coin-island.php?island={island}");
    let data = ctx.fetch(op, url, "get-data");
    ctx.net_state(data)
}

fn net_auction(ctx: &mut Ctx, op: &Value) -> Value {
    let id = number_string(n(&op["auctionId"]));
    let url = format!("https://pixelplace.io/api/framed-painting.php?auction=true&id={id}");
    let data = ctx.fetch(op, url, "get-data");
    let ah = data["ah"].clone();
    ctx.net_state_opt((!ah.is_null()).then_some(ah))
}

// ---- dispatch ----------------------------------------------------------------

async fn run_one(op: &Value, ctx: &mut Ctx) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    match name {
        "enumRecv" => Ok(enum_lookup(RECEIVED, op["key"].as_str(), op.get("value"))),
        "enumSent" => Ok(enum_lookup(SENT, op["key"].as_str(), op.get("value"))),
        "enumResp" => Ok(response_enum(s(&op["enum"])).map_or(Value::Null, |d| {
            enum_lookup(d, op["key"].as_str(), op.get("value"))
        })),
        "enumKeys" => {
            let def = match s(&op["enum"]) {
                "RECEIVED" => RECEIVED,
                "SENT" => SENT,
                other => response_enum(other).unwrap_or(&[]),
            };
            Ok(Value::Array(def.iter().map(|(k, _)| json!(k)).collect()))
        }
        "packetsStatic" => Ok(json!([1, 1])),
        "bounds" => Ok(json!(is_in_bounds(
            op["args"].as_array().map_or(&[][..], |a| &a[..])
        ))),
        "helperConstant" => Ok(helper_constant(op)),
        "helperConfirm" => {
            let inst = op["inst"].as_object();
            let present = inst
                .and_then(|m| m.get(s(&op["key"])))
                .is_some_and(|v| !v.is_null());
            if present {
                Ok(json!(true))
            } else {
                Err(s(&op["message"]).to_string())
            }
        }
        "flagPopulate" => Ok(populate(&op["flags"])),
        "uidRegister" => {
            uid_register(ctx, &op["uid"]);
            Ok(ctx.uid_state(None))
        }
        "uidOnPixels" => {
            let pixels = op["pixels"].as_array().cloned().unwrap_or_default();
            for p in pixels {
                let uid = p.get(4).cloned().unwrap_or(Value::Null);
                if !truthy(&uid) || uid == json!(0) {
                    continue;
                }
                uid_register(ctx, &uid);
            }
            Ok(ctx.uid_state(None))
        }
        "uidOnUsername" => {
            let key = op["id"].clone();
            let name = op["name"].clone();
            if let Some(entry) = ctx.uid_map.iter_mut().find(|(k, _)| k == &key) {
                entry.1 = name;
            } else {
                ctx.uid_map.push((key, name));
            }
            Ok(ctx.uid_state(None))
        }
        "uidGetUsername" => {
            let result = uid_get_username(ctx, &op["uid"]);
            Ok(ctx.uid_state(Some(result)))
        }
        "netCanvasUrl" => {
            let id = n(&op["canvasId"]);
            // JS uses loose `canvasId == 0`, so a non-numeric string is not zero.
            let raw = &op["canvasId"];
            let zero = match raw {
                Value::Number(x) => x.as_f64() == Some(0.0),
                Value::String(t) => t.trim().is_empty() || parse_float(t) == 0.0,
                Value::Bool(b) => !*b,
                _ => false,
            };
            if zero {
                Ok(json!("https://pixelplace.io/img/blank.png"))
            } else {
                let suffix = match raw {
                    Value::String(t) => t.clone(),
                    Value::Bool(b) => b.to_string(),
                    Value::Null => "null".to_string(),
                    _ => number_string(id),
                };
                let secs = (pinned::now_ms() / 1000.0).floor() as i64;
                Ok(json!(format!(
                    "https://pixelplace.io/canvas/{suffix}.png?t={secs}"
                )))
            }
        }
        "netNotOkay" => {
            let text = if op["data"].is_null() {
                None
            } else {
                Some(s(&op["data"]))
            };
            Ok(json!({
                "result": ctx.not_okay(text),
                "logs": ctx.logs.iter().map(|l| json!(l)).collect::<Vec<_>>(),
            }))
        }
        "netGetPaintingData" => Ok(net_painting(ctx, op)),
        "netGetUserData" => Ok(net_user(ctx, op)),
        "netGetCoinIsland" => Ok(net_coin(ctx, op)),
        "netGetAuctionData" => Ok(net_auction(ctx, op)),
        "netGetUniquePlayerId" => {
            let result = net_user(ctx, op);
            if result["result"].is_null() {
                return Err(format!("User data is null for user: {}", s(&op["name"])));
            }
            // uuid@14 rejects the custom namespace string "pixelplacejs-new".
            Err("Invalid UUID".to_string())
        }
        "protProtect" => Ok(protector_protect(ctx, op)),
        "protUnprotect" => Ok(protector_unprotect(ctx, op)),
        "protUpdateProtection" => {
            if op["protect"].as_bool().unwrap_or(false) {
                Ok(protector_protect(ctx, op))
            } else {
                Ok(protector_unprotect(ctx, op))
            }
        }
        "protGetProtectedColor" => {
            let a = op["args"].as_array().cloned().unwrap_or_default();
            Ok(ctx
                .protected_color(
                    n(a.first().unwrap_or(&Value::Null)),
                    n(a.get(1).unwrap_or(&Value::Null)),
                )
                .unwrap_or(Value::Null))
        }
        "protIsProtected" => {
            let a = op["args"].as_array().cloned().unwrap_or_default();
            Ok(json!(ctx
                .protected_color(
                    n(a.first().unwrap_or(&Value::Null)),
                    n(a.get(1).unwrap_or(&Value::Null))
                )
                .is_some()))
        }
        "protUnprotectAll" => {
            ctx.protector.protected.clear();
            ctx.protector.x_keys.clear();
            ctx.stats["pixels"]["protection"]["protected"] = json!(0);
            Ok(ctx.prot_state())
        }
        "protSetSide" => {
            ctx.protector.side = n(&op["side"]);
            Ok(ctx.prot_state())
        }
        "protDetectPixels" => Ok(protector_detect(ctx, op)),
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-net`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let mut ctx = Ctx::new(ops);
    let mut out = Vec::with_capacity(ops.len());
    let mut prot_before_clear: Option<(usize, Value)> = None;
    for (index, op) in ops.iter().enumerate() {
        if op["op"].as_str() == Some("protUnprotectAll") && prot_before_clear.is_none() {
            prot_before_clear = Some((index, ctx.prot_state()["protectedPixels"].clone()));
        }
        out.push(run_one(op, &mut ctx).await?);
    }
    // The shim passes some state by live reference (emits, logs,
    // protectedPixels, stats, queue) but snapshots others with spread/Object.keys
    // (map, lastRepairKeys). Reproduce that distinction (ADR-028).
    let final_emits = Value::Array(ctx.emits.clone());
    let final_logs = Value::Array(ctx.logs.iter().map(|l| json!(l)).collect());
    let final_prot = ctx.prot_state();
    for (index, item) in out.iter_mut().enumerate() {
        if let Value::Object(m) = item {
            if m.contains_key("emits") {
                map_set(m, "emits", final_emits.clone());
            }
            if m.contains_key("logs") {
                map_set(m, "logs", final_logs.clone());
            }
            if m.contains_key("protectedPixels") {
                if let Value::Object(prot) = &final_prot {
                    for key in ["protectedPixels", "stats", "queue"] {
                        let value = if key == "protectedPixels" {
                            prot_before_clear
                                .as_ref()
                                .filter(|(clear_index, _)| index < *clear_index)
                                .map_or_else(|| prot.get(key).cloned(), |(_, v)| Some(v.clone()))
                        } else {
                            prot.get(key).cloned()
                        };
                        if let Some(value) = value {
                            map_set(m, key, value);
                        }
                    }
                }
            }
        }
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_enums_keep_compiled_order() {
        assert_eq!(RECEIVED.first(), Some(&("PIXEL", "p")));
        assert_eq!(
            RECEIVED.last(),
            Some(&("LIB_INVALID_AUTH", "lib_invalid_auth"))
        );
        assert_eq!(SENT.first(), Some(&("INIT", "init")));
    }

    #[test]
    fn bounds_and_invalid_uuid_namespace() {
        assert!(is_in_bounds(&[
            json!(0),
            json!(0),
            json!(9),
            json!(9),
            json!(9),
            json!(9)
        ]));
        assert!(!is_in_bounds(&[
            json!(0),
            json!(0),
            json!(9),
            json!(9),
            json!(10),
            json!(5)
        ]));
        assert_eq!(parse_float("7px"), 7.0);
    }
}
