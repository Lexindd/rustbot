//! Pure port of `pxpbot/resources/app/dist/util/data`.
//!
//! The JS unit exports objects and classes, so recording goes through the
//! `rust/record-harness-data` shim. `run_ops` mirrors that shim op for op.

#![forbid(unsafe_code)]

mod modes;
mod pinned;

use modes::{base, base_with_opts, config};
use serde_json::{json, Value};

pub type Coord = Vec<f64>;

#[derive(Clone, Default)]
pub struct Pixels {
    pub width: i64,
    pub height: i64,
    pub pixels: Vec<Vec<f64>>,
}

#[derive(Clone, Default)]
pub struct ConfigOpts {
    /// JSON key order of the `opts` object; setters writing the same field must
    /// be applied in this order (ADR-027).
    pub order: Vec<String>,
    pub center: Option<(f64, f64)>,
    pub degrees: Option<f64>,
    pub radians: Option<f64>,
    pub percent: Option<f64>,
    pub amount: Option<f64>,
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub remove: Option<bool>,
    pub every: Option<f64>,
    pub vertical: bool,
}

// ---- enums (name, value) in the compiled object's insertion order ------------

type EnumDef = &'static [(&'static str, i64)];

const COLOR: EnumDef = &[
    ("WHITE", 0),
    ("LIGHT_GRAY", 1),
    ("A_BIT_LIGHT_GRAY", 60),
    ("GRAY", 2),
    ("DARK_GRAY", 3),
    ("A_BIT_DARKER_GRAY", 61),
    ("DARKER_GRAY", 4),
    ("EVEN_DARKER_GRAY", 62),
    ("BLACK", 5),
    ("DARK_BLUE_GREEN", 39),
    ("DARKER_GREEN", 6),
    ("DARK_GREEN", 49),
    ("GRAY_GREEN", 40),
    ("CYAN_GREEN", 7),
    ("GREEN", 8),
    ("LIGHT_GREEN", 9),
    ("LIGHTER_GREEN", 10),
    ("NEON_GREEN", 51),
    ("PALE_GREEN", 50),
    ("LIME_YELLOW", 58),
    ("YELLOW_GREEN", 41),
    ("YELLOW", 11),
    ("DARK_YELLOW", 12),
    ("YELLOW_ORANGE", 13),
    ("LIGHTER_ORANGE", 14),
    ("LIGHT_ORANGE", 42),
    ("ORANGE", 21),
    ("WEIRD_ORANGE", 52),
    ("BROWN_ORANGE", 57),
    ("RED", 20),
    ("CARMINE", 43),
    ("LIGHT_RED", 44),
    ("DARK_RED", 19),
    ("DARKER_RED", 18),
    ("SUNBURN_TAN", 23),
    ("LIGHT_BROWN", 15),
    ("DARK_BROWN", 17),
    ("BROWN", 16),
    ("GOLDEN_BROWN", 22),
    ("TAN", 24),
    ("LIGHT_TAN", 25),
    ("PINK", 26),
    ("PINK_IN_A_DIFFERENT_FONT", 54),
    ("LIGHTER_PURPLE", 27),
    ("LIGHT_PURPLE", 45),
    ("MAGENTA", 28),
    ("GRAYISH_MAROONISH_RASPBERRISH_BROWN", 53),
    ("DARK_PURPLE", 29),
    ("DARKER_PURPLE", 46),
    ("EVEN_DARKER_PURPLE", 63),
    ("WHAT_THE_FUCK_DARKER_PURPLE", 55),
    ("ANOTHER_FUCKING_PURPLE", 56),
    ("DARKER_BLUE", 31),
    ("PURPLE", 30),
    ("DARK_BLUE", 32),
    ("BLUE", 33),
    ("DARK_TEAL", 47),
    ("GRAY_BLUE", 34),
    ("SKY_BLUE", 35),
    ("TEAL", 36),
    ("LIGHT", 37),
    ("CYAN", 38),
    ("NAVY_BLUE", 59),
    ("BLUE_GREEN_WHITE", 48),
    ("OCEAN", 65535),
];
const BOARD_TEMPLATE: EnumDef = &[
    ("BLANK", 0),
    ("PIXEL_WORLD_WAR", 1),
    ("WORLD_WAR_NO_BORDERS", 2),
    ("USA", 3),
    ("MEXICO", 4),
    ("CHINA", 5),
    ("RUSSIA", 6),
];
const BRUSH_TYPES: EnumDef = &[("NORMAL", 1), ("PROTECT", 2), ("REPLACE", 3), ("FILL", 4)];
const QUEUE_SIDE: EnumDef = &[("FRONT", 0), ("BACK", 1)];
const PP_ERROR: EnumDef = &[
    ("LOGGED_OUT", 0),
    ("SESSION_EXPIRE", 1),
    ("SELECT_USERNAME", 2),
    ("INVALID_COLOR", 3),
    ("PREMIUM_COLOR", 4),
    ("INVALID_COORDINATES", 5),
    ("CANVAS_DISABLED", 6),
    ("PREMIUM_ENDED_CANVAS", 7),
    ("COOLDOWN", 8),
    ("PRIVATE_CANVAS", 9),
    ("NEED_CANVAS_APPROVAL", 10),
    ("PLACING_TOO_FAST", 11),
    ("CANVAS_TERMINATED", 12),
    ("ERROR_CANVAS_DATA", 13),
    ("ERROR_CANVAS_ACCESS_DATA", 14),
    ("TOO_MANY_INSTANCES", 15),
    ("TOO_MANY_USERS_INTERNET", 16),
    ("PIXELPLACE_DISABLED", 17),
    ("SERVER_FULL", 18),
    ("RELOADING", 19),
    ("ACCOUNT_DISABLED", 20),
    ("PREMIUM_ISLAND_MESSAGE", 21),
    ("USER_OFFLINE", 22),
    ("SERVERS_FULL_AGAIN", 23),
    ("NEED_TO_BE_CONNECTED", 24),
    ("MESSAGES_TOO_FAST", 25),
    ("ACCOUNT_SUSPENDED_FROM_CHAT", 26),
    ("ACCOUNT_BANNED_FROM_CHAT", 27),
    ("NEED_USERNAME", 28),
    ("CANT_SEND_COMMANDS", 29),
    ("NEED_JOIN_GUILD", 30),
    ("NEED_PREMIUM", 31),
    ("PAINTING_ARCHIVED", 32),
    ("SERVERS_FULL_LIMITED_PER_USER", 33),
    ("SERVERS_FULL_LIMITED_PER_INTERNET", 34),
    ("GUILD_DISBANDED", 35),
    ("KICKED_FROM_GUILD", 36),
    ("RELOAD_PAGE", 39),
    ("INVALID_AUTH", 49),
    ("TOO_MANY_PACKETS", 50),
    ("RATELIMITED", 51),
];
const STAT_TYPE: EnumDef = &[
    ("TIME", 0),
    ("PLACED", 1),
    ("ATTEMPTED", 2),
    ("FAILED", 3),
    ("RATE", 4),
    ("CONT_RATE", 5),
    ("PING", 6),
    ("LAG", 7),
    ("LOAD", 8),
    ("SLOWDOWN", 9),
    ("IMAGES", 10),
    ("TEXT", 11),
    ("LINES", 12),
    ("ANIMATIONS", 13),
    ("PROTECTED", 14),
    ("REPAIRED", 15),
    ("SOCKET", 16),
    ("ERRORS", 17),
];

