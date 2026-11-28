//! Port of `dist/util/canvas/Canvas.js` (wave c).
//!
//! `pako.inflate` -> flate2 `ZlibDecoder`; `ndarray` -> flat `Vec<u16>` with
//! `x * height + y` indexing; Jimp image bytes -> raw RGBA buffers. Only the
//! decompressed region/ocean data is compared, never the compressed bytes.

#![forbid(unsafe_code)]

#[path = "colors.rs"]
mod colors;
mod pinned;

use colors::{COLOR_TO_RGB, COLOR_TO_RGB_INT, RGB_TO_COLOR};
use flate2::read::ZlibDecoder;
use serde_json::{json, Map, Value};
use std::io::Read;

const OCEAN: u16 = 65535;
const WHITE: u16 = 0;
const REGION_W: i64 = 2500;
const REGION_H: i64 = 2088;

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

fn undefined() -> Value {
    json!({ "$undefined": true })
}

fn rgba_to_int(r: u16, g: u16, b: u16, a: u16) -> u32 {
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | a as u32
}

fn int_to_rgba(v: u32) -> [u16; 4] {
    [
        (v >> 24) as u16 & 255,
        (v >> 16) as u16 & 255,
        (v >> 8) as u16 & 255,
        (v & 255) as u16,
    ]
}

fn fnv(hash: u32, value: i64) -> u32 {
    (hash ^ (value as u32)).wrapping_mul(16_777_619)
}

fn fnv_u16(mut hash: u32, value: u16) -> u32 {
    hash ^= value as u32;
    hash.wrapping_mul(16_777_619)
}

// ---- colors -----------------------------------------------------------------

fn rgb_key(r: i64, g: i64, b: i64) -> String {
    format!("{r},{g},{b}")
}

fn color_to_rgb(id: u16) -> Option<[u16; 3]> {
    COLOR_TO_RGB
        .iter()
        .find(|(key, _)| *key == id.to_string())
        .map(|(_, rgb)| *rgb)
}

fn color_to_rgb_int(id: u16) -> u32 {
    COLOR_TO_RGB_INT
        .iter()
        .find(|(key, _)| *key == id.to_string())
        .map_or(rgba_to_int(255, 255, 255, 255), |(_, v)| *v)
}

fn closest_color(r: i64, g: i64, b: i64) -> Option<u16> {
    let mut best = f64::INFINITY;
    let mut found: Option<u16> = None;
    for (_, rgb) in COLOR_TO_RGB {
        let d = (((r - rgb[0] as i64).pow(2)
            + (g - rgb[1] as i64).pow(2)
            + (b - rgb[2] as i64).pow(2)) as f64)
            .sqrt();
        if d >= best {
            continue;
        }
        best = d;
        found = Some(
            COLOR_TO_RGB
                .iter()
                .find(|(_, v)| *v == *rgb)
                .and_then(|(key, _)| key.parse::<u16>().ok())
                .unwrap_or(OCEAN),
        );
    }
    found.filter(|c| *c != OCEAN)
}

fn get_color_id(r: i64, g: i64, b: i64) -> u16 {
    RGB_TO_COLOR
        .iter()
        .find(|(key, _)| *key == rgb_key(r, g, b))
        .map_or_else(|| closest_color(r, g, b).unwrap_or(OCEAN), |(_, id)| *id)
}

fn color_map(name: &str) -> Value {
    let mut out = Map::new();
    match name {
        "rgbToColor" => {
            for (key, id) in RGB_TO_COLOR {
                out.insert((*key).to_string(), json!(id));
            }
        }
        "colorToRgb" | "colorToRgbInt" => {
            let mut ids: Vec<u16> = COLOR_TO_RGB
                .iter()
                .filter_map(|(key, _)| key.parse::<u16>().ok())
                .collect();
            ids.sort_unstable();
            for id in ids {
                if name == "colorToRgb" {
                    let rgb = color_to_rgb(id).unwrap_or([0, 0, 0]);
                    out.insert(id.to_string(), json!(rgb));
                } else {
                    out.insert(id.to_string(), json!(color_to_rgb_int(id)));
                }
            }
        }
        _ => {}
    }
    Value::Object(out)
}

