//! Port of wave (d) part 1: GeometryDrawer, LineDrawer, Font, TextWriter.
//! The source uses `ts-delegate` mixins; here the fake bot is an explicit
//! `Bot` struct and the drawers call it directly (ADR-030).

#![forbid(unsafe_code)]

#[path = "fonts_data.rs"]
mod fonts_data;
mod pinned;

use fonts_data::{FontDef, SMALL_FONT};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn i(v: &Value) -> i64 {
    n(v) as i64
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn js_round(x: f64) -> f64 {
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

fn number_or_null(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else {
        Value::Null
    }
}

/// The shim builds `results = []; results[x][y] = value`, i.e. sparse JS
/// arrays that serialize with `null` holes, not objects.
fn indexed(results: &BTreeMap<i64, BTreeMap<i64, Value>>) -> Value {
    let Some(max_x) = results.keys().max().copied() else {
        return Value::Array(Vec::new());
    };
    let mut outer = Vec::new();
    for x in 0..=max_x {
        let row = results.get(&x).filter(|r| !r.is_empty());
        let Some(row) = row else {
            outer.push(Value::Null);
            continue;
        };
        let max_y = row.keys().max().copied().unwrap_or(-1);
        let inner: Vec<Value> = (0..=max_y)
            .map(|y| row.get(&y).cloned().unwrap_or(Value::Null))
            .collect();
        outer.push(Value::Array(inner));
    }
    Value::Array(outer)
}

// ---- FlagUtil.populate (same rules as wave b) -------------------------------

const UNDEF: &str = "\0__UNDEF__";

fn is_undef(v: &Value) -> bool {
    v.is_null() || v.as_str() == Some(UNDEF)
}

fn truthful(flags: &Value) -> Value {
    let mut out = flags.as_object().cloned().unwrap_or_default();
    if out.get("ref").is_some_and(|v| !v.is_null()) {
        let base = truthful(&out["ref"]);
        let mut nested = base.as_object().cloned().unwrap_or_default();
        nested.retain(|_, v| v.as_str() != Some(UNDEF));
        out.insert("ref".into(), Value::Object(nested));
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
                let value = m.get(key).cloned().unwrap_or_else(|| json!(UNDEF));
                out.insert(key.to_string(), value);
            }
        }
    }
    Value::Object(out)
}

fn populate(flags: &Value) -> Value {
    let mut out = truthful(flags).as_object().cloned().unwrap_or_default();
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
    if let Some(v) = out.get("fullProtect").cloned() {
        if v.as_str() == Some(UNDEF) {
            out.remove("fullProtect");
        } else if v.as_bool().unwrap_or(false) {
            let protect = out.get("protect").cloned().unwrap_or(json!(false));
            out.insert("fullProtect".into(), protect);
        }
    }
    Value::Object(out)
}

// ---- fake bot ---------------------------------------------------------------

#[derive(Default)]
struct Bot {
    placed: Vec<Value>,
    protection: Vec<Value>,
    drawing: i64,
    finished: i64,
}

impl Bot {
    fn place(&mut self, x: i64, y: i64, col: i64) -> Value {
        let idx = self.placed.len();
        self.placed.push(json!([x, y, col]));
        json!(idx)
    }

    fn protect(&mut self, x: i64, y: i64, col: i64, replace: Option<bool>) {
        self.protection.push(json!([
            x,
            y,
            col,
            replace.map_or(Value::Null, |r| json!(r))
        ]));
    }

    fn snapshot(&self) -> (Value, Value) {
        (
            Value::Array(self.placed.clone()),
            Value::Array(self.protection.clone()),
        )
    }
}

// ---- geometry ---------------------------------------------------------------

fn color_func(col: &Value, _x: i64, _y: i64) -> Result<i64, String> {
    col.as_i64()
        .ok_or_else(|| "fn is not a function".to_string())
}