fn enum_def(name: &str) -> Option<EnumDef> {
    match name {
        "Color" => Some(COLOR),
        "BoardTemplate" => Some(BOARD_TEMPLATE),
        "BrushTypes" => Some(BRUSH_TYPES),
        "QueueSide" => Some(QUEUE_SIDE),
        "PPError" => Some(PP_ERROR),
        "StatType" => Some(STAT_TYPE),
        _ => None,
    }
}

fn enum_value(def: EnumDef, key: &str) -> Option<i64> {
    def.iter().find(|(name, _)| *name == key).map(|(_, v)| *v)
}

fn enum_name(def: EnumDef, value: i64) -> Option<&'static str> {
    def.iter().find(|(_, v)| *v == value).map(|(name, _)| *name)
}

/// JS `Object.keys` on a numeric enum: integer-like reverse keys first in
/// numeric order, then the forward names in insertion order.
fn enum_keys(def: EnumDef) -> Vec<Value> {
    let mut values: Vec<i64> = def.iter().map(|(_, v)| *v).collect();
    values.sort_unstable();
    let mut out: Vec<Value> = values.into_iter().map(|v| json!(v.to_string())).collect();
    out.extend(def.iter().map(|(name, _)| json!(*name)));
    out
}

// ---- ErrorMessages ----------------------------------------------------------