// ---- canvas state -----------------------------------------------------------

struct Canvas {
    state: i64,
    width: i64,
    height: i64,
    data: Vec<u16>,
    packet_data: Vec<Value>,
    delayed: Vec<Value>,
    load_resolve: bool,
    cache: Vec<(i32, u16)>,
    cache_hits: i64,
    board_id: i64,
    template: i64,
    region_data: Option<Vec<Vec<i64>>>,
    dist_data: Option<Vec<u16>>,
    dist_width: i64,
    dist_height: i64,
    dist_scale: f64,
    headers: Option<Value>,
    full_painting_data: Option<Value>,
}

impl Canvas {
    fn new(spec: &Value) -> Self {
        let board_id = i(&spec["boardId"]);
        let template = i(&spec["template"]);
        let width = i(&spec["width"]);
        let height = i(&spec["height"]);
        let mut c = Canvas {
            state: 0,
            width,
            height,
            data: Vec::new(),
            packet_data: Vec::new(),
            delayed: Vec::new(),
            load_resolve: false,
            cache: Vec::new(),
            cache_hits: 0,
            board_id,
            template,
            region_data: None,
            dist_data: None,
            dist_width: 0,
            dist_height: 0,
            dist_scale: 0.1,
            headers: None,
            full_painting_data: None,
        };
        let pixels = spec["data"].as_array().cloned().unwrap_or_default();
        c.load_from_canvas_data(&pixels, width, height);
        c
    }

    fn index(&self, x: i64, y: i64) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some((x * self.height + y) as usize)
    }

    fn get(&self, x: i64, y: i64) -> Option<u16> {
        self.index(x, y).and_then(|idx| self.data.get(idx).copied())
    }

    fn set(&mut self, x: i64, y: i64, col: u16) -> bool {
        match self.index(x, y) {
            Some(idx) if idx < self.data.len() => {
                self.data[idx] = col;
                true
            }
            _ => false,
        }
    }

    fn invalidate(&mut self) {
        self.cache.clear();
    }

    fn load_from_canvas_data(&mut self, pixels: &[Value], width: i64, height: i64) {
        self.invalidate();
        self.width = width;
        self.height = height;
        self.data = vec![WHITE; (width.max(0) * height.max(0)) as usize];
        for (idx, value) in pixels.iter().enumerate() {
            let x = idx as i64 % width;
            let y = idx as i64 / width;
            self.set(x, y, i(value) as u16);
        }
        self.set_state(3);
    }

    fn set_state(&mut self, state: i64) {
        match state {
            2 => {
                if self.state == 1 {
                    self.set_state(3);
                } else {
                    self.state = 2;
                }
            }
            1 => {
                if self.state == 2 {
                    self.set_state(3);
                } else {
                    self.state = 1;
                }
            }
            3 => {
                self.state = 3;
                if self.load_resolve {
                    self.load_resolve = false;
                    self.cache_hits += 1;
                }
            }
            _ => {}
        }
    }

    fn resolve(&mut self) {
        if self.state == 3 {
            self.cache_hits += 1;
        } else {
            self.load_resolve = true;
        }
    }

    fn load_pixels(&mut self, pixels: &[Value]) {
        self.invalidate();
        for pixel in pixels {
            let a = pixel.as_array().cloned().unwrap_or_default();
            if a.len() < 3 {
                continue;
            }
            let (x, y, col) = (i(&a[0]), i(&a[1]), i(&a[2]));
            if col == -100 {
                self.set(x, y, OCEAN);
                continue;
            }
            if self.get(x, y) == Some(OCEAN) {
                continue;
            }
            self.set(x, y, col as u16);
        }
    }

    fn load_canvas_data(&mut self, pixels: &[Value]) {
        if self.state == 0 || self.data.is_empty() {
            self.packet_data = pixels.to_vec();
        } else {
            self.load_pixels(pixels);
        }
        self.set_state(1);
    }

    fn load_pixel_data(&mut self, pixels: &Value) {
        if self.state != 3 || self.data.is_empty() {
            self.delayed.push(pixels.clone());
            return;
        }
        if let Some(a) = pixels.as_array() {
            self.load_pixels(a);
        }
    }

    fn finish_canvas(&mut self) {
        if self.state == 1 {
            let packets = self.packet_data.clone();
            self.load_canvas_data(&packets);
        }
        self.set_state(2);
        let delayed = std::mem::take(&mut self.delayed);
        for pixels in delayed {
            self.load_pixel_data(&pixels);
        }
    }

    fn grid(&self, w: i64, h: i64) -> Value {
        let mut rows = Vec::new();
        for y in 0..h {
            let mut row = Vec::new();
            for x in 0..w {
                row.push(self.get(x, y).map_or_else(undefined, |v| json!(v)));
            }
            rows.push(Value::Array(row));
        }
        Value::Array(rows)
    }

    fn get_pixel(&mut self, x: i64, y: i64) -> Value {
        let key = ((x as i32).wrapping_shl(17)).wrapping_add(y as i32);
        if let Some((_, value)) = self.cache.iter().find(|(k, _)| *k == key) {
            return json!(*value);
        }
        let value = self.get(x, y).unwrap_or(0);
        if self.cache.len() >= 1024 {
            self.cache.remove(0);
        }
        self.cache.push((key, value));
        json!(value)
    }

    fn set_pixel_data(&mut self, x: i64, y: i64, mut r: i64, mut g: i64, mut b: i64, a: i64) {
        self.invalidate();
        if a == 0 {
            r = 255;
            g = 255;
            b = 255;
        }
        if (r, g, b) == (204, 204, 204) {
            self.set(x, y, OCEAN);
            return;
        }
        let col = get_color_id(r, g, b);
        if col != OCEAN {
            self.set(x, y, col);
        }
    }

    fn is_valid_position(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }
}

