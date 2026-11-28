//! Faithful port of `util/data/Modes.js` (1606 lines, plain tsc output).
//!
//! Behavior is preserved including the source's bugs. Coordinates are `f64`
//! because JS numbers can be `-0` (ROTATE records `{"$num":"-0"}`); only loop
//! counters and array indices use `i64`/`usize`. Every JS `Math.random()` call
//! maps to exactly one `crate::port::pinned::random()` call, in source order.
//!
//! One deliberate deviation: `HAMILTONIAN_SNAKE` loops forever on a 0x0 grid in
//! JS (the cycle-closing `while` can never reach `minDist`). To avoid hanging
//! the port we return `Err("empty grid")` for non-positive dimensions there.

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::port::pinned::random;
use crate::port::{ConfigOpts, Coord, Pixels};

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = 2.0 * std::f64::consts::PI;

/// JS `Math.round`: halves round toward +Infinity, and `-0` is preserved.
fn js_round(x: f64) -> f64 {
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// JS `v | 0` / `(k / w) | 0` for the small values used as indices here.
fn trunc_i(v: f64) -> i64 {
    v.trunc() as i64
}

fn ord_cmp(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

// ---------------------------------------------------------------------------
// Shared helper: the "human painter" state used by HUMAN and HUMAN_DOODLE.
// ---------------------------------------------------------------------------

/// Random source: the pinned `Math.random()` or the local mulberry32 used by
/// the two "human" base modes (HUMAN_DOODLE seeds it with 20260815).
enum Rng {
    Pinned,
    Seeded(u32),
}

impl Rng {
    fn next(&mut self) -> f64 {
        match self {
            Rng::Pinned => random(),
            Rng::Seeded(seed) => {
                // mulberry32, byte-for-byte equivalent to the JS `rnd()`.
                *seed = seed.wrapping_add(0x6D2B_79F5);
                let mut t = (*seed ^ (*seed >> 15)).wrapping_mul(1 | *seed);
                t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
                f64::from(t ^ (t >> 14)) / 4_294_967_296.0
            }
        }
    }
}

struct Painter {
    w: i64,
    h: i64,
    coords: Vec<Coord>,
    /// Remaining, unvisited pixel keys (`y * w + x`).
    unvisited: Vec<i64>,
    /// 1-based slot of a pixel in `unvisited`; 0 means already removed.
    uidx: Vec<usize>,
    u: usize,
    lx: f64,
    ly: f64,
    rng: Rng,
    /// HUMAN only appends on a successful removal; HUMAN_DOODLE always appends
    /// (deliberate duplicates) but both move the brush in `place`.
    always_push: bool,
}

impl Painter {
    fn new(w: i64, h: i64, rng: Rng, always_push: bool) -> Self {
        let n = (w * h) as usize;
        let mut p = Self {
            w,
            h,
            coords: Vec::with_capacity(n),
            unvisited: vec![0; n],
            uidx: vec![0; n],
            u: 0,
            lx: 0.0,
            ly: 0.0,
            rng,
            always_push,
        };
        for y in 0..h {
            for x in 0..w {
                let k = (y * w + x) as usize;
                p.unvisited[p.u] = k as i64;
                p.uidx[k] = p.u + 1;
                p.u += 1;
            }
        }
        p
    }

    fn remove_key(&mut self, k: usize) -> bool {
        let slot = self.uidx[k];
        if slot == 0 {
            return false;
        }
        let i = slot - 1;
        self.u -= 1;
        let last = self.unvisited[self.u];
        if i != self.u {
            self.unvisited[i] = last;
            self.uidx[last as usize] = i + 1;
        }
        self.uidx[k] = 0;
        true
    }

    fn place(&mut self, x: f64, y: f64) {
        if x < 0.0 || x >= self.w as f64 || y < 0.0 || y >= self.h as f64 {
            return;
        }
        let k = (trunc_i(y) * self.w + trunc_i(x)) as usize;
        let removed = self.remove_key(k);
        if self.always_push || removed {
            self.coords.push(vec![x, y]);
            self.lx = x;
            self.ly = y;
        }
    }

    fn random_index(&mut self) -> usize {
        (self.rng.next() * self.u as f64) as usize
    }

    fn near(&mut self, cx: f64, cy: f64) -> Option<i64> {
        if self.u == 0 {
            return None;
        }
        let mut best = None;
        let mut bd = f64::INFINITY;
        let mut s = 0;
        while s < 8 && self.u > 0 {
            let idx = self.random_index();
            let k = self.unvisited[idx];
            let kx = (k % self.w) as f64;
            let ky = (k / self.w) as f64;
            let dx = kx - cx;
            let dy = ky - cy;
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                best = Some(k);
            }
            s += 1;
        }
        best
    }

    fn step_spacing(&mut self) -> f64 {
        let r = self.rng.next();
        if r < 0.01 {
            3.5 + self.rng.next() * 0.7
        } else if r < 0.19 {
            0.63 + self.rng.next() * 0.28
        } else {
            1.4 + self.rng.next() * 0.42
        }
    }

    /// Circular-arc (`kavis`) transition; never a straight line.
    fn curve(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 2.0 {
            self.place(x1, y1);
            return;
        }
        let mx = (x0 + x1) / 2.0;
        let my = (y0 + y1) / 2.0;
        let px = -dy / dist;
        let py = dx / dist;
        let mut h = (self.rng.next() * 2.0 - 1.0) * dist * 0.5;
        if h.abs() < dist * 0.12 {
            h = if h < 0.0 { -1.0 } else { 1.0 } * dist * 0.12;
        }
        let ox = mx + px * h;
        let oy = my + py * h;
        let a0 = (y0 - oy).atan2(x0 - ox);
        let a1 = (y1 - oy).atan2(x1 - ox);
        let mut d = a1 - a0;
        while d < -PI {
            d += TAU;
        }
        while d > PI {
            d -= TAU;
        }
        if self.rng.next() < 0.15 && dist > 15.0 {
            d -= TAU * if d >= 0.0 { 1.0 } else { -1.0 };
        }
        let r = ((x0 - ox) * (x0 - ox) + (y0 - oy) * (y0 - oy)).sqrt();
        let arclen = d.abs() * r;
        let steps = 2i64.max(js_round(arclen / self.step_spacing()) as i64);
        for i in 1..=steps {
            let t = a0 + d * (i as f64) / (steps as f64);
            self.place(js_round(ox + r * t.cos()), js_round(oy + r * t.sin()));
        }
    }
}

// ---------------------------------------------------------------------------
// Base traversals
// ---------------------------------------------------------------------------

pub fn base(name: &str, px: &Pixels) -> Result<Vec<Coord>, String> {
    base_with_opts(name, px, &ConfigOpts::default())
}

/// Base traversal with the static setters the JS functions expose, e.g.
/// `BaseModes.FIBONACCI.center(x, y)` (ADR-027).
pub fn base_with_opts(name: &str, px: &Pixels, opts: &ConfigOpts) -> Result<Vec<Coord>, String> {
    match name {
        "ROWS" => Ok(rows(px)),
        "COLUMNS" => Ok(columns(px)),
        "DIAGONAL_TL" => Ok(diagonal(px, true)),
        "DIAGONAL_TR" => Ok(diagonal(px, false)),
        "RANDOM" => Ok(random_base(px)),
        "SQUARE_SPIRAL" => Ok(square_spiral(px)),
        "CIRCLE_SPIRAL" => Ok(circle_spiral(px)),
        "SQUARE_RINGS" => Ok(square_rings(px)),
        "HILBERT" => Ok(hilbert(px)),
        "HAMILTONIAN_SNAKE" => hamiltonian_snake(px),
        "HUMAN" => Ok(human(px)),
        "FIBONACCI" => Ok(fibonacci(px, opts.center)),
        "SPARSE_GRID" => Ok(sparse_grid(px)),
        "DOODLE" => Ok(doodle(px)),
        "HUMAN_DOODLE" => Ok(human_doodle(px)),
        "MANDELBROT" => Ok(mandelbrot(px)),
        "SIERPINSKI_TRIANGLE" => Ok(sierpinski(px)),
        "KALEIDOSCOPE" => Ok(kaleidoscope(px)),
        "MULTIRAY" => Ok(multiray(px)),
        "STRAIGHT_RAYS" => Ok(straight_rays(px)),
        "GG_TEXT" => Ok(gg_text(px)),
        _ => Err(format!("unknown base mode: {}", name)),
    }
}

fn rows(px: &Pixels) -> Vec<Coord> {
    let mut coords = Vec::new();
    for y in 0..px.height {
        for x in 0..px.width {
            coords.push(vec![x as f64, y as f64]);
        }
    }
    coords
}

fn columns(px: &Pixels) -> Vec<Coord> {
    let mut coords = Vec::new();
    for x in 0..px.width {
        for y in 0..px.height {
            coords.push(vec![x as f64, y as f64]);
        }
    }
    coords
}

fn diagonal(px: &Pixels, top_left: bool) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut coords = Vec::new();
    let max = w + h - 1;
    for d in 0..max {
        for y in 0..=d {
            let x = if top_left { d - y } else { w - 1 - (d - y) };
            if (top_left && x < w && y < h) || (!top_left && x >= 0 && y < h) {
                coords.push(vec![x as f64, y as f64]);
            }
        }
    }
    coords
}

