//! 毛筆字：把字型的輪廓填進一張濃淡圖。
//!
//! 字型是 Ma Shan Zheng（SIL Open Font License 1.1，全文在 font/OFL.txt）。
use crate::image::Field;
use std::sync::OnceLock;
use ttf_parser::{Face, OutlineBuilder};

fn face() -> &'static Face<'static> {
    static F: OnceLock<Face<'static>> = OnceLock::new();
    F.get_or_init(|| Face::parse(include_bytes!("../font/MaShanZheng-Regular.ttf"), 0).expect("字型讀不出來"))
}

/// 把輪廓收集成折線，用來填滿。
struct Pen {
    ox: f32,
    oy: f32,
    k: f32,
    at: (f32, f32),
    from: (f32, f32),
    edges: Vec<[f32; 4]>,
}
impl Pen {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.k, self.oy - y * self.k)
    }
    fn go(&mut self, q: (f32, f32)) {
        self.edges.push([self.at.0, self.at.1, q.0, q.1]);
        self.at = q;
    }
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.at = self.p(x, y);
        self.from = self.at;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let q = self.p(x, y);
        self.go(q);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, c, b) = (self.at, self.p(x1, y1), self.p(x, y));
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            self.go((u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, c, d, b) = (self.at, self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            self.go((w[0] * a.0 + w[1] * c.0 + w[2] * d.0 + w[3] * b.0, w[0] * a.1 + w[1] * c.1 + w[2] * d.1 + w[3] * b.1));
        }
    }
    fn close(&mut self) {
        let f = self.from;
        self.go(f);
    }
}

fn trace(text: &str, x: f32, base: f32, size: f32) -> (Pen, f32) {
    let f = face();
    let k = size / f.units_per_em() as f32;
    let mut pen = Pen { ox: x, oy: base, k, at: (0.0, 0.0), from: (0.0, 0.0), edges: vec![] };
    for c in text.chars() {
        let g = f.glyph_index(c).unwrap_or_else(|| panic!("字型裡沒有「{c}」"));
        f.outline_glyph(g, &mut pen);
        pen.ox += f.glyph_hor_advance(g).unwrap_or(0) as f32 * k;
    }
    let w = pen.ox - x;
    (pen, w)
}

pub fn width(text: &str, size: f32) -> f32 {
    trace(text, 0.0, 0.0, size).1
}

/// 填進濃淡圖。座標與字級的單位都是格；回傳寬度。
pub fn write(f: &mut Field, text: &str, x: f32, base: f32, size: f32) -> f32 {
    let (pen, w) = trace(text, x, base, size);
    fill(f, &pen.edges);
    w
}

/// 填滿一圈或多圈折線（非零環繞）。
pub fn fill(f: &mut Field, edges: &[[f32; 4]]) {
    const SUB: usize = 5;
    let lo = edges.iter().map(|e| e[1].min(e[3])).fold(f32::MAX, f32::min).max(0.0) as usize;
    let hi = (edges.iter().map(|e| e[1].max(e[3])).fold(0.0, f32::max).ceil() as usize).min(f.h);
    let mut hits: Vec<(f32, i32)> = vec![];
    for y in lo..hi {
        for s in 0..SUB {
            let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
            hits.clear();
            for e in edges {
                if (e[1] <= sy) != (e[3] <= sy) {
                    hits.push((e[0] + (e[2] - e[0]) * (sy - e[1]) / (e[3] - e[1]), if e[3] > e[1] { 1 } else { -1 }));
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut wind = 0;
            for i in 0..hits.len() {
                wind += hits[i].1;
                if wind != 0 && i + 1 < hits.len() {
                    let (a, b) = (hits[i].0.max(0.0), hits[i + 1].0.min(f.w as f32));
                    let mut x = a.floor() as usize;
                    while (x as f32) < b {
                        let c = (b.min(x as f32 + 1.0) - a.max(x as f32)).max(0.0);
                        let q = &mut f.v[y * f.w + x];
                        *q = (*q + c / SUB as f32).min(1.0);
                        x += 1;
                    }
                }
            }
        }
    }
}