// ---- varint / region / ocean ------------------------------------------------

fn decode_varint(buffer: &[u8], start: usize) -> Value {
    let mut result: i64 = 0;
    let mut shift = 0i32;
    let mut pos = start;
    let mut flag = 0i32;
    loop {
        let byte = if pos < buffer.len() { buffer[pos] } else { 0 };
        pos += 1;
        if shift == 0 {
            flag = (byte & 1) as i32;
        }
        let payload = if shift == 0 {
            (byte & 0x7f) >> 1
        } else {
            byte & 0x7f
        };
        result |= (payload as i64) << shift;
        shift += if shift == 0 { 6 } else { 7 };
        if byte & 0x80 == 0 {
            break;
        }
    }
    json!({ "value": result, "flag": flag, "nextPos": pos as i64 })
}

fn decode_region(bytes: &[u8]) -> Vec<Vec<i64>> {
    let mut grid = vec![vec![0i64; REGION_H as usize]; REGION_W as usize];
    let mut pos = 0usize;
    let mut x = 0i64;
    let mut y = 0i64;
    while pos < bytes.len() {
        let code = decode_varint(bytes, pos);
        pos = i(&code["nextPos"]) as usize;
        let track = decode_varint(bytes, pos);
        pos = i(&track["nextPos"]) as usize;
        for _ in 0..i(&track["value"]) {
            if (0..REGION_W).contains(&x) && (0..REGION_H).contains(&y) {
                grid[x as usize][y as usize] = i(&code["value"]);
            }
            x += 1;
            if x >= REGION_W {
                x = 0;
                y += 1;
            }
        }
    }
    grid[0][0] = -1;
    grid
}

fn region_summary(grid: &[Vec<i64>], probes: &[Value]) -> Value {
    let mut hash = 2_166_136_261u32;
    for row in grid {
        for value in row {
            hash = fnv(hash, *value);
        }
    }
    let samples: Vec<Value> = probes
        .iter()
        .map(|p| {
            let a = p.as_array().cloned().unwrap_or_default();
            let x = i(a.first().unwrap_or(&Value::Null));
            let y = i(a.get(1).unwrap_or(&Value::Null));
            grid.get(x as usize)
                .and_then(|row| row.get(y as usize))
                .map_or(Value::Null, |v| json!(v))
        })
        .collect();
    json!({
        "rows": grid.len() as i64,
        "cols": grid.first().map_or(0, |r| r.len()) as i64,
        "samples": samples,
        "checksum": hash,
    })
}