fn random_base(px: &Pixels) -> Vec<Coord> {
    let mut coords = Vec::new();
    for y in 0..px.height {
        for x in 0..px.width {
            coords.push(vec![x as f64, y as f64]);
        }
    }
    let mut i = coords.len();
    while i > 1 {
        i -= 1;
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        coords.swap(i, j);
    }
    coords
}

fn square_spiral(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut coords = Vec::new();
    let mut x = (w as f64 / 2.0).trunc();
    let mut y = (h as f64 / 2.0).trunc();
    let (mut dx, mut dy) = (1.0, 0.0);
    let (mut segment, mut step, mut changes) = (1i64, 0i64, 0i64);
    let total = w * h;
    for _ in 0..total {
        if x >= 0.0 && x < w as f64 && y >= 0.0 && y < h as f64 {
            coords.push(vec![x, y]);
        }
        x += dx;
        y += dy;
        step += 1;
        if step == segment {
            step = 0;
            let t = dx;
            dx = -dy;
            dy = t;
            changes += 1;
            if changes & 1 == 0 {
                segment += 1;
            }
        }
    }
    coords
}

fn circle_spiral(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut coords = Vec::new();
    let cx = (w as f64 / 2.0).floor();
    let cy = (h as f64 / 2.0).floor();
    let mut angle: f64 = 0.0;
    let scale = 0.05;
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    loop {
        let radius = scale * angle;
        let x = (cx + angle.cos() * radius).floor() as i64;
        let y = (cy + angle.sin() * radius).floor() as i64;
        if x < 0 || y < 0 || x >= w || y >= h {
            if radius > w.max(h) as f64 {
                break;
            }
        } else if seen.insert((x, y)) {
            coords.push(vec![x as f64, y as f64]);
        }
        angle += 1.0 / radius.max(1.0);
    }
    coords
}

fn square_rings(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut coords = Vec::new();
    let cx = (w as f64 / 2.0).trunc() as i64;
    let cy = (h as f64 / 2.0).trunc() as i64;
    let m = cx.max(cy);
    for r in 0..=m {
        for x in (cx - r)..=(cx + r) {
            let (y1, y2) = (cy - r, cy + r);
            if x >= 0 && x < w && y1 >= 0 {
                coords.push(vec![x as f64, y1 as f64]);
            }
            if x >= 0 && x < w && y2 < h {
                coords.push(vec![x as f64, y2 as f64]);
            }
        }
        for y in (cy - r + 1)..=(cy + r - 1) {
            let (x1, x2) = (cx - r, cx + r);
            if x1 >= 0 && y >= 0 && y < h {
                coords.push(vec![x1 as f64, y as f64]);
            }
            if x2 < w && y >= 0 && y < h {
                coords.push(vec![x2 as f64, y as f64]);
            }
        }
    }
    coords
}