fn place_sorted(bot: &mut Bot, pixels: &[Value]) -> Result<Value, String> {
    let mut map: BTreeMap<i64, BTreeMap<i64, i64>> = BTreeMap::new();
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;
    for p in pixels {
        let x = i(&p["x"]);
        let y = i(&p["y"]);
        let col = i(&p["col"]);
        map.entry(x).or_default().insert(y, col);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if max_x == i64::MIN {
        return Ok(Value::Array(Vec::new()));
    }
    let width = max_x + 1;
    let height = max_y + 1;
    let mut results: BTreeMap<i64, BTreeMap<i64, Value>> = BTreeMap::new();
    for y in 0..height {
        for x in 0..width {
            if let Some(col) = map.get(&x).and_then(|row| row.get(&y)) {
                let result = bot.place(x, y, *col);
                results.entry(x).or_default().insert(y, result);
            }
        }
    }
    Ok(indexed(&results))
}

fn draw_rect(bot: &mut Bot, urect: &Value) -> Result<Value, String> {
    let rect = populate(urect);
    let color = &rect["color"];
    let mut pixels = Vec::new();
    if rect["fullProtect"].as_bool().unwrap_or(false) {
        for h in 0..i(&rect["height"]) {
            for w in 0..i(&rect["width"]) {
                let col = color_func(color, w, h)?;
                bot.protect(
                    i(&rect["x"]) + w,
                    i(&rect["y"]) + h,
                    col,
                    rect["replaceProtection"].as_bool(),
                );
            }
        }
    }
    for h in 0..i(&rect["height"]) {
        for w in 0..i(&rect["width"]) {
            let col = color_func(color, w, h)?;
            pixels.push(json!({ "x": i(&rect["x"]) + w, "y": i(&rect["y"]) + h, "col": col }));
        }
    }
    place_sorted(bot, &pixels)
}

fn cb_outline(outline: &Value) -> Result<Vec<Value>, String> {
    let color = &outline["color"];
    let border = outline["borderWidth"].as_i64().unwrap_or(1);
    let mut calls = Vec::new();
    for b in 0..border {
        let width = i(&outline["width"]) - b;
        let height = i(&outline["height"]) - b;
        let min_x = i(&outline["x"]) + b;
        let min_y = i(&outline["y"]) + b;
        let max_x = i(&outline["x"]) + width - 1;
        let max_y = i(&outline["y"]) + height - 1;
        for x in 0..width {
            let off = min_x + x;
            calls.push(json!([off, min_y, color_func(color, x, 0)?]));
            calls.push(json!([off, max_y, color_func(color, x, height - 1)?]));
        }
        for y in 1..height - 1 {
            let off = min_y + y;
            calls.push(json!([min_x, off, color_func(color, 0, y)?]));
            calls.push(json!([max_x, off, color_func(color, width - 1, y)?]));
        }
    }
    Ok(calls)
}

fn draw_outline(bot: &mut Bot, uoutline: &Value) -> Result<Value, String> {
    let outline = populate(uoutline);
    if outline["fullProtect"].as_bool().unwrap_or(false) {
        for call in cb_outline(&outline)? {
            let a = call.as_array().cloned().unwrap_or_default();
            bot.protect(
                i(&a[0]),
                i(&a[1]),
                i(&a[2]),
                outline["replaceProtection"].as_bool(),
            );
        }
    }
    let mut pixels = Vec::new();
    for call in cb_outline(&outline)? {
        let a = call.as_array().cloned().unwrap_or_default();
        pixels.push(json!({ "x": i(&a[0]), "y": i(&a[1]), "col": i(&a[2]) }));
    }
    place_sorted(bot, &pixels)
}

// ---- lines ------------------------------------------------------------------

fn draw_line(bot: &mut Bot, line: &Value) -> Result<(), String> {
    let mut x0 = i(&line["x0"]);
    let mut y0 = i(&line["y0"]);
    let mut x1 = i(&line["x1"]);
    let mut y1 = i(&line["y1"]);
    let col = i(&line["col"]);
    let thickness = line["thickness"].as_i64().unwrap_or(1);
    bot.drawing += 1;
    let dx = (x0 - x1).abs();
    let dy = (y0 - y1).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    if dx == 0 && dy == 0 {
        bot.place(x0, y0, col);
    } else if dx == 0 || dy == 0 {
        // The compiled JS never terminates here with a promise-returning hook
        // (verified in a child process). Recorded cases avoid this branch.
        return Err("purely horizontal/vertical line does not terminate in the original".into());
    } else {
        for t in 0..thickness {
            let (mut x, mut y) = (x0, y0);
            while (x - x1).abs() as f64 > 0.001 || (y - y1).abs() as f64 > 0.001 {
                bot.place(js_round(x as f64) as i64, js_round(y as f64) as i64, col);
                let err2 = 2 * err;
                if err2 > -dy {
                    err -= dy;
                    x += sx;
                }
                if err2 < dx {
                    err += dx;
                    y += sy;
                }
            }
            let len = ((t + 1) * i64::from(thickness > 1)).max(0);
            let hypot = ((dx * dx + dy * dy) as f64).sqrt().max(1e-6);
            let px =
                js_round(-(dy as f64) / hypot * len as f64) as i64 * if y1 > y0 { -1 } else { 1 };
            x0 += px;
            let py = js_round(dx as f64 / hypot * len as f64) as i64 * if x1 > x0 { 1 } else { -1 };
            y0 += py;
            x1 += px;
            y1 += py;
        }
    }
    bot.drawing -= 1;
    bot.finished += 1;
    Ok(())
}

// ---- fonts / text -----------------------------------------------------------

fn font(name: &str) -> &'static FontDef {
    fonts_data::ALL
        .iter()
        .copied()
        .find(|f| f.key == name)
        .unwrap_or(&SMALL_FONT)
}

