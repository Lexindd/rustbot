//! Port of wave (d) part 2: ImageEffects and ImageUtil.
//! Jimp images are represented as raw RGBA buffers; only pixel data is compared,
//! never compressed PNG bytes.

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

fn rgba_to_int(r: f64, g: f64, b: f64, a: f64) -> u32 {
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | a as u32
}

fn int_to_rgba(v: u32) -> [f64; 4] {
    [
        ((v >> 24) & 255) as f64,
        ((v >> 16) & 255) as f64,
        ((v >> 8) & 255) as f64,
        (v & 255) as f64,
    ]
}

fn color_to_rgb(id: u16) -> Option<[u16; 3]> {
    COLOR_TO_RGB
        .iter()
        .find(|(key, _)| *key == id.to_string())
        .map(|(_, rgb)| *rgb)
}

fn closest_color(r: f64, g: f64, b: f64) -> Option<u16> {
    let mut best = f64::INFINITY;
    let mut found: Option<u16> = None;
    for (key, rgb) in COLOR_TO_RGB {
        let dr = r - rgb[0] as f64;
        let dg = g - rgb[1] as f64;
        let db = b - rgb[2] as f64;
        let d = (dr * dr + dg * dg + db * db).sqrt();
        if d >= best {
            continue;
        }
        best = d;
        found = key.parse::<u16>().ok();
    }
    found
}

fn effect(name: &str, r: f64, g: f64, b: f64, a: f64) -> Result<[f64; 4], String> {
    match name {
        "NONE" => Ok([r, g, b, a]),
        "GREYSCALE" => {
            let gray = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            Ok([gray, gray, gray, a])
        }
        "INVERT" => Ok([255.0 - r, 255.0 - g, 255.0 - b, a]),
        other => Err(format!("unknown effect: {other}")),
    }
}

struct Bitmap {
    width: i64,
    height: i64,
    data: Vec<u8>,
}

impl Bitmap {
    fn from_value(v: &Value) -> Self {
        let data = v["data"]
            .as_array()
            .map(|a| a.iter().map(|x| i(x) as u8).collect())
            .unwrap_or_default();
        Bitmap {
            width: i(&v["width"]),
            height: i(&v["height"]),
            data,
        }
    }

    fn pixel(&self, x: i64, y: i64) -> u32 {
        let at = ((y * self.width + x) * 4) as usize;
        let byte = |k: usize| self.data.get(at + k).copied().unwrap_or(0) as u32;
        (byte(0) << 24) | (byte(1) << 16) | (byte(2) << 8) | byte(3)
    }

    fn dimensions(&self) -> (i64, i64) {
        (self.width, self.height)
    }
}

fn spread_error(
    cols: &mut [Vec<Option<[f64; 4]>>],
    pos: (i64, i64),
    bounds: (i64, i64),
    dx: i64,
    dy: i64,
    factor: f64,
    err: [f64; 3],
) {
    let (x, y) = pos;
    let (w, h) = bounds;
    let nx = x + dx;
    let ny = y + dy;
    if nx < 0 || nx >= w || ny < 0 || ny >= h {
        return;
    }
    if let Some(p) = cols[nx as usize][ny as usize].as_mut() {
        for k in 0..3 {
            p[k + 1] = (p[k + 1] + err[k] * factor).clamp(0.0, 255.0);
        }
    }
}

fn filter(mode: &str, bitmap: &Bitmap, effect_name: &str) -> Result<Value, String> {
    let w = bitmap.width;
    let h = bitmap.height;
    let mut cols: Vec<Vec<Option<[f64; 4]>>> =
        vec![vec![None; h.max(0) as usize]; w.max(0) as usize];
    match mode {
        "STANDARD" => {
            let mut out = Vec::new();
            for x in 0..w {
                let mut row = Vec::new();
                for y in 0..h {
                    let rgba = int_to_rgba(bitmap.pixel(x, y));
                    let e = effect(effect_name, rgba[0], rgba[1], rgba[2], rgba[3])?;
                    if e[3] == 0.0 {
                        row.push(Value::Null);
                        continue;
                    }
                    row.push(closest_color(e[0], e[1], e[2]).map_or(Value::Null, |c| json!(c)));
                }
                while row.last() == Some(&Value::Null) {
                    row.pop();
                }
                out.push(Value::Array(row));
            }
            Ok(Value::Array(out))
        }
        "FLOYD_STEINBERG" => {
            for x in 0..w {
                for y in 0..h {
                    let rgba = int_to_rgba(bitmap.pixel(x, y));
                    let e = effect(effect_name, rgba[0], rgba[1], rgba[2], rgba[3])?;
                    if e[3] == 0.0 {
                        continue;
                    }
                    cols[x as usize][y as usize] =
                        Some([rgba_to_int(e[0], e[1], e[2], e[3]) as f64, e[0], e[1], e[2]]);
                }
            }
            for x in 0..w {
                for y in 0..h {
                    let Some(old) = cols[x as usize][y as usize] else {
                        continue;
                    };
                    let Some(id) = closest_color(old[1], old[2], old[3]) else {
                        continue;
                    };
                    let rgb = color_to_rgb(id).unwrap_or([0, 0, 0]);
                    let new_int = rgba_to_int(rgb[0] as f64, rgb[1] as f64, rgb[2] as f64, 255.0);
                    cols[x as usize][y as usize] =
                        Some([new_int as f64, rgb[0] as f64, rgb[1] as f64, rgb[2] as f64]);
                    let err = [
                        old[1] - rgb[0] as f64,
                        old[2] - rgb[1] as f64,
                        old[3] - rgb[2] as f64,
                    ];
                    spread_error(&mut cols, (x, y), (w, h), 1, 0, 7.0 / 16.0, err);
                    spread_error(&mut cols, (x, y), (w, h), -1, 1, 3.0 / 16.0, err);
                    spread_error(&mut cols, (x, y), (w, h), 0, 1, 5.0 / 16.0, err);
                    spread_error(&mut cols, (x, y), (w, h), 1, 1, 1.0 / 16.0, err);
                }
            }
            let mut out = Vec::new();
            for x in 0..w {
                let mut row = Vec::new();
                for y in 0..h {
                    let Some(p) = cols[x as usize][y as usize] else {
                        row.push(Value::Null);
                        continue;
                    };
                    row.push(closest_color(p[1], p[2], p[3]).map_or(Value::Null, |c| json!(c)));
                }
                while row.last() == Some(&Value::Null) {
                    row.pop();
                }
                out.push(Value::Array(row));
            }
            Ok(Value::Array(out))
        }
        other => Err(format!("unknown filter: {other}")),
    }
}