/// JS `d2xy`. Note the source bug: `y = s * ry` (assignment), not `y += s * ry`.
fn d2xy(n: i64, d: i64) -> (i64, i64) {
    let (mut x, mut y, mut t) = (0i64, 0i64, d);
    let mut s = 1i64;
    while s < n {
        let rx = 1 & (t >> 1);
        let ry = 1 & (t ^ rx);
        if ry == 0 {
            if rx == 1 {
                // JS calls rot(s, x, y, rx, ry): the complement uses `s`, not `n`.
                x = s - 1 - x;
                y = s - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        x += s * rx;
        y = s * ry;
        t >>= 2;
        s <<= 1;
    }
    (x, y)
}

fn hilbert(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut coords = Vec::new();
    // `1 << ceil(log2(max(w,h)))`; JS ToInt32(-Infinity) is 0, hence the clamp.
    let shift = ((w.max(h) as f64).log2().ceil() as i64).clamp(0, 62);
    let size = 1i64 << shift;
    let coord_count = w * h;
    let mut generated = 0i64;
    let mut i = 0i64;
    while generated < coord_count {
        let (x, y) = d2xy(size, i);
        if x < w && y < h {
            coords.push(vec![x as f64, y as f64]);
            generated += 1;
        }
        i += 1;
    }
    coords
}

fn in_sublattice(x: f64, y: f64, xmax: i64, ymax: i64) -> bool {
    x >= 0.0 && x <= xmax as f64 && y >= 0.0 && y <= ymax as f64
}

fn reverse_path(path: &mut [Coord], i1: usize, i2: usize) {
    let jlim = (i2 - i1).div_ceil(2);
    for j in 0..jlim {
        path.swap(i1 + j, i2 - j);
    }
}

fn backbite_left(
    path: &mut Vec<Coord>,
    left_end: &mut bool,
    step: (i64, i64),
    n: usize,
    xmax: i64,
    ymax: i64,
) -> usize {
    let nx = path[0][0] + step.0 as f64;
    let ny = path[0][1] + step.1 as f64;
    if in_sublattice(nx, ny, xmax, ymax) {
        let mut in_path = false;
        let mut j = 1usize;
        while j < n {
            if path[j][0] == nx && path[j][1] == ny {
                in_path = true;
                if j > 0 {
                    reverse_path(path, 0, j - 1);
                }
                break;
            }
            j += 2;
        }
        if !in_path {
            *left_end = !*left_end;
            reverse_path(path, 0, n - 1);
            path.push(vec![nx, ny]);
            return n + 1;
        }
    }
    n
}

fn backbite_right(
    path: &mut Vec<Coord>,
    step: (i64, i64),
    n: usize,
    xmax: i64,
    ymax: i64,
) -> usize {
    let nx = path[n - 1][0] + step.0 as f64;
    let ny = path[n - 1][1] + step.1 as f64;
    if in_sublattice(nx, ny, xmax, ymax) {
        let mut in_path = false;
        let mut j = n as i64 - 2;
        while j >= 0 {
            if path[j as usize][0] == nx && path[j as usize][1] == ny {
                in_path = true;
                reverse_path(path, (j as usize) + 1, n - 1);
                break;
            }
            j -= 2;
        }
        if !in_path {
            path.push(vec![nx, ny]);
            return n + 1;
        }
    }
    n
}

fn backbite(path: &mut Vec<Coord>, left_end: &mut bool, n: usize, xmax: i64, ymax: i64) -> usize {
    let choices = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)];
    let k = (random() * 4.0).floor() as usize;
    let step = choices[k.min(3)];
    if random() < 0.5 {
        backbite_left(path, left_end, step, n, xmax, ymax)
    } else {
        backbite_right(path, step, n, xmax, ymax)
    }
}

fn hamiltonian_snake(px: &Pixels) -> Result<Vec<Coord>, String> {
    let width = px.width;
    let height = px.height;
    if width % 2 != 0 || height % 2 != 0 {
        return Err("Width and height must both be even to generate a Hamiltonian cycle.".into());
    }
    // JS never terminates here (the closing `while` cannot reach `minDist`).
    if width <= 0 || height <= 0 {
        return Err("empty grid".into());
    }
    let (xmax, ymax) = (width - 1, height - 1);
    let mut path: Vec<Coord> = Vec::new();
    let mut left_end = true;
    path.push(vec![
        (random() * (xmax as f64 + 1.0)).floor(),
        (random() * (ymax as f64 + 1.0)).floor(),
    ]);
    let mut n = 1usize;
    let area = width * height;
    // JS does not truncate nattempts: `i < 128.416` runs 129 times.
    let nattempts = 10.0 * area as f64 * (2.0 + area as f64).ln().powi(2);
    while n < area as usize {
        let mut i = 0usize;
        while (i as f64) < nattempts {
            n = backbite(&mut path, &mut left_end, n, xmax, ymax);
            i += 1;
        }
    }
    let min_dist = 1.0 + (n % 2) as f64;
    while (path[n - 1][0] - path[0][0]).abs() + (path[n - 1][1] - path[0][1]).abs() != min_dist {
        n = backbite(&mut path, &mut left_end, n, xmax, ymax);
    }
    Ok(path)
}

fn human(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let mut p = Painter::new(w, h, Rng::Pinned, false);
    if w <= 0 || h <= 0 {
        // JS consumes one Math.random() and then produces no coordinates.
        let _ = p.random_index();
        return Vec::new();
    }
    let idx0 = p.random_index();
    let k0 = p.unvisited[idx0];
    let mut bx = k0 % w;
    let mut by = k0 / w;
    p.lx = bx as f64;
    p.ly = by as f64;
    p.place(bx as f64, by as f64);
    let mut unproductive = 0i64;
    let mut arc_steps = 0i64;
    while p.u > 0 {
        if p.rng.next() < 0.06 {
            let idx = p.random_index();
            let j = p.unvisited[idx];
            bx = j % w;
            by = j / w;
        } else if let Some(nk) = p.near(p.lx, p.ly) {
            bx = nk % w;
            by = nk / w;
        }
        if p.u == 0 {
            break;
        }
        let r = p.rng.next();
        let (rx, ry) = if r < 0.38 {
            (
                3.0 + (p.rng.next() * 26.0).trunc(),
                2.0 + (p.rng.next() * 8.0).trunc(),
            )
        } else if r < 0.76 {
            (
                2.0 + (p.rng.next() * 8.0).trunc(),
                3.0 + (p.rng.next() * 26.0).trunc(),
            )
        } else {
            (
                3.0 + (p.rng.next() * 14.0).trunc(),
                3.0 + (p.rng.next() * 14.0).trunc(),
            )
        };
        let phi = p.rng.next() * PI;
        let span = (1.5 + p.rng.next() * 0.45) * PI;
        let t0 = p.rng.next() * TAU;
        let (a, b) = (rx * phi.cos(), ry * phi.sin());
        let (c, d) = (rx * phi.sin(), ry * phi.cos());
        let step_v = p.step_spacing();
        let w_scale = if step_v > 3.2 { 0.25 } else { 1.0 };
        let step_arc = step_v / rx.max(ry);
        let (cd, sd) = (step_arc.cos(), step_arc.sin());
        let f1 = 1.0 + p.rng.next() * 1.5;
        let pp1 = p.rng.next() * TAU;
        let f2 = 3.0 + p.rng.next() * 2.0;
        let pp2 = p.rng.next() * TAU;
        let (sw1, cw1) = ((f1 * step_arc).sin(), (f1 * step_arc).cos());
        let (sw2, cw2) = ((f2 * step_arc).sin(), (f2 * step_arc).cos());
        let (mut ct, mut st) = (t0.cos(), t0.sin());
        let (mut w1, mut c1) = ((t0 * f1 + pp1).sin(), (t0 * f1 + pp1).cos());
        let (mut w2, mut c2) = ((t0 * f2 + pp2).sin(), (t0 * f2 + pp2).cos());
        let wob0 = 1.0 + 0.06 * w1 + 0.025 * w2;
        let cx1 = bx as f64 + js_round(wob0 * (a * ct - b * st));
        let cy1 = by as f64 + js_round(wob0 * (c * ct + d * st));
        p.curve(p.lx, p.ly, cx1, cy1);
        let before = p.u;
        let s0 = arc_steps;
        let mut t = t0;
        while t < t0 + span {
            arc_steps += 1;
            let wob = 1.0 + w_scale * (0.06 * w1 + 0.025 * w2);
            let ox = a * ct - b * st;
            let oy = c * ct + d * st;
            p.place(
                bx as f64 + js_round(wob * ox),
                by as f64 + js_round(wob * oy),
            );
            let nct = ct * cd - st * sd;
            let nst = st * cd + ct * sd;
            ct = nct;
            st = nst;
            let nw1 = w1 * cw1 + c1 * sw1;
            let nc1 = c1 * cw1 - w1 * sw1;
            w1 = nw1;
            c1 = nc1;
            let nw2 = w2 * cw2 + c2 * sw2;
            let nc2 = c2 * cw2 - w2 * sw2;
            w2 = nw2;
            c2 = nc2;
            t += step_arc;
        }
        let placed = before as i64 - p.u as i64;
        if placed <= 4
            || arc_steps > p.coords.len() as i64 * 8 + 20000
            || arc_steps - s0 > placed * 30 + 200
        {
            unproductive += 1;
            if unproductive >= 6 {
                while p.u > 0 {
                    let fk = match p.near(p.lx, p.ly) {
                        Some(v) => v,
                        None => break,
                    };
                    let (tx, ty) = (fk % w, fk / w);
                    p.curve(p.lx, p.ly, tx as f64, ty as f64);
                }
                break;
            }
        } else {
            unproductive = 0;
        }
        bx = p.lx as i64;
        by = p.ly as i64;
    }
    p.coords
}