fn canvas_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../pxpbot/resources/app/dist/util/canvas")
}

fn inflate_ocean() -> Result<(i64, i64, Vec<u8>), String> {
    let compressed = std::fs::read(canvas_path().join("disttoocean.zbin"))
        .map_err(|e| format!("cannot read disttoocean.zbin: {e}"))?;
    let mut decoder = ZlibDecoder::new(&compressed[..]);
    let mut buffer = Vec::new();
    decoder
        .read_to_end(&mut buffer)
        .map_err(|e| format!("inflate failed: {e}"))?;
    if buffer.len() < 8 {
        return Err("inflated ocean data too short".into());
    }
    let width = u32::from_le_bytes(buffer[0..4].try_into().unwrap_or([0; 4])) as i64;
    let height = u32::from_le_bytes(buffer[4..8].try_into().unwrap_or([0; 4])) as i64;
    Ok((width, height, buffer))
}

fn ocean_summary(probes: &[Value], scale: f64) -> Result<Value, String> {
    let (width, height, buffer) = inflate_ocean()?;
    let mut hash = 2_166_136_261u32;
    let mut count = 0usize;
    while count < (width * height) as usize {
        let at = 8 + count * 2;
        if at + 1 >= buffer.len() {
            break;
        }
        let v = u16::from_le_bytes([buffer[at], buffer[at + 1]]);
        hash = fnv_u16(hash, v);
        count += 1;
    }
    let samples: Vec<Value> = probes
        .iter()
        .map(|p| {
            let idx = i(p);
            if idx >= 0 && (idx as usize) < count {
                let at = 8 + idx as usize * 2;
                json!(u16::from_le_bytes([buffer[at], buffer[at + 1]]))
            } else {
                Value::Null
            }
        })
        .collect();
    Ok(json!({
        "width": width, "height": height, "samples": samples,
        "checksum": hash, "scale": scale,
    }))
}

fn load_ocean(c: &mut Canvas) -> Result<(), String> {
    let (w, h, buffer) = inflate_ocean()?;
    c.dist_width = w;
    c.dist_height = h;
    c.dist_data = Some(
        (0..(w * h) as usize)
            .filter_map(|idx| {
                let at = 8 + idx * 2;
                buffer
                    .get(at)
                    .and_then(|lo| buffer.get(at + 1).map(|hi| u16::from_le_bytes([*lo, *hi])))
            })
            .collect(),
    );
    Ok(())
}

fn distance_to_ocean(c: &mut Canvas, x: i64, y: i64) -> Result<Value, String> {
    if c.dist_data.is_none() {
        load_ocean(c).map_err(|e| format!("board /{}: {e}", c.board_id))?;
    }
    if x < 0 || y < 0 || x >= c.dist_width || y >= c.dist_height {
        return Ok(undefined());
    }
    let idx = (y * c.dist_width + x) as usize;
    let value = c
        .dist_data
        .as_ref()
        .and_then(|d| d.get(idx))
        .copied()
        .unwrap_or(0);
    Ok(json!(value as f64 * c.dist_scale))
}

// ---- image ------------------------------------------------------------------

/// Nearest-neighbour resize on raw RGBA, matching Jimp's dimensions.
fn resize_rgba(data: &[u16], w: i64, h: i64, nw: i64, nh: i64) -> (i64, i64, Vec<u16>) {
    if nw <= 0 || nh <= 0 || w <= 0 || h <= 0 {
        return (nw.max(0), nh.max(0), Vec::new());
    }
    let mut out = vec![255u16; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            let sx = (x * w / nw).clamp(0, w - 1);
            let sy = (y * h / nh).clamp(0, h - 1);
            let from = ((sy * w + sx) * 4) as usize;
            let to = ((y * nw + x) * 4) as usize;
            out[to..to + 4].copy_from_slice(&data[from..from + 4]);
        }
    }
    (nw, nh, out)
}