fn box_coords(length: i64, height: i64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..length {
            out.push((x, y));
        }
    }
    out
}

struct Registry<'a> {
    font: &'static FontDef,
    space: i64,
    separator: i64,
    line_gap: i64,
    char_len: BTreeMap<String, i64>,
    order: Vec<String>,
    spots: BTreeMap<String, Vec<(i64, i64, i64)>>,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Registry<'a> {
    fn new(f: &'static FontDef, space: i64, separator: i64, line_gap: i64) -> Result<Self, String> {
        let mut char_len = BTreeMap::new();
        let mut order = Vec::new();
        let mut spots = BTreeMap::new();
        let glyphs = f.data.split("||").nth(2).unwrap_or("");
        for token in glyphs.split(' ') {
            let mut chars = token.chars();
            let Some(ch) = chars.next() else { continue };
            let values: Vec<u16> = chars.map(|c| c.to_digit(10).unwrap_or(0) as u16).collect();
            if values.is_empty() {
                continue;
            }
            if !values.len().is_multiple_of(f.height) {
                return Err(format!("Invalid font data! Mismatch on '{ch}': Has {} values for a height of {}, which makes invalid width {}", values.len(), f.height, values.len() / f.height));
            }
            let len = (values.len() / f.height) as i64;
            char_len.insert(ch.to_string(), len);
            order.push(ch.to_string());
            let mut coords = Vec::new();
            for ypos in 0..f.height {
                for j in 0..len as usize {
                    coords.push((
                        j as i64,
                        ypos as i64,
                        values[ypos * len as usize + j] as i64,
                    ));
                }
            }
            spots.insert(ch.to_string(), coords);
        }
        char_len.insert(" ".into(), space);
        order.push(" ".into());
        spots.insert(
            " ".into(),
            box_coords(space, f.height as i64)
                .into_iter()
                .map(|(x, y)| (x, y, 0))
                .collect(),
        );
        Ok(Registry {
            font: f,
            space,
            separator,
            line_gap,
            char_len,
            order,
            spots,
            _marker: std::marker::PhantomData,
        })
    }

    fn char_length(&self, ch: &str) -> Option<i64> {
        self.char_len.get(ch).copied()
    }

    fn get_text_length(&self, text: &str) -> f64 {
        let mut total = 0.0f64;
        for ch in text.chars() {
            let key = ch.to_string();
            let len = if ch == ' ' {
                self.space
            } else {
                self.char_length(&key).unwrap_or(i64::MAX)
            };
            if len == i64::MAX {
                return f64::NAN;
            }
            total += len as f64;
        }
        total + (text.encode_utf16().count() as f64 - 1.0) * self.separator as f64
    }

    fn get_char_data(
        &self,
        text: &str,
        x: i64,
        y: i64,
        text_color: i64,
        background: i64,
        fill: i64,
    ) -> Value {
        let chars: Vec<char> = text.replace('\r', "").chars().collect();
        let mut data = Vec::new();
        let mut nl_data = Vec::new();
        let mut line_length = 0i64;
        let mut ychange = 0i64;
        let sep: Vec<(i64, i64)> = box_coords(self.separator, self.font.height as i64);
        for (idx, ch) in chars.iter().enumerate() {
            if *ch == '\n' {
                nl_data.push(line_length);
                line_length = 0;
                ychange += self.font.height as i64 + self.line_gap;
                continue;
            }
            let key = ch.to_string();
            let Some(spot) = self.spots.get(&key) else {
                continue;
            };
            let len = self.char_length(&key).unwrap_or(0);
            for (ox, oy, bit) in spot {
                data.push(json!([
                    x + ox + line_length,
                    y + oy + ychange,
                    if *bit == 1 { text_color } else { background },
                ]));
            }
            line_length += len;
            if chars.get(idx + 1) == Some(&'\n') {
                continue;
            }
            if idx == chars.len() - 1 {
                break;
            }
            for (ox, oy) in &sep {
                data.push(json!([x + ox + line_length, y + oy + ychange, fill]));
            }
            line_length += self.separator;
        }
        nl_data.push(line_length);
        let end_x = x + line_length;
        let end_y = y + ychange;
        if nl_data.len() > 1 {
            line_length = 0;
            ychange = self.font.height as i64;
            for pair in nl_data.windows(2) {
                let to_add = pair[0].min(pair[1]);
                for (ox, oy) in box_coords(to_add, self.line_gap) {
                    data.push(json!([x + ox + line_length, y + oy + ychange, background]));
                }
                ychange += self.font.height as i64 + self.line_gap;
            }
        }
        json!([data, end_x, end_y])
    }
}