fn fibonacci(px: &Pixels, center: Option<(f64, f64)>) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    // JS: `fn.cx ?? Math.floor(pixels.width / 2)`.
    let cx = center.map_or((w as f64 / 2.0).floor(), |c| c.0);
    let cy = center.map_or((h as f64 / 2.0).floor(), |c| c.1);
    let n = (w * h) as usize;
    let phi = (1.0 + 5.0f64.sqrt()) / 2.0;
    let k = (PI / 2.0) / phi.ln();
    let mut items: Vec<(f64, f64, Coord)> = Vec::with_capacity(n);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let th = dy.atan2(dx);
            let ts = if r < 0.5 { 0.0 } else { r.ln() * k };
            let mut d = th - ts;
            d -= TAU * js_round(d / TAU);
            items.push((d.abs(), r, vec![x as f64, y as f64]));
        }
    }
    items.sort_by(|a, b| ord_cmp(a.0, b.0).then_with(|| ord_cmp(a.1, b.1)));
    items.into_iter().map(|(_, _, c)| c).collect()
}

fn sparse_grid(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let n = (w * h) as usize;
    let gap = 3i64.max(js_round(w.min(h) as f64 / 10.0) as i64);
    let mut coords = Vec::new();
    let mut seen = vec![false; n];
    for y in 0..h {
        for x in 0..w {
            if x % gap == 0 || y % gap == 0 {
                coords.push(vec![x as f64, y as f64]);
                seen[(y * w + x) as usize] = true;
            }
        }
    }
    let mut rest: Vec<(i64, i64, i64)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !seen[(y * w + x) as usize] {
                let (gx, gy) = (x % gap, y % gap);
                let d = gx.min(gap - 1 - gx) + gy.min(gap - 1 - gy);
                rest.push((x, y, d));
            }
        }
    }
    rest.sort_by_key(|v| v.2);
    for (x, y, _) in rest {
        coords.push(vec![x as f64, y as f64]);
    }
    coords
}

fn doodle_rnd(seed: &mut u32) -> f64 {
    // The DOODLE PRNG is local (seed 42), independent of `Math.random()`.
    *seed = seed.wrapping_add(0x6D2B_79F5);
    let mut t = (*seed ^ (*seed >> 15)).wrapping_mul(1 | *seed);
    t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
}

fn doodle_add(coords: &mut Vec<Coord>, seen: &mut [bool], w: i64, h: i64, x: f64, y: f64) {
    if x >= 0.0 && x < w as f64 && y >= 0.0 && y < h as f64 {
        let k = (trunc_i(y) * w + trunc_i(x)) as usize;
        if !seen[k] {
            seen[k] = true;
            coords.push(vec![x, y]);
        }
    }
}

fn doodle(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let n = (w * h) as usize;
    let mut coords = Vec::new();
    let mut seen = vec![false; n];
    let mut seed = 42u32;
    let strokes = 6i64.max(js_round((w * h) as f64 / 400.0) as i64);
    let step_base = 1.5f64.max(w.min(h) as f64 / 60.0);
    let total_steps = 30000i64.max((w * h) * 12) as f64;
    for _ in 0..strokes {
        let mut x = doodle_rnd(&mut seed) * w as f64;
        let mut y = doodle_rnd(&mut seed) * h as f64;
        let mut ang = doodle_rnd(&mut seed) * TAU;
        let steps = js_round(total_steps / strokes as f64) as i64;
        for _ in 0..steps {
            ang += (doodle_rnd(&mut seed) - 0.5) * 0.6;
            if doodle_rnd(&mut seed) < 0.02 {
                ang += (doodle_rnd(&mut seed) - 0.5) * PI;
            }
            if doodle_rnd(&mut seed) < 0.01 {
                ang += PI;
            }
            let step = step_base * (0.5 + doodle_rnd(&mut seed));
            let mut nx = x + ang.cos() * step;
            let mut ny = y + ang.sin() * step;
            if nx < 0.0 {
                nx = -nx;
                ang = PI - ang;
            }
            if nx >= w as f64 {
                nx = 2.0 * (w as f64 - 1.0) - nx;
                ang = PI - ang;
            }
            if ny < 0.0 {
                ny = -ny;
                ang = -ang;
            }
            if ny >= h as f64 {
                ny = 2.0 * (h as f64 - 1.0) - ny;
                ang = -ang;
            }
            let (x0, y0) = (js_round(x), js_round(y));
            let (x1, y1) = (js_round(nx), js_round(ny));
            let ln = (x1 - x0).abs().max((y1 - y0).abs());
            for k in 1..=(ln as i64) {
                let kf = k as f64;
                doodle_add(
                    &mut coords,
                    &mut seen,
                    w,
                    h,
                    x0 + js_round((x1 - x0) * kf / ln),
                    y0 + js_round((y1 - y0) * kf / ln),
                );
            }
            doodle_add(&mut coords, &mut seen, w, h, x1, y1);
            x = nx;
            y = ny;
        }
    }
    let mut rest: Vec<(i64, i64, i64)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !seen[(y * w + x) as usize] {
                let d = x.min(w - 1 - x).min(y.min(h - 1 - y));
                rest.push((x, y, d));
            }
        }
    }
    rest.sort_by_key(|x| std::cmp::Reverse(x.2));
    for (x, y, _) in rest {
        coords.push(vec![x as f64, y as f64]);
    }
    coords
}