fn create_image(c: &mut Canvas, spec: &Value) -> Value {
    let settings = &spec["settings"];
    let bitmap = &spec["bitmap"];
    let bw = i(&bitmap["width"]);
    let bh = i(&bitmap["height"]);
    let mut width = c.width;
    let mut height = c.height;
    let mut sx = 0i64;
    let mut sy = 0i64;
    if let Some(pos) = settings.get("position").filter(|p| !p.is_null()) {
        sx = js_round(n(&pos["startX"])) as i64;
        sy = js_round(n(&pos["startY"])) as i64;
        width = js_round(
            pos["width"]
                .as_f64()
                .unwrap_or_else(|| n(&pos["endX"]) - n(&pos["startX"])),
        ) as i64;
        height = js_round(
            pos["height"]
                .as_f64()
                .unwrap_or_else(|| n(&pos["endY"]) - n(&pos["startY"])),
        ) as i64;
    }
    sx = sx.max(0);
    sy = sy.max(0);
    width = width.min(c.width - sx);
    height = height.min(c.height - sy);
    let transparent = settings["transparent"].as_bool().unwrap_or(false);
    let ocean = if transparent {
        0u32
    } else {
        rgba_to_int(204, 204, 204, 255)
    };
    let mut data = vec![255u16, 255, 255, 255];
    data.resize((width.max(0) * height.max(0) * 4) as usize, 255);
    for y in 0..height {
        for x in 0..width {
            let value = c.get(sx + x, sy + y);
            let color = match value {
                Some(v) if v != OCEAN => color_to_rgb_int(v),
                _ => ocean,
            };
            let rgba = int_to_rgba(color);
            let at = ((y * width + x) * 4) as usize;
            data[at..at + 4].copy_from_slice(&rgba);
        }
    }
    let _ = (bw, bh); // bitmap only stubs Jimp.read in the shim, not createImage
    let scale = &settings["scale"];
    let (out_w, out_h, out_data) = if scale.is_null() {
        (width, height, data)
    } else if let Some(amount) = scale["amount"].as_f64() {
        let nw = (width as f64 * amount).floor() as i64;
        let nh = (height as f64 * amount).floor() as i64;
        resize_rgba(&data, width, height, nw, nh)
    } else if let Some(nw) = scale["width"].as_i64() {
        let nh = scale["height"].as_i64().unwrap_or(height);
        resize_rgba(&data, width, height, nw, nh)
    } else {
        let sx = scale["scaleX"].as_f64().unwrap_or(1.0);
        let sy = scale["scaleY"].as_f64().unwrap_or(1.0);
        let nw = (width as f64 * sx).floor() as i64;
        let nh = (height as f64 * sy).floor() as i64;
        resize_rgba(&data, width, height, nw, nh)
    };
    json!({ "width": out_w, "height": out_h, "data": out_data })
}

// ---- dispatch ----------------------------------------------------------------