const ERROR_MESSAGES: [Option<&str>; 52] = [
    Some("You need to login on pixelplace.io first. Create an account, it's free!"),
    Some("Your session expired, please refresh the page"),
    Some("You need to create a username first"),
    Some("Color not found"),
    Some("This color is only available to premium subscribers"),
    Some("Wrong coordinates"),
    Some("This canvas has been temporarily disabled because its owner used premium settings on it and his membership has expired. Please wait for the owner to renew his premium membership or to revert canvas settings to non premium ones"),
    Some("Your premium membership has expired and this canvas is using premium settings. To continue, please renew your membership or revert canvas settings back to non premium ones"),
    Some("Please wait until the end of your cooldown"),
    Some("This canvas is private, you can't draw on it"),
    Some("To be able to place pixels on this canvas, you have to request approval from the owner"),
    Some("You are placing pixels too fast, please slow down"),
    Some("This canvas is terminated"),
    Some("Error while getting canvas data"),
    Some("Error while getting canvas access data"),
    Some("You have too many instances of pixelplace.io opened, please close some windows/tabs. If you are using a proxy or shared connection, you may need to switch to a private one"),
    Some("Too many users share your internet connection. If you are using a proxy or shared connection, you may need to switch to a private one or another proxy location"),
    Some("Pixelplace.io has been disabled for your internet connection (are you  using a proxy ?)"),
    Some("Server is full, please try again later"),
    Some("Reloading.."),
    Some("Your account has been temporarily disabled for placing pixels and/or sending messages too fast, try again in 5 minutes"),
    Some("You need to be a Premium subscriber to draw on Prime Island"),
    Some("User offline"),
    Some("Servers full, please wait"),
    Some("You need to be connected before sending messages"),
    Some("You are sending messages too fast"),
    Some("Your account is still suspended from the chat (temporarily)"),
    Some("Your account is permanently banned from the chat, please contact moderators on discord or support@pixelplace.io if you need help"),
    Some("You need to create a username before sending messages"),
    Some("You are not allowed to send commands"),
    Some("You need to join a Guild first"),
    Some("You need to be a premium subscriber"),
    Some("Painting archived"),
    Some("Servers are full, we are limiting instances of pixelplace.io opened per user, please close some windows/tabs"),
    Some("Servers are full, we are limiting instances of pixelplace.io opened per internet connections, please close some windows/tabs. If you are using a proxy or shared connection, you may need to switch to a private one"),
    Some("Guild leader disbanded guild"),
    Some("Kicked from guild"),
    Some("Disconnect in 4 seconds"),
    None, // 38 is absent in the compiled object
    Some("Disconnect in 4 seconds -- consuming items and stuff"),
    Some("Disconnect in 1 second"),
    Some("Disconnect in 4 seconds"),
    Some("This error tells the website to reload items in 1.5 seconds."),
    Some("Disconnect in 4 seconds with a special error message."),
    Some("Says 'Welcome to Coin Island!' and disconnects you"),
    Some("Says 'Welcome to Tiny Coin Island #1!' and disconnects you"),
    Some("Says 'Welcome to Tiny Coin Island #2!' and disconnects you"),
    Some("Says 'Welcome to Tiny Coin Island #3!' and disconnects you"),
    None, // 48 is absent
    Some("Invalid Auth Id"),
    Some("Too many requests are coming from your internet connection. Please wait a minute and refresh your page. Are you using a proxy or public/shared connection?"),
    Some("Ratelimited"),
];

fn error_message(code: i64) -> Option<&'static str> {
    usize::try_from(code)
        .ok()
        .and_then(|i| ERROR_MESSAGES.get(i).copied().flatten())
}

fn error_message_keys() -> Vec<Value> {
    ERROR_MESSAGES
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.map(|_| json!(i.to_string())))
        .collect()
}

// ---- Statistics -------------------------------------------------------------