fn human_doodle(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let n = (w * h) as usize;
    let mut p = Painter::new(w, h, Rng::Seeded(20260815), true);
    if w <= 0 || h <= 0 {
        let _ = p.random_index();
        return Vec::new();
    }
    let idx0 = p.random_index();
    let k0 = p.unvisited[idx0];
    let mut bx = k0 % w;
    let mut by = k0 / w;
    p.lx = bx as f64;
    p.ly = by as f64;
    p.place(bx as f64, by as f64);
    let mut unproductive = 0i64;
    let mut arc_steps = 0i64;
    while p.u > 0 {
        if p.rng.next() < 0.06 {
            let idx = p.random_index();
            let j = p.unvisited[idx];
            bx = j % w;
            by = j / w;
        } else if let Some(nk) = p.near(p.lx, p.ly) {
            bx = nk % w;
            by = nk / w;
        }
        if p.u == 0 {
            break;
        }
        let r = p.rng.next();
        let (rx, ry) = if r < 0.38 {
            (
                3.0 + (p.rng.next() * 26.0).trunc(),
                2.0 + (p.rng.next() * 8.0).trunc(),
            )
        } else if r < 0.76 {
            (
                2.0 + (p.rng.next() * 8.0).trunc(),
                3.0 + (p.rng.next() * 26.0).trunc(),
            )
        } else {
            (
                3.0 + (p.rng.next() * 14.0).trunc(),
                3.0 + (p.rng.next() * 14.0).trunc(),
            )
        };
        let phi = p.rng.next() * PI;
        let span = (0.7 + p.rng.next() * 0.5) * PI;
        let t0 = p.rng.next() * TAU;
        let (a, b) = (rx * phi.cos(), ry * phi.sin());
        let (c, d) = (rx * phi.sin(), ry * phi.cos());
        let step_v = p.step_spacing();
        let w_scale = if step_v > 3.2 { 0.25 } else { 1.0 };
        let step_arc = step_v / rx.max(ry);
        let (cd, sd) = (step_arc.cos(), step_arc.sin());
        let f1 = 1.0 + p.rng.next() * 1.5;
        let pp1 = p.rng.next() * TAU;
        let f2 = 3.0 + p.rng.next() * 2.0;
        let pp2 = p.rng.next() * TAU;
        let (sw1, cw1) = ((f1 * step_arc).sin(), (f1 * step_arc).cos());
        let (sw2, cw2) = ((f2 * step_arc).sin(), (f2 * step_arc).cos());
        let (ct, st) = (t0.cos(), t0.sin());
        let (mut w1, mut c1) = ((t0 * f1 + pp1).sin(), (t0 * f1 + pp1).cos());
        let (mut w2, mut c2) = ((t0 * f2 + pp2).sin(), (t0 * f2 + pp2).cos());
        let wob0 = 1.0 + 0.06 * w1 + 0.025 * w2;
        let cx1 = bx as f64 + js_round(wob0 * (a * ct - b * st));
        let cy1 = by as f64 + js_round(wob0 * (c * ct + d * st));
        p.curve(p.lx, p.ly, cx1, cy1);
        let before = p.u;
        let s0 = arc_steps;
        let passes = 1 + (p.rng.next() * 2.0).trunc() as i64;
        for pass in 0..passes {
            let pt0 = t0 + pass as f64 * span * 0.5;
            let pend = pt0 + span;
            let (mut cpt, mut spt) = (pt0.cos(), pt0.sin());
            let ccx = bx as f64 + (p.rng.next() * 2.0 - 1.0) * 1.6;
            let ccy = by as f64 + (p.rng.next() * 2.0 - 1.0) * 1.6;
            let mut t = pt0;
            while t < pend {
                arc_steps += 1;
                let wob = 1.0 + w_scale * (0.06 * w1 + 0.025 * w2);
                if p.rng.next() >= 0.14 {
                    let ox = a * cpt - b * spt;
                    let oy = c * cpt + d * spt;
                    let rx = p.rng.next();
                    let ry = p.rng.next();
                    p.place(
                        js_round(ccx + wob * ox + (rx * 2.0 - 1.0) * 0.35),
                        js_round(ccy + wob * oy + (ry * 2.0 - 1.0) * 0.35),
                    );
                }
                let nct = cpt * cd - spt * sd;
                let nst = spt * cd + cpt * sd;
                cpt = nct;
                spt = nst;
                let nw1 = w1 * cw1 + c1 * sw1;
                let nc1 = c1 * cw1 - w1 * sw1;
                w1 = nw1;
                c1 = nc1;
                let nw2 = w2 * cw2 + c2 * sw2;
                let nc2 = c2 * cw2 - w2 * sw2;
                w2 = nw2;
                c2 = nc2;
                t += step_arc;
            }
        }
        let placed = before as i64 - p.u as i64;
        if placed <= 4
            || arc_steps > (n as i64 - p.u as i64) * 8 + 20000
            || arc_steps - s0 > placed * 30 + 200
        {
            unproductive += 1;
            if unproductive >= 6 {
                while p.u > 0 {
                    let fk = match p.near(p.lx, p.ly) {
                        Some(v) => v,
                        None => break,
                    };
                    let (tx, ty) = (fk % w, fk / w);
                    p.curve(p.lx, p.ly, tx as f64, ty as f64);
                }
                break;
            }
        } else {
            unproductive = 0;
        }
        bx = p.lx as i64;
        by = p.ly as i64;
    }
    p.coords
}