async fn run_one(op: &Value, c: &mut Canvas) -> Result<Value, String> {
    let name = op["op"]
        .as_str()
        .ok_or_else(|| format!("invalid op: {op}"))?;
    let a = op["args"].as_array().cloned().unwrap_or_default();
    match name {
        "colorMap" => Ok(color_map(s(&op["map"]))),
        "getColorId" => Ok(json!(get_color_id(
            i(a.first().unwrap_or(&Value::Null)),
            i(a.get(1).unwrap_or(&Value::Null)),
            i(a.get(2).unwrap_or(&Value::Null))
        ))),
        "getClosestColorId" => Ok(closest_color(
            i(a.first().unwrap_or(&Value::Null)),
            i(a.get(1).unwrap_or(&Value::Null)),
            i(a.get(2).unwrap_or(&Value::Null)),
        )
        .map_or(Value::Null, |v| json!(v))),
        "isValidColor" => {
            let ok = op["col"]
                .as_i64()
                .is_some_and(|v| (0..=63).contains(&v) || v == 65535);
            Ok(json!(ok))
        }
        "getRandomColor" => {
            let idx = (pinned::random() * RGB_TO_COLOR.len() as f64).floor() as usize;
            Ok(RGB_TO_COLOR
                .get(idx)
                .map_or(Value::Null, |(_, id)| json!(id)))
        }
        "getColors" => Ok(color_map("rgbToColor")),
        "getColorIds" => {
            let mut ids: Vec<i64> = (0..64).collect();
            ids.sort_unstable();
            Ok(Value::Array(
                ids.into_iter().map(|v| json!(v.to_string())).collect(),
            ))
        }
        "createNDArray" => {
            let w = i(a.first().unwrap_or(&Value::Null));
            let h = i(a.get(1).unwrap_or(&Value::Null));
            let saved = (c.width, c.height, c.data.clone(), c.state);
            c.load_from_canvas_data(&[], w, h);
            let grid = c.grid(w.min(8), h.min(8));
            let (pw, ph, data, state) = saved;
            c.width = pw;
            c.height = ph;
            c.data = data;
            c.state = state;
            Ok(json!({ "width": w, "height": h, "sample": grid }))
        }
        "loadFromCanvasData" => {
            let pixels = a.first().cloned().unwrap_or(Value::Null);
            let px = pixels.as_array().cloned().unwrap_or_default();
            c.load_from_canvas_data(
                &px,
                i(a.get(1).unwrap_or(&Value::Null)),
                i(a.get(2).unwrap_or(&Value::Null)),
            );
            Ok(
                json!({ "state": c.state, "width": c.width, "height": c.height, "grid": c.grid(c.width, c.height) }),
            )
        }
        "loadCanvasData" => {
            let px = a
                .first()
                .cloned()
                .unwrap_or(Value::Null)
                .as_array()
                .cloned()
                .unwrap_or_default();
            c.load_canvas_data(&px);
            Ok(json!({ "state": c.state, "packetData": c.packet_data }))
        }
        "loadPixelData" => {
            c.load_pixel_data(a.first().unwrap_or(&Value::Null));
            Ok(json!({ "state": c.state, "delayed": c.delayed }))
        }
        "loadPixels" => {
            let px = a
                .first()
                .cloned()
                .unwrap_or(Value::Null)
                .as_array()
                .cloned()
                .unwrap_or_default();
            c.load_pixels(&px);
            Ok(json!({ "grid": c.grid(c.width, c.height) }))
        }
        "finishCanvas" => {
            c.finish_canvas();
            Ok(json!({ "state": c.state, "grid": c.grid(c.width, c.height) }))
        }
        "setCanvasState" => {
            c.set_state(i(a.first().unwrap_or(&Value::Null)));
            Ok(json!(c.state))
        }
        "resolve" => {
            let hits_before = c.cache_hits;
            c.resolve();
            Ok(json!(c.cache_hits - hits_before))
        }
        "setPixelData" => {
            c.set_pixel_data(
                i(a.first().unwrap_or(&Value::Null)),
                i(a.get(1).unwrap_or(&Value::Null)),
                i(a.get(2).unwrap_or(&Value::Null)),
                i(a.get(3).unwrap_or(&Value::Null)),
                i(a.get(4).unwrap_or(&Value::Null)),
                i(a.get(5).unwrap_or(&Value::Null)),
            );
            Ok(json!({ "grid": c.grid(c.width, c.height) }))
        }
        "getPixelAt" => Ok(c.get_pixel(
            i(a.first().unwrap_or(&Value::Null)),
            i(a.get(1).unwrap_or(&Value::Null)),
        )),
        "isValidPosition" => Ok(json!(c.is_valid_position(
            i(a.first().unwrap_or(&Value::Null)),
            i(a.get(1).unwrap_or(&Value::Null))
        ))),
        "setHeaders" => {
            c.headers = op.get("headers").cloned();
            Ok(c.headers.clone().unwrap_or(Value::Null))
        }
        "region" => {
            if c.template != 1 || c.region_data.is_none() {
                return Err("Region data is only readable on world war canvases.".into());
            }
            let x = i(a.first().unwrap_or(&Value::Null));
            let y = i(a.get(1).unwrap_or(&Value::Null));
            if !(0..=2500).contains(&x) {
                return Err(format!("Invalid x coordinate: {x}"));
            }
            if !(0..=2088).contains(&y) {
                return Err(format!("Invalid y coordinate: {y}"));
            }
            if c.get(x, y) == Some(OCEAN) {
                return Ok(json!({ "name": "Ocean", "canBot": true, "canProtect": true }));
            }
            let code = c
                .region_data
                .as_ref()
                .and_then(|g| g.get(x as usize))
                .and_then(|row| row.get(y as usize))
                .copied()
                .unwrap_or(0);
            Ok(json!({ "code": code }))
        }
        "decodeVarInt" => {
            let bytes: Vec<u8> = op["bytes"]
                .as_array()
                .map(|a| a.iter().map(|v| i(v) as u8).collect())
                .unwrap_or_default();
            Ok(decode_varint(
                &bytes,
                a.first().map_or(0, |v| i(v) as usize),
            ))
        }
        "regionData" => {
            let bytes: Vec<u8> = match op.get("bytes") {
                Some(v) if v.is_array() => v
                    .as_array()
                    .map(|a| a.iter().map(|x| i(x) as u8).collect())
                    .unwrap_or_default(),
                _ => std::fs::read(canvas_path().join("mapdata.bin"))
                    .map_err(|e| format!("cannot read mapdata.bin: {e}"))?,
            };
            let grid = decode_region(&bytes);
            let probes = op["probes"].as_array().cloned().unwrap_or_default();
            Ok(region_summary(&grid, &probes))
        }
        "oceanData" => {
            let probes = op["probes"].as_array().cloned().unwrap_or_default();
            ocean_summary(&probes, c.dist_scale)
        }
        "getDistanceToOcean" => distance_to_ocean(
            c,
            i(a.first().unwrap_or(&Value::Null)),
            i(a.get(1).unwrap_or(&Value::Null)),
        ),
        "createImage" => {
            // The shim sets the working dimensions from the synthetic bitmap.
            c.width = i(&op["bitmap"]["width"]);
            c.height = i(&op["bitmap"]["height"]);
            Ok(create_image(c, op))
        }
        "getItemData" => {
            if c.full_painting_data.is_none() {
                return Err("Cannot read properties of undefined (reading 'shop')".into());
            }
            let id = s(&op["id"]).to_string();
            let value = c
                .full_painting_data
                .as_ref()
                .and_then(|v| v["shop"]["items"].as_object())
                .and_then(|items| items.get(&id))
                .cloned()
                .unwrap_or(Value::Null);
            Ok(value)
        }
        other => Err(format!("unknown op: {other}")),
    }
}