fn default_statistics() -> Value {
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
        "socket": { "sent": 0, "received": 0 }
    })
}

fn num(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

/// JS `${number}` for the values these resolvers print.
fn js_number_to_string(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN".to_string()
        } else if n > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    let a = n.abs();
    if !(1e-6..1e21).contains(&a) {
        let s = format!("{n:e}");
        if let Some((mantissa, exp)) = s.split_once('e') {
            let e: i32 = exp.parse().unwrap_or(0);
            return format!("{mantissa}e{}{}", if e >= 0 { "+" } else { "" }, e);
        }
        return s;
    }
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn js_round(x: f64) -> f64 {
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// JS number markers used by the bridge for values JSON cannot carry directly.
fn number_value(n: f64) -> Value {
    if n.is_nan() {
        json!({ "$num": "NaN" })
    } else if n == f64::INFINITY {
        json!({ "$num": "Infinity" })
    } else if n == f64::NEG_INFINITY {
        json!({ "$num": "-Infinity" })
    } else if n == 0.0 && n.is_sign_negative() {
        json!({ "$num": "-0" })
    } else if n.fract() == 0.0 {
        json!(n as i64)
    } else {
        json!(n)
    }
}

/// JS `Number.prototype.toFixed(digits)` for the ranges the resolvers see.
fn js_to_fixed(x: f64, digits: usize) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return js_number_to_string(x);
    }
    let factor = 10f64.powi(digits as i32);
    let scaled = js_round(x.abs() * factor) / factor;
    let signed = if x < 0.0 { -scaled } else { scaled };
    format!("{signed:.digits$}")
}

/// ADR-025: the locale seen while recording was tr-TR (group separator ".");
/// The separator is a parameter, not a hardcoded output string.
fn group_separator(locale: &str) -> char {
    let base = locale.split(['-', '_']).next().unwrap_or("tr");
    match base {
        "en" | "de" => ',',
        "fr" | "tr" | "es" | "it" | "ru" => '.',
        _ => '.',
    }
}

fn decimal_separator(locale: &str) -> char {
    if group_separator(locale) == '.' {
        ','
    } else {
        '.'
    }
}

fn to_locale_string(n: f64, locale: &str) -> String {
    let neg = n < 0.0;
    let a = n.abs();
    let int_part = a.floor() as i128;
    let frac = a - a.floor();
    let mut digits = int_part.to_string();
    let sep = group_separator(locale);
    let mut grouped = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(sep);
        }
        grouped.push(ch);
    }
    digits = grouped;
    if frac > 0.0 {
        let dec = decimal_separator(locale);
        let raw = format!("{frac:.9}");
        let trimmed = raw.trim_end_matches('0');
        digits.push(dec);
        digits.push_str(trimmed);
    }
    if neg {
        format!("-{digits}")
    } else {
        digits
    }
}

fn format_time(ms: f64, locale: &str) -> String {
    let seconds = (ms / 1000.0).floor();
    format!("{}s", to_locale_string(seconds, locale))
}