fn text_values(op: &Value) -> Value {
    let td = op["textData"].as_object().cloned().unwrap_or_default();
    let mut out: Map<String, Value> = td;
    out.entry("text".to_string()).or_insert_with(|| json!("A"));
    out.entry("x".to_string()).or_insert_with(|| json!(0));
    out.entry("y".to_string()).or_insert_with(|| json!(0));
    out.entry("backgroundColor".to_string())
        .or_insert_with(|| json!(-1));
    out.entry("textColor".to_string())
        .or_insert_with(|| json!(5));
    out.entry("fillColor".to_string())
        .or_insert_with(|| json!(-1));
    out.entry("lineGap".to_string()).or_insert_with(|| json!(1));
    out.entry("separatorLength".to_string())
        .or_insert_with(|| json!(1));
    out.entry("spaceLength".to_string())
        .or_insert_with(|| json!(2));
    Value::Object(out)
}

fn draw_text(bot: &mut Bot, td: &Value) -> Result<Value, String> {
    if td.get("text").is_none_or(is_undef) {
        return Err("Missing text value when writing text!!".into());
    }
    if td.get("x").is_none_or(is_undef) {
        return Err("Missing x value when writing text!!".into());
    }
    if td.get("y").is_none_or(is_undef) {
        return Err("Missing y value when writing text!!".into());
    }
    let f = font(s(&td["fontName"]));
    let ignore_case = f.ignore_case;
    let raw = s(&td["text"]).replace('\t', "    ").replace('\r', "");
    let text = if ignore_case {
        raw.to_lowercase()
    } else {
        raw.to_string()
    };
    let reg = Registry::new(
        f,
        i(&td["spaceLength"]),
        i(&td["separatorLength"]),
        i(&td["lineGap"]),
    )?;
    let end = reg.get_char_data(
        &text,
        i(&td["x"]),
        i(&td["y"]),
        i(&td["textColor"]),
        i(&td["backgroundColor"]),
        i(&td["fillColor"]),
    );
    let arr = end.as_array().cloned().unwrap_or_default();
    let data = arr
        .first()
        .cloned()
        .unwrap_or(Value::Null)
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut results: BTreeMap<i64, BTreeMap<i64, Value>> = BTreeMap::new();
    for point in data {
        let p = point.as_array().cloned().unwrap_or_default();
        if p.len() < 3 || i(&p[2]) == -1 {
            continue;
        }
        let value = bot.place(i(&p[0]), i(&p[1]), i(&p[2]));
        results.entry(i(&p[0])).or_default().insert(i(&p[1]), value);
    }
    Ok(json!([
        arr.get(1).cloned().unwrap_or(Value::Null),
        arr.get(2).cloned().unwrap_or(Value::Null),
        indexed(&results)
    ]))
}

