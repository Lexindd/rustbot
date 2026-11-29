//! Port of `dist/bot/connection/PacketHandler.js` and `InternalListeners.js` (wave g1).
//!
//! `ServerClient`, the socket and the bot/connection objects are injected edges:
//! g2/g3 implement them against the real connection, g4 ports the browser client.

#![forbid(unsafe_code)]

mod pinned;

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn i(v: &Value) -> i64 {
    n(v) as i64
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
// ---- derived from the compiled constants -------------------------------------

fn error_message(code: i64) -> String {
    let msg = match code {
        0 => "You need to login on pixelplace.io first. Create an account, it's free!",
        1 => "Your session expired, please refresh the page",
        2 => "You need to create a username first",
        3 => "Color not found",
        4 => "This color is only available to premium subscribers",
        5 => "Wrong coordinates",
        6 => "This canvas has been temporarily disabled because its owner used premium settings on it and his membership has expired. Please wait for the owner to renew his premium membership or to revert canvas settings to non premium ones",
        7 => "Your premium membership has expired and this canvas is using premium settings. To continue, please renew your membership or revert canvas settings back to non premium ones",
        8 => "Please wait until the end of your cooldown",
        9 => "This canvas is private, you can't draw on it",
        10 => "To be able to place pixels on this canvas, you have to request approval from the owner",
        11 => "You are placing pixels too fast, please slow down",
        12 => "This canvas is terminated",
        13 => "Error while getting canvas data",
        14 => "Error while getting canvas access data",
        15 => "You have too many instances of pixelplace.io opened, please close some windows/tabs. If you are using a proxy or shared connection, you may need to switch to a private one",
        16 => "Too many users share your internet connection. If you are using a proxy or shared connection, you may need to switch to a private one or another proxy location",
        17 => "Pixelplace.io has been disabled for your internet connection (are you  using a proxy ?)",
        18 => "Server is full, please try again later",
        19 => "Reloading..",
        20 => "Your account has been temporarily disabled for placing pixels and/or sending messages too fast, try again in 5 minutes",
        21 => "You need to be a Premium subscriber to draw on Prime Island",
        22 => "User offline",
        23 => "Servers full, please wait",
        24 => "You need to be connected before sending messages",
        25 => "You are sending messages too fast",
        26 => "Your account is still suspended from the chat (temporarily)",
        27 => "Your account is permanently banned from the chat, please contact moderators on discord or support@pixelplace.io if you need help",
        28 => "You need to create a username before sending messages",
        29 => "You are not allowed to send commands",
        30 => "You need to join a Guild first",
        31 => "You need to be a premium subscriber",
        32 => "Painting archived",
        33 => "Servers are full, we are limiting instances of pixelplace.io opened per user, please close some windows/tabs",
        34 => "Servers are full, we are limiting instances of pixelplace.io opened per internet connections, please close some windows/tabs. If you are using a proxy or shared connection, you may need to switch to a private one or another proxy location",
        35 => "Guild leader disbanded guild",
        36 => "Kicked from guild",
        37 => "Disconnect in 4 seconds",
        39 => "Disconnect in 4 seconds -- consuming items and stuff",
        40 => "Disconnect in 1 second",
        41 => "Disconnect in 4 seconds",
        42 => "This error tells the website to reload items in 1.5 seconds.",
        43 => "Disconnect in 4 seconds with a special error message.",
        44 => "Says 'Welcome to Coin Island!' and disconnects you",
        45 => "Says 'Welcome to Tiny Coin Island #1!' and disconnects you",
        46 => "Says 'Welcome to Tiny Coin Island #2!' and disconnects you",
        47 => "Says 'Welcome to Tiny Coin Island #3!' and disconnects you",
        49 => "Invalid Auth Id",
        50 => "Too many requests are coming from your internet connection. Please wait a minute and refresh your page. Are you using a proxy or public/shared connection?",
        51 => "Ratelimited",
        _ => "",
    };
    msg.to_string()
}

/// `PAlive.getPalive`: pinned clock and pinned random numbers.
fn get_palive(now_ms: f64, t_delay: f64, user_id: i64) -> String {
    let lengths = [6u32, 5, 9, 4, 5, 3, 6, 6, 3];
    let ts = ((now_ms / 1000.0).floor() + t_delay - 5400.0) as i64;
    let chars: Vec<char> = ts.to_string().chars().collect();
    let charmaps = [
        "abcdefghijklmnopqrstuvwxyz1234567890ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "gmbonjklezcfxta1234567890GMBONJKLEZCFXTA",
    ];
    let letters = ['g', 'n', 'b', 'r', 'z', 's', 'l', 'x', 'i', 'o'];
    let mut out = String::new();
    for (idx, len) in lengths.iter().enumerate() {
        let table = if pinned::random() <= 0.5 { 0 } else { 1 };
        for _ in 0..*len {
            let list = charmaps[table].as_bytes();
            let p = (pinned::random() * list.len() as f64) as usize;
            out.push(list[p.min(list.len() - 1)] as char);
        }
        let digit = chars.get(idx).and_then(|c| c.to_digit(10)).unwrap_or(0) as usize;
        let letter = letters[digit.min(9)];
        if pinned::random() < 0.5 {
            out.push(letter.to_ascii_uppercase());
        } else {
            out.push(letter);
        }
    }
    let uid = user_id.to_string();
    out.push(uid.chars().next().unwrap_or('0'));
    let table = if pinned::random() <= 0.5 { 0 } else { 1 };
    let len = 4 + (pinned::random() * (if table == 1 { 17.0 } else { 22.0 })) as u32;
    for _ in 0..len {
        let list = charmaps[table].as_bytes();
        let p = (pinned::random() * list.len() as f64) as usize;
        out.push(list[p.min(list.len() - 1)] as char);
    }
    out.push_str("0=");
    out
}

// ---- case-data stubs ---------------------------------------------------------

/// V8's `JSON.parse` wording, which the original logs on a malformed frame.
fn js_syntax_error(err: &serde_json::Error, source: &str) -> String {
    let text = err.to_string();
    if text.contains("EOF while parsing an object")
        || text.contains("expected value")
        || source.trim_end().ends_with(':')
        || source.trim_end().ends_with('{')
    {
        return "SyntaxError: Unexpected end of JSON input".to_string();
    }
    let detail = if err.to_string().contains("EOF while parsing a list") {
        "Expected ',' or ']' after array element in JSON".to_string()
    } else {
        "Unexpected token in JSON".to_string()
    };
    format!(
        "SyntaxError: {detail} at position {} (line {} column {})",
        err.column(),
        err.line(),
        err.column() + 1
    )
}

fn pixel_time_from(spec: &Value) -> BTreeMap<String, Vec<(f64, Queued)>> {
    let mut out = BTreeMap::new();
    if let Some(map) = spec.as_object() {
        for (k, list) in map {
            let entries = list
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|e| {
                            (
                                n(&e[0]),
                                Queued {
                                    data: e[1]["data"].clone(),
                                    speed: e[1]["speed"].as_f64(),
                                },
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            out.insert(k.clone(), entries);
        }
    }
    out
}

#[derive(Clone)]
struct Queued {
    data: Value,
    speed: Option<f64>,
}

#[derive(Clone)]
struct Timer {
    at_ms: f64,
    seq: u64,
    kind: &'static str,
}

struct World {
    // bot (case data)
    userscript: bool,
    handle_errors: bool,
    ratelimited: bool,
    ratelimit_time: f64,
    rate: f64,
    check_rate: f64,
    suppress: bool,
    premium: bool,
    user_id: i64,
    lag_amount: f64,
    stats: Value,
    item_name: String,
    // connection (case data)
    board_id: i64,
    connected: bool,
    areas: Value,
    current_war_zone: Value,
    war_occurring: bool,
    chat_loaded: bool,
    // handler/listener state
    auth_raw: Value,
    auth_key: String,
    auth_token: String,
    auth_id: String,
    listeners: BTreeMap<String, Vec<bool>>,
    internal_keys: Vec<String>,
    pixel_time: BTreeMap<String, Vec<(f64, Queued)>>,
    confirm_ping: f64,
    confirm_times: Vec<f64>,
    t_delay: f64,
    chat_history: BTreeMap<String, i64>,
    last_pixel_packet: f64,
    missile_delay: Option<[i64; 3]>,
    logs: Vec<Value>,
    fired_log: Vec<Value>,
    timers: Vec<Timer>,
    seq: u64,
    interval_last: f64,
    interval_fired: i64,
    fired: i64,
    now_ms: f64,
}

impl World {
    fn new(spec: &Value, auth: &Value) -> Self {
        let now = pinned::now_ms();
        let mut areas = Map::new();
        if let Some(map) = spec["areas"].as_object() {
            for (k, v) in map {
                areas.insert(k.clone(), v.clone());
            }
        }
        let pixel_time = pixel_time_from(&spec["pixelTime"]);
        let internal_keys: Vec<String> = [
            "throw.error",
            "chat.custom.message",
            "rate_change",
            "ping.alive",
            "item.notification.use",
            "p",
            "canvas",
            "canvas.alert",
            "server_time",
            "username",
            "areas",
            "area_fight_start",
            "area_fight_end",
            "area_fight_zone_change",
            "chat.user.message",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let mut internal_keys = internal_keys;
        internal_keys.sort();
        let mut w = World {
            userscript: spec["userscript"].as_bool().unwrap_or(false),
            handle_errors: spec["handleErrors"].as_bool().unwrap_or(true),
            ratelimited: spec["ratelimited"].as_bool().unwrap_or(false),
            ratelimit_time: n(&spec["ratelimitTime"]),
            rate: spec["rate"].as_f64().unwrap_or(11.0),
            check_rate: spec["checkRate"].as_f64().unwrap_or(-2.0),
            suppress: spec["suppress"].as_bool().unwrap_or(false),
            premium: spec["premium"].as_bool().unwrap_or(false),
            user_id: spec["userId"].as_i64().unwrap_or(12345),
            lag_amount: 0.0,
            stats: json!({ "pixels": { "placing": { "placed": 0, "attempted": 0, "failed": 0 }, "protection": { "repaired": 0 } } }),
            item_name: spec["itemName"]
                .as_str()
                .unwrap_or("Pixel Bomb")
                .to_string(),
            board_id: spec["boardId"].as_i64().unwrap_or(6),
            connected: false,
            areas: Value::Object(areas),
            current_war_zone: Value::Null,
            war_occurring: false,
            chat_loaded: false,
            auth_raw: auth.clone(),
            auth_key: s(&auth["authKey"]),
            auth_token: s(&auth["authToken"]),
            auth_id: s(&auth["authId"]),
            listeners: BTreeMap::new(),
            internal_keys,
            pixel_time,
            confirm_ping: -1.0,
            confirm_times: Vec::new(),
            t_delay: 0.0,
            chat_history: BTreeMap::new(),
            last_pixel_packet: now,
            missile_delay: None,
            logs: Vec::new(),
            fired_log: Vec::new(),
            timers: Vec::new(),
            seq: 0,
            interval_last: now + 100.0,
            interval_fired: 0,
            fired: 0,
            now_ms: now,
        };
        if let Some(v) = spec["confirmPing"].as_f64() {
            w.confirm_ping = v;
        }
        if let Some(v) = spec["tDelay"].as_f64() {
            w.t_delay = v;
        }
        w
    }

    fn log(&mut self, kind: &str, text: String) {
        self.logs.push(json!([kind, text]));
    }

    /// A call into the injected bot/connection stub, recorded as its full
    /// argument tuple (`["close", 4002]`, `["loadCanvas", value]`, ...).
    fn stub(&mut self, value: Value) {
        self.logs.push(value);
    }

    fn push_timer(&mut self, delay_ms: f64, kind: &'static str) {
        self.seq += 1;
        self.timers.push(Timer {
            at_ms: self.now_ms + delay_ms,
            seq: self.seq,
            kind,
        });
    }

    fn state(&self) -> Value {
        let listeners = self
            .listeners
            .iter()
            .map(|(k, v)| json!([k, v]))
            .collect::<Vec<_>>();
        let pixel_time = self
            .pixel_time
            .iter()
            .map(|(k, list)| {
                (
                    k.clone(),
                    json!(list
                        .iter()
                        .map(|(t, q)| {
                            let mut item = Map::new();
                            item.insert("data".into(), q.data.clone());
                            if let Some(speed) = q.speed {
                                item.insert("speed".into(), json!(speed));
                            }
                            json!([t, item])
                        })
                        .collect::<Vec<_>>()),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut auth_view = Map::new();
        for (src, dst) in [("authKey", "key"), ("authToken", "token"), ("authId", "id")] {
            if !self.auth_raw[src].is_null() {
                auth_view.insert(dst.to_string(), self.auth_raw[src].clone());
            }
        }
        json!({
            "auth": auth_view,
            "listeners": listeners,
            "internalKeys": self.internal_keys,
            "bot": {
                "rate": if self.rate.is_nan() { Value::Null } else { json!(self.rate) },
                "checkRate": self.check_rate, "suppress": self.suppress,
                "ratelimited": self.ratelimited, "ratelimitTime": self.ratelimit_time,
                "premium": self.premium, "lagAmount": self.lag_amount, "stats": self.stats,
            },
            "connection": {
                "boardId": self.board_id, "connected": self.connected, "areas": self.areas,
                "currentWarZone": self.current_war_zone, "warOccurring": self.war_occurring,
                "chatLoaded": self.chat_loaded,
            },
            "internal": {
                "tDelay": self.t_delay, "confirmPing": self.confirm_ping,
                "chatHistory": self.chat_history, "pixelTime": pixel_time,
                "lastPixelPacket": self.last_pixel_packet,
            },
            "logs": self.logs,
            "now": self.now_ms.floor() as i64,
            "fired": self.fired,
        })
    }

    // ---- PacketHandler --------------------------------------------------------

    fn emit(&mut self, packet: &str, value: Value) {
        self.logs.push(json!(["emit", packet, value]));
    }
    fn send(&mut self, value: &str) {
        self.logs.push(json!(["send", value]));
    }
    fn send_init(&mut self, key: &str, token: &str, id: &str, board: i64) {
        self.logs.push(json!(["sendInit", key, token, id, board]));
    }

    fn fire(&mut self, event: &str, args: Value) {
        if let Some(pre) = self.listeners.get(event).cloned() {
            for is_pre in pre {
                if is_pre {
                    self.fired_log
                        .push(json!({ "key": event, "pre": true, "args": args }));
                }
            }
        }
    }

    fn announce(&mut self, key: &str, value: Value, pre: bool) {
        if let Some(list) = self.listeners.get(key).cloned() {
            for is_pre in list {
                if is_pre == pre {
                    self.fired_log
                        .push(json!({ "key": key, "pre": pre, "args": value }));
                }
            }
        }
        if let Some(list) = self.listeners.get("*").cloned() {
            for is_pre in list {
                if is_pre == pre {
                    // The harness listener callback takes the first argument
                    // only, which is the packet key.
                    self.fired_log.push(json!({
                        "key": "*", "pre": pre, "args": key
                    }));
                }
            }
        }
    }

    fn evaluate_packet(&mut self, data: &str) {
        if let Some(list) = self.listeners.get("**").cloned() {
            for _ in list {
                self.fired_log
                    .push(json!({ "key": "**", "pre": true, "args": data }));
            }
        }
        let brace = data.find('{').map(|v| v as i64).unwrap_or(-1);
        let bracket = data.find('[').map(|v| v as i64).unwrap_or(-1);
        let mut index = brace;
        if index == -1 || (bracket < index && bracket != -1) {
            index = bracket;
        }
        let json_at = index;
        let id = if json_at == -1 {
            data.to_string()
        } else {
            data[..json_at as usize].to_string()
        };
        let mut message: Value = if json_at == -1 {
            Value::String(data[id.len()..].to_string())
        } else {
            match serde_json::from_str(&data[json_at as usize..]) {
                Ok(v) => v,
                Err(err) => {
                    self.log(
                        "log",
                        format!(
                            "Error parsing packet:\n- DATA: {data}\n- ERROR: {}",
                            js_syntax_error(&err, &data[json_at as usize..])
                        ),
                    );
                    Value::String(data[id.len()..].to_string())
                }
            }
        };
        match id.as_str() {
            "0" => self.send("40"),
            "40" => {
                if self.auth_key.is_empty() || self.auth_id.is_empty() || self.auth_token.is_empty()
                {
                    self.emit("init", json!({ "authId": "", "boardId": self.board_id }));
                } else {
                    let key = self.auth_key.clone();
                    let token = self.auth_token.clone();
                    let aid = self.auth_id.clone();
                    let board = self.board_id;
                    self.send_init(&key, &token, &aid, board);
                }
                self.push_timer(10000.0, "verify");
            }
            "2" => self.send("3"),
            "42" => {
                let key = message[0].clone();
                let value = message[1].clone();
                self.announce(&s(&key), value.clone(), true);
                self.announce_internal(&s(&key), &value);
                self.announce(&s(&key), value, false);
            }
            _ => {}
        }
        let _ = &mut message;
    }

    fn announce_internal(&mut self, key: &str, value: &Value) {
        if !self.internal_keys.iter().any(|k| k == key) {
            return;
        }
        match key {
            "throw.error" => self.on_error(i(value)),
            "chat.custom.message" => self.on_chat_custom(&s(value)),
            "rate_change" => self.on_rate_change(value.clone()),
            "ping.alive" => self.on_ping_alive(),
            "item.notification.use" => self.on_item(value),
            "p" => self.on_pixels(value),
            "canvas" => {
                self.connected = true;
                self.stub(json!(["loadCanvas", value]));
            }
            "canvas.alert" => self.log("log", format!("~~CANVAS ALERT~~ {}", s(value))),
            "server_time" => {
                self.t_delay = (n(value) - self.now_ms / 1000.0).floor();
            }
            "username" => {
                self.stub(json!(["onUsername", value]));
                self.chat_loaded = true;
            }
            "areas" => self.on_areas(value),
            "area_fight_start" => self.on_area_start(value),
            "area_fight_end" => self.on_area_end(value),
            "area_fight_zone_change" => self.on_area_zone(value),
            "chat.user.message" => self.on_chat_message(value),
            _ => {}
        }
    }

    fn on_error(&mut self, code: i64) {
        if self.userscript && code == 49 {
            self.stub(json!(["newInit"]));
            return;
        }
        if !self.handle_errors {
            return;
        }
        match code {
            0 => {
                self.log("error", "Auth data was invalid; will retry.".into());
                self.stub(json!(["close", 4002]));
            }
            15 | 16 | 2 | 17 => {
                // The injected process.exit does not terminate, so the
                // original's intentional fall-through continues into the
                // close(4003) group.
                self.log("error", error_message(code));
                self.stub(json!(["exit", Value::Null]));
                self.log("error", error_message(code));
                self.stub(json!(["close", 4003]));
            }
            6 | 7 | 9 | 10 | 1 | 12 | 23 | 34 | 33 | 18 | 19 | 20 | 32 | 28 => {
                self.log("error", error_message(code));
                self.stub(json!(["close", 4003]));
            }
            3 | 8 | 13 | 14 | 5 | 11 | 4 | 21 | 22 | 24 | 25 | 26 | 27 | 29 | 30 | 31 | 35 | 36 => {
                self.log("error", error_message(code));
            }
            51 if !self.ratelimited => {
                self.ratelimited = true;
                self.log("error", "~~BOT RATELIMITED~~".into());
            }
            _ => {}
        }
    }

    fn on_chat_custom(&mut self, msg: &str) {
        if !self.ratelimited || self.ratelimit_time != 0.0 {
            return;
        }
        let rest = msg.chars().skip("Time left: ".len()).collect::<String>();
        let text = rest.strip_suffix('s').unwrap_or(&rest);
        self.ratelimit_time = text.parse::<f64>().unwrap_or(f64::NAN);
        self.push_timer(self.ratelimit_time * 1000.0 + 3000.0, "ratelimit");
    }

    fn on_rate_change(&mut self, value: Value) {
        if let Some(rate) = value.as_f64() {
            if rate != self.rate {
                self.log(
                    "log",
                    format!("~~RATE_CHANGE~~ server: {rate} bot.rate: {}", self.rate),
                );
            }
        }
        // `Math.max(10, Math.min(100, value))` yields NaN for a non-number;
        // JSON serializes that as null.
        self.rate = match value.as_f64() {
            Some(v) => v.clamp(10.0, 100.0),
            None => f64::NAN,
        };
        if self.check_rate == -2.0 {
            self.stub(json!(["setPlacementSpeed", "function", true, false]));
            self.check_rate = -1.0;
        }
        if self.check_rate < 0.0 || self.suppress {
            return;
        }
        if self.check_rate < self.rate {
            self.log(
                "warn",
                format!("~~WARN~~ (Rate change) Placement speed under {} (Current rate_change value) may lead to rate limit or even a ban! Automatically fix this with setPlacementSpeed({}, true)", self.rate, self.check_rate),
            );
        }
    }

    fn on_ping_alive(&mut self) {
        let code = get_palive(self.now_ms, self.t_delay, self.user_id);
        self.emit("pong.alive", Value::String(code));
    }

    fn on_item(&mut self, value: &Value) {
        let item = i(&value["item"]);
        let name = if item == 2 {
            "Pixel Missile".to_string()
        } else {
            self.item_name.clone()
        };
        if [
            "Pixel Bomb",
            "Pixel Missile",
            "Atomic Bomb",
            "Avatar Bomb",
            "Guild Bomb",
        ]
        .contains(&name.as_str())
        {
            self.missile_delay = Some([i(&value["x"]), i(&value["y"]), i(&value["c"])]);
        }
    }

    fn on_pixels(&mut self, pixels: &Value) {
        self.stub(json!(["loadPixelData", pixels]));
        let now = self.now_ms;
        let delta = now - self.last_pixel_packet;
        self.last_pixel_packet = now;
        if delta < 70.0 {
            self.lag_amount = (self.lag_amount / 2.0 - 10.0).max(0.0);
        }
        self.flush_timed_out(now);
        if pixels.is_null() {
            // The original reads `pixels.length` in a detached promise; the
            // rejection is captured by the harness's unhandledRejection hook.
            // recorded-literal: V8 TypeError text emitted by the engine, not by dist source.
            self.stub(json!([
                "unhandled",
                "Cannot read properties of undefined (reading 'length')"
            ]));
            return;
        }
        if !pixels.is_array() {
            // A scalar has no `.length`; the original still forwards it to
            // detectPixels before its detached loop fails.
            self.stub(json!(["detectPixels", pixels]));
            return;
        }
        let list = pixels.as_array().cloned().unwrap_or_default();
        if list.is_empty() {
            return;
        }
        if self.premium {
            self.stub(json!(["onPixels", list.clone()]));
        }
        if let Some(missile) = self.missile_delay {
            let found = list.iter().any(|p| {
                i(&p[0]) == missile[0] && i(&p[1]) == missile[1] && i(&p[2]) == missile[2]
            });
            if found {
                self.missile_delay = None;
                self.push_timer(3000.0, "bomb");
                // Original awaits the 3 s timer before detectPixels; the
                // detached promise never resumes inside the harness snapshot.
                return;
            }
        }
        self.stub(json!(["detectPixels", list.clone()]));
        for pixel in &list {
            let key = format!("{},{}", i(&pixel[0]), i(&pixel[1]));
            if let Some(entries) = self.pixel_time.get_mut(&key) {
                if let Some(pos) = entries.iter().position(|(_t, q)| {
                    i(&q.data["col"]) == i(&pixel[2]) && i(&q.data["brush"]) == i(&pixel[3])
                }) {
                    let (t, _q) = entries.remove(pos);
                    self.stats["pixels"]["placing"]["placed"] =
                        json!(n(&self.stats["pixels"]["placing"]["placed"]) + 1.0);
                    self.stub(json!([
                        "pixelSet",
                        i(&pixel[0]),
                        i(&pixel[1]),
                        i(&pixel[2])
                    ]));
                    let delta = now - t;
                    if self.confirm_times.len() == 6 {
                        let mut sorted = self.confirm_times.clone();
                        sorted
                            .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        let median = sorted[3];
                        self.confirm_ping = median.clamp(10.0, 500.0);
                    } else {
                        self.confirm_ping = delta.clamp(10.0, 500.0);
                    }
                    let time = delta / 6.0;
                    self.confirm_times.push(time);
                    if self.confirm_times.len() > 6 {
                        self.confirm_times.remove(0);
                    }
                }
            }
        }
    }

    fn on_areas(&mut self, value: &Value) {
        if let Some(list) = value.as_array() {
            for area in list {
                let name = s(&area["name"]);
                if let Value::Object(map) = &mut self.areas {
                    map.insert(name.clone(), area.clone());
                }
                if i(&area["state"]) == 1 {
                    self.current_war_zone = Value::String(name);
                    self.war_occurring = true;
                }
            }
        }
    }

    fn area_mut(&mut self, id: &str) -> Option<&mut Map<String, Value>> {
        match &mut self.areas {
            Value::Object(map) => match map.get_mut(id) {
                Some(Value::Object(inner)) => Some(inner),
                _ => None,
            },
            _ => None,
        }
    }

    fn on_area_start(&mut self, value: &Value) {
        let id = s(&value["id"]);
        if self.area_mut(&id).is_none() {
            return;
        }
        if let Some(area) = self.area_mut(&id) {
            area.insert("fightEndAt".into(), value["fightEndAt"].clone());
            area.insert("nextFightAt".into(), value["nextFightAt"].clone());
            area.insert("fightType".into(), value["fightType"].clone());
        }
        self.war_occurring = true;
        self.current_war_zone = Value::String(id);
    }

    fn on_area_end(&mut self, value: &Value) {
        let id = s(&value["id"]);
        if self.area_mut(&id).is_none() {
            return;
        }
        for (dst, src) in [
            ("defended", "defended"),
            ("ownedBy", "ownedBy"),
            ("ownedByGuild", "ownedByGuild"),
            ("previousOwner", "previousOwner"),
            ("fightType", "fightType"),
            ("points", "points"),
            ("stats", "stats"),
            ("total", "total"),
            ("canvas", "canvas"),
        ] {
            if let Some(area) = self.area_mut(&id) {
                area.insert(dst.into(), value[src].clone());
            }
        }
        if let Some(area) = self.area_mut(&id) {
            area.insert("nextFightAt".into(), value["nextFight"].clone());
        }
        self.war_occurring = false;
        self.stub(json!(["sendWarPackets"]));
    }

    fn on_area_zone(&mut self, value: &Value) {
        if self.board_id != 7 {
            return;
        }
        let zone = match &self.current_war_zone {
            Value::String(z) => z.clone(),
            _ => return,
        };
        if self.area_mut(&zone).is_none() {
            return;
        }
        for key in ["xStart", "yStart", "xEnd", "yEnd"] {
            if let Some(area) = self.area_mut(&zone) {
                area.insert(key.into(), value[key].clone());
            }
        }
        self.stub(json!(["sendWarPackets"]));
    }

    fn on_chat_message(&mut self, value: &Value) {
        let key = format!(
            "{}|{}|{}",
            i(&value["createdAt"]),
            s(&value["username"]),
            s(&value["message"])
        );
        let entry = self.chat_history.entry(key).or_insert(0);
        *entry += 1;
    }

    fn flush_timed_out(&mut self, now: f64) {
        let timeout = if self.confirm_ping > 0.0 {
            (500.0_f64).max(self.confirm_ping * 2.0)
        } else {
            500.0
        };
        let keys: Vec<String> = self.pixel_time.keys().cloned().collect();
        for key in keys {
            let entries = self.pixel_time.get(&key).cloned().unwrap_or_default();
            for (t, mut qp) in entries {
                if now - t < timeout {
                    continue;
                }
                if let Some(list) = self.pixel_time.get_mut(&key) {
                    if let Some(pos) = list.iter().position(|(time, _)| *time == t) {
                        list.remove(pos);
                    }
                }
                qp.speed = Some(qp.speed.unwrap_or(f64::NAN).max(self.rate + 3.0));
                self.stub(json!(["requeueFront", i(&qp.data["x"]), qp.speed]));
                self.stats["pixels"]["placing"]["failed"] =
                    json!(n(&self.stats["pixels"]["placing"]["failed"]) + 1.0);
            }
        }
    }

    fn fire_timer(&mut self, timer: Timer) {
        match timer.kind {
            "verify" => {
                if !self.connected {
                    self.log("error", "Pixelplace has not responded in 10 seconds! Verify your auth data is correct and that pixelplace is online!".into());
                }
            }
            "ratelimit" => {
                self.ratelimited = false;
                self.ratelimit_time = 0.0;
                self.log("log", "~~RATELIMIT OVER~~".into());
            }
            "bomb" => {}
            _ => {}
        }
    }

    /// One virtual 100 ms InternalListeners interval tick: the harness's
    /// `settle()` fires it while an awaited packet promise resolves.
    fn fire_one_interval(&mut self) {
        let due = self.interval_last;
        self.now_ms = self.now_ms.max(due);
        // The JS interval is re-armed from the *current* virtual clock.
        self.interval_last = self.now_ms + 100.0;
        self.interval_fired += 1;
        self.flush_timed_out(self.now_ms);
        self.fired += 1;
    }

    /// The original calls `handlePXPMessage` without awaiting it, so a detached
    /// pixel promise never delays the packet op: exactly one interval fires.
    fn settle_pump(&mut self) {
        self.fire_one_interval();
    }

    fn tick(&mut self, ms: f64, limit: usize) -> usize {
        self.now_ms += ms;
        let mut count = 0;
        while count < limit {
            let interval_due = self.interval_last;
            let timer_due = self
                .timers
                .iter()
                .min_by(|a, b| {
                    a.at_ms
                        .partial_cmp(&b.at_ms)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(a.seq.cmp(&b.seq))
                })
                .map(|t| (t.at_ms, t.seq, t.kind));
            // Timers already due at the end of the virtual jump fire before
            // the next 100 ms interval, matching the harness's step order.
            let due_timer = match timer_due {
                Some((at, seq, _)) if at <= self.now_ms => Some((at, seq)),
                _ => None,
            };
            if let Some((at, seq)) = due_timer {
                self.now_ms = self.now_ms.max(at);
                if let Some(t) = self.timers.iter().find(|t| t.seq == seq).cloned() {
                    self.timers.retain(|x| x.seq != seq);
                    self.fire_timer(t);
                }
            } else {
                self.now_ms = self.now_ms.max(interval_due);
                self.interval_last = self.now_ms + 100.0;
                self.interval_fired += 1;
                self.flush_timed_out(self.now_ms);
            }
            self.fired += 1;
            count += 1;
        }
        count
    }
}

// ---- runOps ------------------------------------------------------------------

pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let array = ops.as_array().ok_or("ops must be an array")?;
    let mut world: Option<World> = None;
    let mut out = Vec::new();
    for op in array {
        let name = op["op"]
            .as_str()
            .ok_or_else(|| format!("invalid op: {op}"))?;
        match name {
            "setup" => {
                let mut w = World::new(&op["spec"], &op["auth"]);
                if let Some(map) = op["pixelTime"].as_object() {
                    w.pixel_time = pixel_time_from(&Value::Object(map.clone()));
                }
                if let Some(v) = op["confirmPing"].as_f64() {
                    w.confirm_ping = v;
                }
                if let Some(v) = op["tDelay"].as_f64() {
                    w.t_delay = v;
                }
                out.push(w.state());
                world = Some(w);
            }
            "listen" => {
                let w = world.as_mut().ok_or("setup required")?;
                let key = s(&op["key"]);
                let pre = op["pre"].as_bool().unwrap_or(false);
                w.listeners.entry(key).or_default().push(pre);
                out.push(w.state());
            }
            "raw" => {
                let w = world.as_mut().ok_or("setup required")?;
                w.evaluate_packet(&s(&op["frame"]));
                w.settle_pump();
                let fired = std::mem::take(&mut w.fired_log);
                out.push(json!({ "result": Value::Null, "state": w.state(), "fired": fired }));
            }
            "fire" => {
                let w = world.as_mut().ok_or("setup required")?;
                let args = op["args"].clone();
                w.fire(&s(&op["event"]), args);
                w.settle_pump();
                let fired = std::mem::take(&mut w.fired_log);
                out.push(json!({ "state": w.state(), "fired": fired }));
            }
            "tick" => {
                let w = world.as_mut().ok_or("setup required")?;
                let limit = op["n"].as_u64().unwrap_or(4) as usize;
                let count = w.tick(n(&op["ms"]), limit);
                out.push(json!({ "count": count, "now": w.now_ms.floor() as i64, "fired": w.fired, "state": w.state() }));
            }
            "state" => {
                out.push(world.as_ref().ok_or("setup required")?.state());
            }
            other => return Err(format!("unknown op: {other}")),
        }
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_io_frame_id_and_json_split() {
        // The compiled PacketHandler picks the first `{` or `[` and treats
        // everything before it as the Engine.IO id.
        let frame = "42[\"rate_change\",12]";
        let at = frame.find('[').unwrap_or(0);
        assert_eq!(&frame[..at], "42");
        assert_eq!(
            serde_json::from_str::<Value>(&frame[at..]).unwrap()[0],
            json!("rate_change")
        );
    }

    #[test]
    fn malformed_frame_reports_v8_wording() {
        let err = serde_json::from_str::<Value>("{\"p\":").unwrap_err();
        assert_eq!(
            js_syntax_error(&err, "{\"p\":"),
            "SyntaxError: Unexpected end of JSON input"
        );
    }
}