/// Port of `rust/record-harness-canvas`'s async `runOps` shim.
pub async fn run_ops(ops: Value) -> Result<Value, String> {
    let ops = ops.as_array().ok_or("ops must be an array")?;
    let spec = ops
        .iter()
        .find(|op| op.get("canvas").is_some_and(Value::is_object))
        .map(|op| &op["canvas"])
        .unwrap_or(&Value::Null);
    let mut canvas = Canvas::new(spec);
    let mut out = Vec::with_capacity(ops.len());
    for op in ops {
        out.push(run_one(op, &mut canvas).await?);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_matches_real_map_header() {
        let v = decode_varint(&[22, 2, 0], 0);
        assert_eq!(v["value"], 11);
        assert_eq!(v["nextPos"], 1);
    }

    #[test]
    fn ndarray_index_is_x_major() {
        let c = Canvas::new(&json!({ "width": 3, "height": 2, "data": [1, 2, 3, 4, 5, 6] }));
        assert_eq!(c.get(0, 1), Some(4));
        assert_eq!(c.get(2, 0), Some(3));
    }

    #[test]
    fn ocean_file_inflates_to_expected_size() {
        let (w, h, buf) = inflate_ocean().expect("zlib data");
        assert_eq!((w, h), (2500, 2088));
        assert!(buf.len() >= 8 + (w * h) as usize * 2);
    }
}