fn apply_jimp(op: &Value, bitmap: &Bitmap) -> Result<Value, String> {
    if let Some(err) = op["err"].as_str() {
        return Err(err.to_string());
    }
    let (w, h) = bitmap.dimensions();
    let data = json!({
        "width": w,
        "height": h,
        "pixels": filter(s(&op["mode"]), bitmap, s(&op["effect"]))?,
    });
    Ok(json!({ "dims": [w, h], "data": data }))
}

fn pixel_data(op: &Value, bitmap: Option<&Bitmap>) -> Result<Value, String> {
    if let Some(pixels) = op.get("pixels").filter(|p| p.is_array()) {
        let arr = pixels.as_array().cloned().unwrap_or_default();
        let max_h = arr
            .iter()
            .filter(|row| !row.is_null())
            .map(|row| row.as_array().map_or(0, |r| r.len()))
            .max()
            .unwrap_or(0);
        return Ok(json!({
            "width": arr.len() as i64,
            "height": if arr.is_empty() { Value::Null } else { json!(max_h as i64) },
            "pixels": pixels,
        }));
    }
    if let Some(path) = op["path"].as_str() {
        if !std::path::Path::new(path).exists() {
            return Err(format!("File does not exist at path: {path}"));
        }
        return Err(format!("File at path: {path} is not an image"));
    }
    if let Some(url) = op["url"].as_str() {
        if !url.contains("://") {
            return Err(format!("Invalid URL: {url}"));
        }
        return Err("network image loading is not available".to_string());
    }
    if let Some(bytes) = op.get("bytes").filter(|b| b.is_array()) {
        if bytes.as_array().is_none_or(|a| a.is_empty()) {
            return Err("Invalid image buffer".to_string());
        }
        let bitmap = bitmap.ok_or("Invalid image buffer")?;
        let (w, h) = bitmap.dimensions();
        return Ok(json!({
            "width": w,
            "height": h,
            "pixels": filter(s(&op["mode"]), bitmap, s(&op["effect"]))?,
        }));
    }
    Err("No input provided?".to_string())
}

async fn run_one(op: &Value) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    let a = op["args"].as_array().cloned().unwrap_or_default();
    let bitmap = op["bitmap"]
        .as_object()
        .map(|_| Bitmap::from_value(&op["bitmap"]));
    match name {
        "effect" => {
            let out = effect(
                s(&op["effect"]),
                n(a.first().unwrap_or(&Value::Null)),
                n(a.get(1).unwrap_or(&Value::Null)),
                n(a.get(2).unwrap_or(&Value::Null)),
                n(a.get(3).unwrap_or(&Value::Null)),
            )?;
            Ok(json!(out))
        }
        "filter" => {
            let bitmap = bitmap.ok_or("missing bitmap")?;
            filter(s(&op["mode"]), &bitmap, s(&op["effect"]))
        }
        "closestColor" => Ok(closest_color(
            n(a.first().unwrap_or(&Value::Null)),
            n(a.get(1).unwrap_or(&Value::Null)),
            n(a.get(2).unwrap_or(&Value::Null)),
        )
        .map_or(Value::Null, |c| json!(c))),
        "applyJimp" => {
            let bitmap = bitmap.ok_or("missing bitmap")?;
            apply_jimp(op, &bitmap)
        }
        "utilPixels" | "utilBuffer" => pixel_data(op, bitmap.as_ref()),
        "utilErrors" => {
            let mut out = Vec::new();
            for case in op["cases"].as_array().cloned().unwrap_or_default() {
                match pixel_data(&case, bitmap.as_ref()) {
                    Ok(value) => out.push(json!({ "ok": value })),
                    Err(err) => out.push(json!({ "error": err })),
                }
            }
            Ok(Value::Array(out))
        }
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-draw2`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op).await?);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_match_js_semantics() {
        assert_eq!(
            effect("INVERT", 0.0, 255.0, 128.0, 7.0).unwrap(),
            [255.0, 0.0, 127.0, 7.0]
        );
        let g = effect("GREYSCALE", 255.0, 0.0, 0.0, 255.0).unwrap();
        assert!((g[0] - 54.213).abs() < 1e-9);
    }

    #[test]
    fn debug_closest() {
        println!(
            "red={:?} gray={:?}",
            closest_color(255.0, 0.0, 0.0),
            closest_color(204.0, 204.0, 204.0)
        );
    }

    #[test]
    fn closest_color_uses_palette() {
        assert_eq!(closest_color(0.0, 0.0, 0.0), Some(5));
        assert_eq!(closest_color(204.0, 204.0, 204.0), Some(1));
    }
}