fn mandelbrot(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let scale = w.max(h) as f64 / 3.0;
    let max_iter = 80i64;
    let mut items: Vec<(i64, Coord)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let cr = (x as f64 - w as f64 / 2.0) / scale - 0.5;
            let ci = (y as f64 - h as f64 / 2.0) / scale;
            let (mut zr, mut zi, mut it) = (0.0, 0.0, 0i64);
            while it < max_iter && zr * zr + zi * zi <= 4.0 {
                let nzr = zr * zr - zi * zi + cr;
                zi = 2.0 * zr * zi + ci;
                zr = nzr;
                it += 1;
            }
            items.push((it, vec![x as f64, y as f64]));
        }
    }
    items.sort_by_key(|x| std::cmp::Reverse(x.0));
    items.into_iter().map(|(_, c)| c).collect()
}

fn sierpinski_depth(mut u: f64, mut v: f64) -> i64 {
    let mut d = 0i64;
    while d < 32 {
        if u >= 0.5 {
            u = 2.0 * u - 1.0;
            v *= 2.0;
        } else if v >= 0.5 {
            u *= 2.0;
            v = 2.0 * v - 1.0;
        } else if u + v < 0.5 {
            u *= 2.0;
            v *= 2.0;
        } else {
            return d;
        }
        d += 1;
    }
    d
}

fn sierpinski(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let (ww, hh) = ((w - 1) as f64, (h - 1) as f64);
    let mut rest: Vec<(i64, i64, i64)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let u = x as f64 / ww;
            let v = y as f64 / hh;
            if u + v <= 1.000001 {
                rest.push((x, y, sierpinski_depth(u, v)));
            } else {
                rest.push((x, y, -1));
            }
        }
    }
    rest.sort_by_key(|x| std::cmp::Reverse(x.2));
    rest.into_iter()
        .map(|(x, y, _)| vec![x as f64, y as f64])
        .collect()
}

fn kaleidoscope(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let half = PI / 8.0;
    let mut items: Vec<(f64, f64, Coord)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = dy.atan2(dx);
            a -= TAU * js_round(a / TAU);
            let mut sector = (a / (half * 2.0)).floor() as i64;
            if sector < 0 {
                sector += 8;
            }
            let mut fa = a - sector as f64 * half * 2.0;
            if fa > half {
                fa = half * 2.0 - fa;
            }
            items.push((fa, r, vec![x as f64, y as f64]));
        }
    }
    items.sort_by(|a, b| ord_cmp(a.0, b.0).then_with(|| ord_cmp(a.1, b.1)));
    items.into_iter().map(|(_, _, c)| c).collect()
}

fn multiray(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let dirs = [
        (1i64, 0i64),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];
    let mut items: Vec<(i64, f64, Coord)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let (mut best, mut bd) = (0i64, f64::INFINITY);
            for (d, dir) in dirs.iter().enumerate() {
                let nx = dx * dir.1 as f64 - dy * dir.0 as f64;
                let ny = dx * dir.0 as f64 + dy * dir.1 as f64;
                let dist = ny.atan2(nx).abs();
                if dist < bd {
                    bd = dist;
                    best = d as i64;
                }
            }
            items.push((best, r, vec![x as f64, y as f64]));
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| ord_cmp(a.1, b.1)));
    items.into_iter().map(|(_, _, c)| c).collect()
}

fn straight_add(coords: &mut Vec<Coord>, seen: &mut [bool], w: i64, h: i64, x: f64, y: f64) {
    if x >= 0.0 && x < w as f64 && y >= 0.0 && y < h as f64 {
        let k = (trunc_i(y) * w + trunc_i(x)) as usize;
        if !seen[k] {
            seen[k] = true;
            coords.push(vec![x, y]);
        }
    }
}