// ---- dispatch ----------------------------------------------------------------

async fn run_one(op: &Value, bot: &mut Bot) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    let a = op["args"].as_array().cloned().unwrap_or_default();
    match name {
        "geoColorFunc" => {
            let col = color_func(
                &op["col"],
                i(a.first().unwrap_or(&Value::Null)),
                i(a.get(1).unwrap_or(&Value::Null)),
            )?;
            let second = color_func(
                &op["col"],
                i(a.get(2).unwrap_or(&Value::Null)),
                i(a.get(3).unwrap_or(&Value::Null)),
            )?;
            Ok(json!([col, second]))
        }
        "geoPlaceSorted" => {
            let pixels = op["pixels"].as_array().cloned().unwrap_or_default();
            let results = place_sorted(bot, &pixels)?;
            let (placed, _) = bot.snapshot();
            Ok(json!({ "results": results, "placed": placed }))
        }
        "geoDrawRect" => {
            let results = draw_rect(bot, &op["rect"])?;
            let (placed, protection) = bot.snapshot();
            Ok(json!({ "results": results, "protected": protection, "placed": placed }))
        }
        "geoCbOutline" => Ok(Value::Array(cb_outline(&op["outline"])?)),
        "geoDrawOutline" => {
            let results = draw_outline(bot, &op["outline"])?;
            let (placed, protection) = bot.snapshot();
            Ok(json!({ "results": results, "protected": protection, "placed": placed }))
        }
        "lineDraw" => {
            draw_line(bot, &op["line"])?;
            let (placed, _) = bot.snapshot();
            Ok(json!({
                "stats": { "drawing": bot.drawing, "finished": bot.finished },
                "placed": placed,
            }))
        }
        "fontCache" => {
            let td = text_values(op);
            let f = font(s(&op["textData"]["fontName"]));
            let reg = Registry::new(
                f,
                i(&td["spaceLength"]),
                i(&td["separatorLength"]),
                i(&td["lineGap"]),
            )?;
            let mut char_len = Map::new();
            for key in &reg.order {
                if let Some(v) = reg.char_len.get(key) {
                    char_len.insert(key.clone(), json!(v));
                }
            }
            let probe = op["probeText"].as_str().unwrap_or(s(&td["text"]));
            let char_data = reg.get_char_data(
                s(&td["text"]),
                i(&td["x"]),
                i(&td["y"]),
                i(&td["textColor"]),
                i(&td["backgroundColor"]),
                i(&td["fillColor"]),
            );
            Ok(json!({
                "name": f.name,
                "height": f.height as i64,
                "characterLength": Value::Object(char_len),
                "length": number_or_null(reg.get_text_length(probe)),
                "charData": char_data,
            }))
        }
        "textLength" => {
            let f = font(s(&op["fontName"]));
            let space = op["spaceLength"].as_i64().unwrap_or(1);
            let sep = op["separatorLength"].as_i64().unwrap_or(1);
            let gap = op["lineGap"].as_i64().unwrap_or(1);
            let reg = Registry::new(f, space, sep, gap)?;
            Ok(number_or_null(reg.get_text_length(s(&op["text"]))))
        }
        "textDraw" => {
            let td = text_values(op);
            let result = draw_text(bot, &td)?;
            let (placed, _) = bot.snapshot();
            let arr = result.as_array().cloned().unwrap_or_default();
            Ok(json!({
                "end": [arr.first().cloned().unwrap_or(Value::Null), arr.get(1).cloned().unwrap_or(Value::Null)],
                "results": arr.get(2).cloned().unwrap_or(Value::Null),
                "placed": placed,
            }))
        }
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-draw1`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let mut bot = Bot::default();
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op, &mut bot).await?);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_are_loaded() {
        assert_eq!(fonts_data::ALL.len(), 3);
        assert_eq!(SMALL_FONT.height, 5);
        assert_eq!(font("MEDIUM_FONT").height, 6);
        assert_eq!(font("MINECRAFT_FONT").height, 8);
    }

    #[test]
    fn small_font_length() {
        let reg = Registry::new(&SMALL_FONT, 2, 1, 1).expect("registry");
        assert_eq!(reg.get_text_length("ab"), 7.0);
    }
}
