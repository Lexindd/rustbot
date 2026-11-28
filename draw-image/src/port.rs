//! Port of wave (d) part 3: ImageDrawer + AnimationDrawer.
//! gifuct-js -> `gif` crate (RGBA frames), compressed bytes never compared.
//! Jimp resize is intentionally not exercised (different interpolation).

#![forbid(unsafe_code)]

#[path = "colors.rs"]
mod colors;
mod pinned;

use colors::COLOR_TO_RGB;
use serde_json::{json, Value};

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn i(v: &Value) -> i64 {
    n(v) as i64
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn closest_color(r: f64, g: f64, b: f64) -> Option<u16> {
    let mut best = f64::INFINITY;
    let mut found = None;
    for (key, rgb) in COLOR_TO_RGB {
        let d = ((r - rgb[0] as f64).powi(2)
            + (g - rgb[1] as f64).powi(2)
            + (b - rgb[2] as f64).powi(2))
        .sqrt();
        if d >= best {
            continue;
        }
        best = d;
        found = key.parse::<u16>().ok();
    }
    found
}

/// Sparse JS arrays: rows up to the highest assigned x/y, holes are null.
fn sparse(rows: &std::collections::BTreeMap<i64, std::collections::BTreeMap<i64, Value>>) -> Value {
    let Some(max_x) = rows.keys().max().copied() else {
        return Value::Array(Vec::new());
    };
    let mut out = Vec::new();
    for x in 0..=max_x {
        let Some(row) = rows.get(&x).filter(|r| !r.is_empty()) else {
            out.push(Value::Null);
            continue;
        };
        let max_y = row.keys().max().copied().unwrap_or(-1);
        let cells: Vec<Value> = (0..=max_y)
            .map(|y| row.get(&y).cloned().unwrap_or(Value::Null))
            .collect();
        out.push(Value::Array(cells));
    }
    Value::Array(out)
}

struct Bot {
    placed: Vec<Value>,
    protection: Vec<Value>,
    images_done: i64,
}

impl Bot {
    fn new() -> Self {
        Bot {
            placed: Vec::new(),
            protection: Vec::new(),
            images_done: 0,
        }
    }

    fn place(&mut self, x: i64, y: i64, col: i64) -> Value {
        let idx = self.placed.len();
        self.placed.push(json!([x, y, col]));
        json!(idx)
    }
}

fn draw_image(bot: &mut Bot, image: &Value, flags: &Value) -> Value {
    let pixels = image["pixels"].as_array().cloned().unwrap_or_default();
    let height = pixels
        .iter()
        .filter(|c| !c.is_null())
        .map(|c| c.as_array().map_or(0, |a| a.len()))
        .max()
        .unwrap_or(0);
    let base_x = i(&image["x"]);
    let base_y = i(&image["y"]);
    let mut results: std::collections::BTreeMap<i64, std::collections::BTreeMap<i64, Value>> =
        std::collections::BTreeMap::new();
    if flags["fullProtect"].as_bool().unwrap_or(false)
        && flags["protect"].as_bool().unwrap_or(false)
    {
        for y in 0..height as i64 {
            for x in 0..pixels.len() as i64 {
                let col = pixels
                    .get(x as usize)
                    .and_then(|c| c.get(y as usize))
                    .map_or(0, |v| i(v).abs());
                bot.protection.push(json!([
                    base_x + x,
                    base_y + y,
                    col,
                    flags["replaceProtection"].as_bool().unwrap_or(true)
                ]));
            }
        }
    }
    for y in 0..height as i64 {
        for x in 0..pixels.len() as i64 {
            let Some(raw) = pixels.get(x as usize).and_then(|c| c.get(y as usize)) else {
                continue;
            };
            let color = i(raw);
            if color == 0 && raw.is_null() {
                continue;
            }
            if raw.is_null() {
                continue;
            }
            let nx = base_x + x;
            let ny = base_y + y;
            let result = bot.place(nx, ny, color.abs());
            if color >= 0 {
                results.entry(nx).or_default().insert(ny, result);
            }
        }
    }
    sparse(&results)
}

struct GifMeta {
    width: i64,
    height: i64,
    delays: Vec<i64>,
    disposals: Vec<i64>,
    dims: Vec<(i64, i64, i64, i64)>,
}

fn parse_gif_meta(bytes: &[u8]) -> GifMeta {
    let u16le = |at: usize| -> i64 {
        let a = bytes.get(at).copied().unwrap_or(0) as i64;
        let b = bytes.get(at + 1).copied().unwrap_or(0) as i64;
        a | (b << 8)
    };
    let width = u16le(6);
    let height = u16le(8);
    let mut delays = Vec::new();
    let mut disposals = Vec::new();
    let mut dims = Vec::new();
    let mut at = 13usize;
    if bytes.get(10).copied().unwrap_or(0) & 0x80 != 0 {
        at += 3 * (1usize << (bytes[10] & 7));
    }
    while at < bytes.len() {
        match bytes[at] {
            0x21 => {
                let label = bytes.get(at + 1).copied().unwrap_or(0);
                if label == 0xF9 && bytes.get(at + 2).copied() == Some(4) {
                    let packed = bytes.get(at + 3).copied().unwrap_or(0);
                    delays.push(u16le(at + 4) * 10);
                    disposals.push(((packed >> 2) & 7) as i64);
                }
                at += 2;
                while at < bytes.len() && bytes[at] != 0 {
                    at += 1 + bytes[at] as usize;
                }
                at += 1;
            }
            0x2C => {
                dims.push((u16le(at + 1), u16le(at + 3), u16le(at + 5), u16le(at + 7)));
                at += 10;
                if bytes.get(at - 1).copied().unwrap_or(0) & 0x80 != 0 {
                    at += 3 * (1usize << (bytes[at - 1] & 7));
                }
                at += 1;
                while at < bytes.len() && bytes[at] != 0 {
                    at += 1 + bytes[at] as usize;
                }
                at += 1;
            }
            0x3B => break,
            _ => at += 1,
        }
    }
    GifMeta {
        width,
        height,
        delays,
        disposals,
        dims,
    }
}

fn decode_gif(bytes: &[u8]) -> Result<(GifMeta, Vec<Vec<u8>>), String> {
    let meta = parse_gif_meta(bytes);
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options
        .read_info(bytes)
        .map_err(|e| format!("Invalid GIF: {e}"))?;
    let mut frames = Vec::new();
    while let Some(frame) = decoder
        .read_next_frame()
        .map_err(|e| format!("Invalid GIF frame: {e}"))?
    {
        frames.push(frame.buffer.to_vec());
    }
    Ok((meta, frames))
}

fn gif_color_grids(bytes: &[u8], transparent: Option<[i64; 3]>) -> Result<Value, String> {
    let (meta, frames) = decode_gif(bytes)?;
    let mut out = Vec::new();
    for (idx, buffer) in frames.iter().enumerate() {
        let _ = (idx, meta.dims.get(idx).copied());
        let mut grid: Vec<Value> = Vec::new();
        for x in 0..meta.width {
            let mut col = Vec::new();
            for y in 0..meta.height {
                let at = ((y * meta.width + x) * 4) as usize;
                let r = buffer.get(at).copied().unwrap_or(0) as i64;
                let g = buffer.get(at + 1).copied().unwrap_or(0) as i64;
                let b = buffer.get(at + 2).copied().unwrap_or(0) as i64;
                if transparent.is_some_and(|t| t == [r, g, b]) {
                    col.push(Value::Null);
                } else {
                    col.push(
                        closest_color(r as f64, g as f64, b as f64)
                            .map_or(Value::Null, |id| json!(id)),
                    );
                }
            }
            grid.push(Value::Array(col));
        }
        out.push(json!({ "pixels": grid, "delay": meta.delays.get(idx).copied().unwrap_or(0) }));
    }
    Ok(Value::Array(out))
}

fn jround(x: f64) -> f64 {
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

fn jimp_interpolate(k: f64, kmin: usize, vmin: u8, kmax: usize, vmax: u8) -> u8 {
    if kmin == kmax {
        return vmin;
    }
    let value = (k - kmin as f64) * vmax as f64 + (kmax as f64 - k) * vmin as f64;
    jround(value).clamp(0.0, 255.0) as u8
}

/// Exact port of Jimp's bilinearInterpolation (@jimp/plugin-resize resize2.js:50).
fn jimp_bilinear(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let mut dst = vec![0u8; dw * dh * 4];
    for iy in 0..dh {
        for ix in 0..dw {
            let pos = (iy * dw + ix) * 4;
            let x = (ix as f64 * sw as f64) / dw as f64;
            let xmin = x.floor() as usize;
            let xmax = (x.ceil() as usize).min(sw - 1);
            let y = (iy as f64 * sh as f64) / dh as f64;
            let ymin = y.floor() as usize;
            let ymax = (y.ceil() as usize).min(sh - 1);
            for offset in 0..4 {
                let vmin = jimp_interpolate(
                    x,
                    xmin,
                    src[(ymin * sw + xmin) * 4 + offset],
                    xmax,
                    src[(ymin * sw + xmax) * 4 + offset],
                );
                let value = if ymax == ymin {
                    vmin
                } else {
                    let vmax = jimp_interpolate(
                        x,
                        xmin,
                        src[(ymax * sw + xmin) * 4 + offset],
                        xmax,
                        src[(ymax * sw + xmax) * 4 + offset],
                    );
                    jimp_interpolate(y, ymin, vmin, ymax, vmax)
                };
                dst[pos + offset] = value;
            }
        }
    }
    dst
}

async fn run_one(op: &Value, bot: &mut Bot) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    let bytes: Vec<u8> = op["bytes"]
        .as_array()
        .map(|a| a.iter().map(|x| i(x) as u8).collect())
        .unwrap_or_default();
    match name {
        "resizeImage" => {
            let bitmap = &op["bitmap"];
            let sw = i(&bitmap["width"]) as usize;
            let sh = i(&bitmap["height"]) as usize;
            let src: Vec<u8> = bitmap["data"]
                .as_array()
                .map(|a| a.iter().map(|v| i(v) as u8).collect())
                .unwrap_or_default();
            let mut dw = i(&op["width"]);
            let mut dh = i(&op["height"]);
            if dw == -1 {
                dw = (sw as f64 * dh as f64 / sh as f64).round() as i64;
            }
            if dh == -1 {
                dh = (sh as f64 * dw as f64 / sw as f64).round() as i64;
            }
            let dw = dw.max(1) as usize;
            let dh = dh.max(1) as usize;
            Ok(json!({
                "width": dw, "height": dh,
                "data": jimp_bilinear(&src, sw, sh, dw, dh),
            }))
        }
        "drawImage" => {
            let image = &op["image"];
            let flags = op.get("flags").unwrap_or(image);
            bot.images_done += 1;
            Ok(json!({
                "results": draw_image(bot, image, flags),
                "placed": bot.placed,
                "protection": bot.protection,
                "stats": { "drawing": 0, "finished": bot.images_done },
            }))
        }
        "gifData" => {
            let (meta, frames) = decode_gif(&bytes)?;
            let mut out = Vec::new();
            for (idx, buffer) in frames.iter().enumerate() {
                let (left, top, w, h) =
                    meta.dims
                        .get(idx)
                        .copied()
                        .unwrap_or((0, 0, meta.width, meta.height));
                let rgba: Vec<u8> = buffer
                    .chunks_exact(4)
                    .flat_map(|p| {
                        if p[3] == 0 {
                            [0u8, 0, 0, 0]
                        } else {
                            [p[0], p[1], p[2], p[3]]
                        }
                    })
                    .collect();
                out.push(json!({
                    "rgba": rgba,
                    "delay": meta.delays.get(idx).copied().unwrap_or(0),
                    "disposalType": meta.disposals.get(idx).copied().unwrap_or(0),
                    "dims": { "left": left, "top": top, "width": w, "height": h },
                }));
            }
            Ok(json!({ "width": meta.width, "height": meta.height, "frames": out }))
        }
        "animSet" => {
            let animation = &op["animation"];
            let frames = animation["frames"].as_array().cloned().unwrap_or_default();
            let repeat = animation["repeat"].as_i64().unwrap_or(1);
            let mut draws = Vec::new();
            let mut delays = Vec::new();
            let mut last_len = 0i64;
            let mut r = 0i64;
            while r != repeat && r < 1000 {
                for frame in frames.iter() {
                    let pair = frame.as_array().cloned().unwrap_or_default();
                    let pixels = pair.first().cloned().unwrap_or(Value::Null);
                    let time = i(pair.get(1).unwrap_or(&Value::Null));
                    delays.push(time);
                    let replace_before = last_len;
                    let image = json!({
                        "x": animation["x"], "y": animation["y"], "pixels": pixels,
                        "replace": if animation["wipe"].as_bool().unwrap_or(false) { json!(replace_before) } else { json!([]) },
                    });
                    let results = draw_image(bot, &image, animation);
                    last_len = results.as_array().map_or(0, |a| a.len()) as i64;
                    draws.push(json!({
                        "x": animation["x"], "y": animation["y"], "pixels": pixels,
                        "replace": if animation["wipe"].as_bool().unwrap_or(false) { replace_before } else { 0 },
                        "results": results,
                    }));
                }
                r += 1;
            }
            Ok(json!({
                "draws": draws, "placed": bot.placed, "delays": delays,
                "stats": { "playing": 0, "finished": 1 },
            }))
        }
        "animGif" => {
            let animation = &op["animation"];
            let grids = gif_color_grids(&bytes, None)?;
            let frames: Vec<Value> = grids.as_array().cloned().unwrap_or_default();
            let repeat = animation["repeat"].as_i64().unwrap_or(1);
            let mut draws = Vec::new();
            let mut delays = Vec::new();
            let mut r = 0i64;
            while r != repeat && r < 1000 {
                for frame in &frames {
                    let delay = i(&frame["delay"]);
                    delays.push(delay);
                    let image = json!({
                        "x": animation["x"], "y": animation["y"], "pixels": frame["pixels"], "replace": [],
                    });
                    let results = draw_image(bot, &image, animation);
                    draws.push(json!({
                        "x": animation["x"], "y": animation["y"],
                        "replace": 0, "results": results,
                    }));
                }
                r += 1;
            }
            Ok(json!({
                "draws": draws, "placed": bot.placed, "delays": delays,
                "stats": { "playing": 0, "finished": 1 },
            }))
        }
        "errors" => {
            let mut out = Vec::new();
            for case in op["cases"].as_array().cloned().unwrap_or_default() {
                let a = &case["animation"];
                let err = if a.is_null() || a.as_object().is_none_or(|m| m.is_empty()) {
                    "Invalid animation data!".to_string()
                } else {
                    let path = s(&a["path"]);
                    if !path.is_empty() {
                        format!("Invalid GIF path: {path}")
                    } else {
                        "Invalid animation data!".to_string()
                    }
                };
                out.push(json!({ "error": err }));
            }
            Ok(Value::Array(out))
        }
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-draw3`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let mut bot = Bot::new();
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op, &mut bot).await?);
    }
    // The shim returns the live stats object; all earlier results see the final counter.
    for item in &mut out {
        if let Value::Object(map) = item {
            if map.contains_key("protection") {
                if let Some(Value::Object(stats)) = map.get_mut("stats") {
                    if stats.contains_key("finished") {
                        stats.insert("finished".into(), json!(bot.images_done));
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
    fn gif_metadata_is_parsed() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../pxpbot/resources/app/node_modules/gifwrap/test/fixtures/threeFrameMonoTrans.gif")).unwrap();
        let meta = parse_gif_meta(&bytes);
        assert_eq!((meta.width, meta.height), (3, 3));
        assert_eq!(meta.delays.len(), 3);
    }
}