fn stat_line(op: &Value) -> Result<Value, String> {
    let bot = &op["bot"];
    let stats = if bot["stats"].is_null() {
        default_statistics()
    } else {
        bot["stats"].clone()
    };
    let options = &op["options"];
    let stat_ids = options["stats"]
        .as_array()
        .ok_or("TypeError: options.stats must be an array")?;
    let delimiter = options["delimiter"].as_str().unwrap_or("|");
    let locale = op["locale"].as_str().unwrap_or("tr-TR");
    let placing = &stats["pixels"]["placing"];
    let protection = &stats["pixels"]["protection"];
    let session = &stats["session"];
    let parts: Vec<String> = stat_ids
        .iter()
        .map(|id| {
            let key = num(id) as i64;
            Ok(match key {
                0 => format!("time {}", format_time(num(&session["time"]), locale)),
                1 => format!("placed {}", js_number_to_string(num(&placing["placed"]))),
                2 => format!(
                    "attempts {}",
                    js_number_to_string(num(&placing["attempted"]))
                ),
                3 => format!("fail {}", js_number_to_string(num(&placing["failed"]))),
                4 => format!("rate {}/s", js_to_fixed(num(&placing["per_second"]), 2)),
                5 => format!(
                    "rate_cont {}/s",
                    js_to_fixed(num(&placing["continuous_per_second"]), 2)
                ),
                6 => format!("ping {}ms", js_to_fixed(num(&placing["ping"]), 2)),
                7 => format!("lag {}", js_number_to_string(num(&bot["lagAmount"]))),
                8 => {
                    let pq = &bot["pixelQueue"];
                    let barriers = bot["loadData"]["barriers"].as_array();
                    let reset = num(&bot["loadData"]["reset"]);
                    let draw_idx = (num(&pq["_drawCurrentBarrier"]) as i64 + 1) as usize;
                    let protect_idx = (num(&pq["_protectCurrentBarrier"]) as i64 + 1) as usize;
                    let dbar = barriers
                        .and_then(|a| a.get(draw_idx))
                        .map(num)
                        .unwrap_or(reset);
                    let pbar = barriers
                        .and_then(|a| a.get(protect_idx))
                        .map(num)
                        .unwrap_or(reset);
                    format!(
                        "ldrw {}/{} lprt {}/{}",
                        js_number_to_string(num(&pq["_drawSustainingLoad"])),
                        js_number_to_string(dbar),
                        js_number_to_string(num(&pq["_protectSustainingLoad"])),
                        js_number_to_string(pbar)
                    )
                }
                9 => {
                    let pq = &bot["pixelQueue"];
                    let increases = bot["loadData"]["increases"].as_array();
                    let draw_idx = num(&pq["_drawCurrentBarrier"]) as usize;
                    let protect_idx = num(&pq["_protectCurrentBarrier"]) as usize;
                    let d = increases
                        .and_then(|a| a.get(draw_idx))
                        .map(num)
                        .unwrap_or(f64::NAN);
                    let p = increases
                        .and_then(|a| a.get(protect_idx))
                        .map(num)
                        .unwrap_or(f64::NAN);
                    format!(
                        "sdw {}ms sprt {}ms",
                        js_number_to_string(d),
                        js_number_to_string(p)
                    )
                }
                10 => format!(
                    "img {}/{}",
                    num(&stats["images"]["drawing"]) as i64,
                    num(&stats["images"]["finished"]) as i64
                ),
                11 => format!(
                    "txt {}/{}",
                    num(&stats["text"]["drawing"]) as i64,
                    num(&stats["text"]["finished"]) as i64
                ),
                12 => format!(
                    "lines {}/{}",
                    num(&stats["lines"]["drawing"]) as i64,
                    num(&stats["lines"]["finished"]) as i64
                ),
                13 => format!(
                    "anim {}/{}",
                    num(&stats["animations"]["playing"]) as i64,
                    num(&stats["animations"]["finished"]) as i64
                ),
                14 => format!(
                    "prot {}",
                    js_number_to_string(num(&protection["protected"]))
                ),
                15 => format!("rep {}", js_number_to_string(num(&protection["repaired"]))),
                16 => format!(
                    "sock {}/{}",
                    num(&stats["socket"]["sent"]) as i64,
                    num(&stats["socket"]["received"]) as i64
                ),
                17 => format!("err {}", js_number_to_string(num(&session["errors"]))),
                _ => return Err("TypeError: statResolvers[t] is not a function".to_string()),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!({ "line": parts.join(&format!(" {delimiter} ")), "ticks": 1 }))
}

// ---- op dispatch ------------------------------------------------------------

fn pixels_of(op: &Value) -> Pixels {
    let spec = &op["pixels"];
    let grid = spec["pixels"]
        .as_array()
        .map(|cols| {
            cols.iter()
                .map(|col| {
                    col.as_array()
                        .map(|v| v.iter().map(num).collect())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    Pixels {
        width: num(&spec["width"]) as i64,
        height: num(&spec["height"]) as i64,
        pixels: grid,
    }
}

fn config_opts(op: &Value) -> Result<ConfigOpts, String> {
    let opts = if op["opts"].is_null() {
        op
    } else {
        &op["opts"]
    };
    let mut out = ConfigOpts::default();
    if let Some(map) = opts.as_object() {
        out.order = map.keys().cloned().collect();
    }
    if !opts.is_null() {
        if let Some(c) = opts["center"].as_array() {
            out.center = Some((num(&c[0]), num(&c[1])));
        }
        out.degrees = opts["degrees"].as_f64();
        out.radians = opts["radians"].as_f64();
        out.percent = opts["percent"].as_f64();
        out.amount = opts["amount"].as_f64();
        out.start = opts["start"].as_f64();
        out.end = opts["end"].as_f64();
        out.remove = opts["remove"].as_bool();
        out.every = opts["every"].as_f64();
        out.vertical = opts["verticalMirror"].as_bool().unwrap_or(false);
    }
    Ok(out)
}

fn coords_value(coords: &[Coord]) -> Value {
    Value::Array(
        coords
            .iter()
            .map(|c| Value::Array(c.iter().map(|n| number_value(*n)).collect()))
            .collect(),
    )
}

fn run_one(op: &Value) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    match name {
        "enum" => Ok(enum_def(op["mod"].as_str().unwrap_or(""))
            .and_then(|def| enum_value(def, op["key"].as_str().unwrap_or("")))
            .map_or(Value::Null, |v| json!(v))),
        "enumRev" => Ok(enum_def(op["mod"].as_str().unwrap_or(""))
            .and_then(|def| enum_name(def, num(&op["value"]) as i64))
            .map_or(Value::Null, |s| json!(s))),
        "enumKeys" => Ok(Value::Array(
            enum_def(op["mod"].as_str().unwrap_or("")).map_or_else(Vec::new, enum_keys),
        )),
        "errorMessage" => {
            Ok(error_message(num(&op["code"]) as i64).map_or(Value::Null, |s| json!(s)))
        }
        "errorMessageKeys" => Ok(Value::Array(error_message_keys())),
        "defaultStatistics" => Ok(default_statistics()),
        "statLine" => stat_line(op),
        "base" => {
            let px = pixels_of(op);
            let opts = config_opts(op)?;
            Ok(coords_value(&base_with_opts(
                op["name"].as_str().unwrap_or(""),
                &px,
                &opts,
            )?))
        }
        "sort" | "of" => {
            let px = pixels_of(op);
            let base_name = op["base"].as_str().ok_or("missing base")?;
            let mut coords = base(base_name, &px)?;
            if let Some(specs) = op["configs"].as_array() {
                for spec in specs {
                    let cfg_name = spec["name"].as_str().unwrap_or("");
                    let opts = config_opts(spec)?;
                    coords = config(cfg_name, &coords, &px, true, Some(base_name), &opts)?;
                }
            }
            Ok(coords_value(&coords))
        }
        "config" => {
            let px = pixels_of(op);
            let coords: Vec<Coord> = op["coords"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|c| c.as_array().map(|p| p.iter().map(num).collect()))
                        .collect()
                })
                .unwrap_or_default();
            let opts = config_opts(op)?;
            let base_name = op["base"].as_str();
            Ok(coords_value(&config(
                op["name"].as_str().unwrap_or(""),
                &coords,
                &px,
                op["hypot"].as_str() == Some("hypot"),
                base_name,
                &opts,
            )?))
        }
        "modeConstants" => Ok(json!([1, 1])),
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of the `rust/record-harness-data` `runOps` shim.
pub fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    Ok(Value::Array(
        ops.iter().map(run_one).collect::<Result<_, _>>()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_keys_are_integer_keys_then_names() {
        let keys = enum_keys(COLOR);
        assert_eq!(keys.first(), Some(&json!("0")));
        assert!(keys.contains(&json!("WHITE")));
        assert_eq!(enum_value(COLOR, "OCEAN"), Some(65535));
        assert_eq!(enum_name(COLOR, 65535), Some("OCEAN"));
    }

    #[test]
    fn locale_grouping_is_a_parameter() {
        assert_eq!(to_locale_string(1234567.0, "tr-TR"), "1.234.567");
        assert_eq!(to_locale_string(1234567.0, "en-US"), "1,234,567");
        assert_eq!(format_time(1234567.0, "tr-TR"), "1.234s");
    }

    #[test]
    fn missing_error_codes_are_null() {
        assert_eq!(error_message(38), None);
        assert_eq!(error_message(48), None);
        assert_eq!(error_message(37), Some("Disconnect in 4 seconds"));
        assert!(error_message(51).is_some());
    }
}