fn bresenham(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<Coord> {
    let mut pts = Vec::new();
    let (mut x, mut y) = (x0, y0);
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        pts.push(vec![x as f64, y as f64]);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    pts
}

fn straight_rays(px: &Pixels) -> Vec<Coord> {
    let w = px.width;
    let h = px.height;
    let n = (w * h) as usize;
    let mut coords = Vec::new();
    let mut seen = vec![false; n];
    let cy = (h as f64 / 2.0).floor() as i64;
    let lines = [
        bresenham(0, 0, w - 1, h - 1),
        bresenham(w - 1, 0, 0, h - 1),
        bresenham(w - 1, h - 1, 0, 0),
        bresenham(0, h - 1, w - 1, 0),
        bresenham(0, cy - 1, w - 1, cy - 1),
        bresenham(0, cy + 1, w - 1, cy + 1),
        bresenham(0, cy, w - 1, cy),
    ];
    let mut max_len = 0usize;
    for line in &lines {
        if line.len() > max_len {
            max_len = line.len();
        }
    }
    for i in 0..max_len {
        for line in &lines {
            if i < line.len() {
                straight_add(&mut coords, &mut seen, w, h, line[i][0], line[i][1]);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let k = (y * w + x) as usize;
            if !seen[k] {
                coords.push(vec![x as f64, y as f64]);
            }
        }
    }
    coords
}

fn gg_text(px: &Pixels) -> Vec<Coord> {
    let pattern = [
        [1, 1, 1, 0, 1, 1, 1],
        [1, 0, 0, 0, 1, 0, 0],
        [1, 0, 1, 0, 1, 0, 1],
        [1, 1, 1, 0, 1, 1, 1],
    ];
    let mut coords = Vec::new();
    let mut by = 0i64;
    while by < px.height {
        let mut bx = 0i64;
        while bx < px.width {
            for (y, row) in pattern.iter().enumerate() {
                for (x, &bit) in row.iter().enumerate() {
                    if bit != 0 {
                        let (pxx, pyy) = (bx + x as i64, by + y as i64);
                        if pxx < px.width && pyy < px.height {
                            coords.push(vec![pxx as f64, pyy as f64]);
                        }
                    }
                }
            }
            bx += 9;
        }
        by += 6;
    }
    coords
}

// ---------------------------------------------------------------------------
// Config modifiers
// ---------------------------------------------------------------------------

const UNDEF_PUSH: &str = "Cannot read properties of undefined (reading 'push')";

pub fn config(
    name: &str,
    coords: &[Coord],
    px: &Pixels,
    hypot: bool,
    base: Option<&str>,
    opts: &ConfigOpts,
) -> Result<Vec<Coord>, String> {
    match name {
        "REVERSE" => Ok(reverse(coords)),
        "ROTATE" => Ok(rotate(coords, px, opts)),
        "CHECKERED" => Ok(checkered(coords)),
        "CHECKERED_3PX" => Ok(checkered_3px(coords)),
        "SNAKE" => snake(coords, px),
        "ANGLE_CW" => Ok(angle_sort(coords, px, true)),
        "ANGLE_CCW" => Ok(angle_sort(coords, px, false)),
        "CENTRAL_SORT" => central_sort(coords, px, hypot, base, opts),
        "DIAMOND_SORT" => Ok(diamond_sort(coords, px, opts)),
        "REVERSE_ROWS" => reverse_rows(coords, px),
        "OFFSET" => offset(coords, opts),
        "SPLICE" => Ok(splice(coords, opts)),
        "SHUFFLE_ROWS" => shuffle_rows(coords, px),
        "SHUFFLE_COLUMNS" => shuffle_columns(coords, px),
        "MIRROR" => Ok(mirror(coords, px, opts)),
        "STEP" => Ok(step(coords, opts)),
        "SORT_BY_COLOR" => sort_by_color(coords, px),
        _ => Err(format!("unknown config: {}", name)),
    }
}

fn reverse(coords: &[Coord]) -> Vec<Coord> {
    let mut out = coords.to_vec();
    out.reverse();
    out
}

fn rotate(coords: &[Coord], px: &Pixels, opts: &ConfigOpts) -> Vec<Coord> {
    let mut cx = (px.width as f64 / 2.0).floor();
    let mut cy = (px.height as f64 / 2.0).floor();
    let mut angle = PI / 2.0;
    // The shim calls the JS setters in JSON key order; degrees and radians
    // write the same field, so the last one in insertion order wins (ADR-027).
    if opts.order.is_empty() {
        if let Some(c) = opts.center {
            cx = c.0;
            cy = c.1;
        }
        if let Some(deg) = opts.degrees {
            angle = deg * PI / 180.0;
        }
        if let Some(rad) = opts.radians {
            angle = rad;
        }
    } else {
        for key in &opts.order {
            match key.as_str() {
                "center" => {
                    if let Some(c) = opts.center {
                        cx = c.0;
                        cy = c.1;
                    }
                }
                "degrees" => {
                    if let Some(deg) = opts.degrees {
                        angle = deg * PI / 180.0;
                    }
                }
                "radians" => {
                    if let Some(rad) = opts.radians {
                        angle = rad;
                    }
                }
                _ => {}
            }
        }
    }
    let (cos, sin) = (angle.cos(), angle.sin());
    coords
        .iter()
        .map(|c| {
            let dx = c[0] - cx;
            let dy = c[1] - cy;
            vec![
                js_round(cx + dx * cos - dy * sin),
                js_round(cy + dx * sin + dy * cos),
            ]
        })
        .collect()
}

fn checkered(coords: &[Coord]) -> Vec<Coord> {
    let mut first = Vec::new();
    let mut second = Vec::new();
    for c in coords {
        if (trunc_i(c[0]) + trunc_i(c[1])) & 1 != 0 {
            second.push(c.clone());
        } else {
            first.push(c.clone());
        }
    }
    first.extend(second);
    first
}

fn checkered_3px(coords: &[Coord]) -> Vec<Coord> {
    let mut groups: Vec<Vec<Coord>> = (0..16).map(|_| Vec::new()).collect();
    for c in coords {
        let gx = c[0] % 4.0;
        let gy = c[1] % 4.0;
        let idx = (gx * 4.0 + gy) as i64;
        // JS would attach negatives to unused array properties; the 0..16
        // concatenation below never reads them.
        if (0..16).contains(&idx) {
            groups[idx as usize].push(c.clone());
        }
    }
    groups.into_iter().flatten().collect()
}

fn row_index(y: f64, height: i64) -> Result<usize, String> {
    if y < 0.0 || y >= height as f64 || y.fract() != 0.0 {
        Err(UNDEF_PUSH.into())
    } else {
        Ok(y as usize)
    }
}

fn snake(coords: &[Coord], px: &Pixels) -> Result<Vec<Coord>, String> {
    let mut rows: Vec<Vec<Coord>> = (0..px.height).map(|_| Vec::new()).collect();
    for c in coords {
        let r = row_index(c[1], px.height)?;
        rows[r].push(c.clone());
    }
    let mut result = Vec::new();
    for (y, row) in rows.into_iter().enumerate() {
        if y & 1 == 0 {
            result.extend(row);
        } else {
            let mut row = row;
            row.reverse();
            result.extend(row);
        }
    }
    Ok(result)
}

fn angle_sort(coords: &[Coord], px: &Pixels, clockwise: bool) -> Vec<Coord> {
    let cx = px.width as f64 / 2.0;
    let cy = px.height as f64 / 2.0;
    let mut items: Vec<(f64, Coord)> = coords
        .iter()
        .map(|c| ((c[1] - cy).atan2(c[0] - cx), c.clone()))
        .collect();
    if clockwise {
        items.sort_by(|a, b| ord_cmp(a.0, b.0));
    } else {
        items.sort_by(|a, b| ord_cmp(b.0, a.0));
    }
    items.into_iter().map(|(_, c)| c).collect()
}

fn central_sort(
    coords: &[Coord],
    px: &Pixels,
    hypot: bool,
    base: Option<&str>,
    opts: &ConfigOpts,
) -> Result<Vec<Coord>, String> {
    if !hypot {
        return Err("nhypot is not a function".into());
    }
    let cx = opts
        .center
        .map(|c| c.0)
        .unwrap_or((px.width as f64 / 2.0).floor());
    let cy = opts
        .center
        .map(|c| c.1)
        .unwrap_or((px.height as f64 / 2.0).floor());
    let jitter = base == Some("RANDOM");
    let mut items: Vec<(f64, Coord)> = Vec::with_capacity(coords.len());
    for c in coords {
        let dx = c[0] - cx;
        let dy = c[1] - cy;
        let mut d = dx.hypot(dy);
        if jitter {
            d += (random() * 5.0).floor() - 3.0;
        }
        items.push((d, c.clone()));
    }
    items.sort_by(|a, b| ord_cmp(a.0, b.0));
    Ok(items.into_iter().map(|(_, c)| c).collect())
}

fn diamond_sort(coords: &[Coord], px: &Pixels, opts: &ConfigOpts) -> Vec<Coord> {
    let cx = opts
        .center
        .map(|c| c.0)
        .unwrap_or((px.width as f64 / 2.0).floor());
    let cy = opts
        .center
        .map(|c| c.1)
        .unwrap_or((px.height as f64 / 2.0).floor());
    let mut items: Vec<(f64, Coord)> = coords
        .iter()
        .map(|c| ((c[0] - cx).abs() + (c[1] - cy).abs(), c.clone()))
        .collect();
    items.sort_by(|a, b| ord_cmp(a.0, b.0));
    items.into_iter().map(|(_, c)| c).collect()
}

fn reverse_rows(coords: &[Coord], px: &Pixels) -> Result<Vec<Coord>, String> {
    let mut rows: Vec<Vec<Coord>> = (0..px.height).map(|_| Vec::new()).collect();
    for c in coords {
        let r = row_index(c[1], px.height)?;
        rows[r].push(vec![c[0], c[1]]);
    }
    Ok(rows
        .into_iter()
        .flat_map(|mut row| {
            row.reverse();
            row
        })
        .collect())
}

fn offset(coords: &[Coord], opts: &ConfigOpts) -> Result<Vec<Coord>, String> {
    let n = coords.len();
    if n == 0 {
        return Ok(coords.to_vec());
    }
    let percent = opts.percent.unwrap_or(0.0);
    if !(0.0..=100.0).contains(&percent) {
        return Err("percent must be 0-100".into());
    }
    let nf = n as f64;
    let mut real_offset = 0.0;
    if percent > 0.0 {
        real_offset = (nf * percent / 100.0).floor();
    } else if let Some(amount) = opts.amount {
        if amount != 0.0 {
            real_offset = ((amount % nf) + nf) % nf;
        }
    }
    let k = (real_offset as usize) % n;
    if k == 0 {
        return Ok(coords.to_vec());
    }
    let mut out = Vec::with_capacity(n);
    out.extend_from_slice(&coords[k..]);
    out.extend_from_slice(&coords[..k]);
    Ok(out)
}

fn splice(coords: &[Coord], opts: &ConfigOpts) -> Vec<Coord> {
    let n = coords.len();
    if n == 0 {
        return coords.to_vec();
    }
    let nf = n as f64;
    let s = opts.start.unwrap_or(0.0).max(0.0).min(nf);
    let e = opts.end.unwrap_or(-1.0);
    let amt = opts.amount.unwrap_or(0.0).max(0.0).min(nf - s);
    let remove = opts.remove.unwrap_or(true);
    let mut out = Vec::new();
    if e >= 0.0 {
        let end = s.max(e.min(nf));
        let (si, ei) = (s as usize, end as usize);
        if remove {
            out.extend_from_slice(&coords[..si]);
            out.extend_from_slice(&coords[ei..]);
        } else {
            out.extend_from_slice(&coords[si..ei]);
        }
    } else {
        let si = s as usize;
        let stop = ((s + amt) as usize).min(n);
        if remove {
            out.extend_from_slice(&coords[..si]);
            out.extend_from_slice(&coords[stop..]);
        } else {
            out.extend_from_slice(&coords[si..stop]);
        }
    }
    out
}

fn shuffle_rows(coords: &[Coord], px: &Pixels) -> Result<Vec<Coord>, String> {
    let mut rows: Vec<Vec<Coord>> = (0..px.height).map(|_| Vec::new()).collect();
    for c in coords {
        let r = row_index(c[1], px.height)?;
        rows[r].push(vec![c[0], c[1]]);
    }
    for i in (1..rows.len()).rev() {
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        rows.swap(i, j);
    }
    Ok(rows.into_iter().flatten().collect())
}

fn shuffle_columns(coords: &[Coord], px: &Pixels) -> Result<Vec<Coord>, String> {
    let mut cols: Vec<Vec<Coord>> = (0..px.width).map(|_| Vec::new()).collect();
    for c in coords {
        let x = c[0];
        if x < 0.0 || x >= px.width as f64 || x.fract() != 0.0 {
            return Err(UNDEF_PUSH.into());
        }
        cols[x as usize].push(vec![c[0], c[1]]);
    }
    for i in (1..cols.len()).rev() {
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        cols.swap(i, j);
    }
    Ok(cols.into_iter().flatten().collect())
}

fn mirror(coords: &[Coord], px: &Pixels, opts: &ConfigOpts) -> Vec<Coord> {
    if opts.vertical {
        coords
            .iter()
            .map(|c| vec![c[0], (px.height - 1) as f64 - c[1]])
            .collect()
    } else {
        coords
            .iter()
            .map(|c| vec![(px.width - 1) as f64 - c[0], c[1]])
            .collect()
    }
}

fn step(coords: &[Coord], opts: &ConfigOpts) -> Vec<Coord> {
    let n = coords.len();
    if n == 0 {
        return coords.to_vec();
    }
    let every = opts.every.unwrap_or(1.0).max(1.0);
    let remove = opts.remove.unwrap_or(true);
    if remove {
        coords
            .iter()
            .enumerate()
            .filter(|(i, _)| (*i as f64) % every == 0.0)
            .map(|(_, c)| c.clone())
            .collect()
    } else {
        let mut keep = Vec::new();
        let mut skip = Vec::new();
        for (i, c) in coords.iter().enumerate() {
            if (i as f64) % every == 0.0 {
                keep.push(c.clone());
            } else {
                skip.push(c.clone());
            }
        }
        keep.extend(skip);
        keep
    }
}

fn sort_by_color(coords: &[Coord], px: &Pixels) -> Result<Vec<Coord>, String> {
    let mut items: Vec<(f64, Coord)> = Vec::with_capacity(coords.len());
    for c in coords {
        let (x, y) = (c[0], c[1]);
        // JS indexes `pixels.pixels[x][y]`; the `?? 0` guards only the value,
        // not a missing row, so a missing outer row throws a TypeError.
        let val = if x >= 0.0 && y >= 0.0 {
            let xi = x as usize;
            let yi = y as usize;
            let row = px
                .pixels
                .get(xi)
                .ok_or("Cannot read properties of undefined (reading '0')")?;
            row.get(yi).copied().unwrap_or(0.0)
        } else {
            0.0
        };
        items.push((val, c.clone()));
    }
    items.sort_by(|a, b| ord_cmp(a.0, b.0));
    Ok(items.into_iter().map(|(_, c)| c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-026 item 1: the JS never returns on 0x0; the port deliberately
    /// returns an error. `hang-child.js` documents the non-termination.
    #[test]
    fn empty_hamiltonian_returns_error_instead_of_hanging() {
        let px = Pixels {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        };
        assert_eq!(hamiltonian_snake(&px).err().as_deref(), Some("empty grid"));
    }

    /// ADR-027: degrees/radians are applied in JSON key order.
    #[test]
    fn rotate_setter_order_is_preserved() {
        let px = Pixels {
            width: 4,
            height: 4,
            pixels: Vec::new(),
        };
        let coords = vec![vec![0.0, 0.0], vec![2.0, 0.0], vec![0.0, 2.0]];
        let mut opts = ConfigOpts {
            order: vec!["radians".into(), "degrees".into()],
            radians: Some(1.0),
            degrees: Some(45.0),
            ..Default::default()
        };
        let first = rotate(&coords, &px, &opts);
        opts.order = vec!["degrees".into(), "radians".into()];
        let second = rotate(&coords, &px, &opts);
        assert_ne!(first, second);
    }
}
