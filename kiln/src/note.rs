//! 窯記：每寫一篇，燒一片火照當封面。
//!
//! 文章放在 notes/YYYY-MM-DD-代號.md。第一個「# 」是標題，開頭幾句是摘要。
//! 想指定釉色，就在檔案裡寫一行 <!-- 釉：鈞紫 -->；沒寫就由代號決定。
use crate::hero;
use crate::image::*;
use crate::math::*;
use crate::slab::*;
use std::path::Path;

pub const SIZE: (usize, usize) = (132, 168);
const GLAZES: [&str; 5] = ["天青", "梅子青", "鈞紫", "霽紅", "烏金"];

pub struct Note {
    pub slug: String,
    pub date: String,
    pub title: String,
    pub lead: String,
    pub words: usize,
    glaze: usize,
}

/// 由新到舊；同一天的照代號排。
pub fn all() -> Vec<Note> {
    let Ok(dir) = std::fs::read_dir("notes") else { return vec![] };
    let mut v: Vec<Note> = dir.filter_map(|e| read(&e.ok()?.path())).collect();
    v.sort_by(|a, b| b.date.cmp(&a.date).then(a.slug.cmp(&b.slug)));
    v
}

fn read(p: &Path) -> Option<Note> {
    let slug = p.file_name()?.to_str()?.strip_suffix(".md")?.to_string();
    let date = slug.get(..10).filter(|d| d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }))?.to_string();
    let text = std::fs::read_to_string(p).ok()?;
    let title = text.lines().find_map(|l| l.strip_prefix("# "))?.trim().to_string();
    // 內文：不算標記、引文、圖與連結。
    let body: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with(['#', '<', '>', '['])).collect();
    let lead = body.iter().filter(|l| !l.starts_with(['-', '*', '!', '`'])).copied().collect::<String>();
    let words = body.iter().flat_map(|l| l.chars()).filter(|c| c.is_alphanumeric()).count();
    let seed = slug.bytes().fold(5, |h, b| hash(h ^ b as u64));
    let glaze = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("<!-- 釉：")?.strip_suffix("-->"))
        .and_then(|g| GLAZES.iter().position(|x| *x == g.trim()))
        .unwrap_or(seed as usize % GLAZES.len());
    Some(Note { slug, date, title, lead, words, glaze })
}

impl Note {
    pub fn stem(&self) -> String {
        format!("art/notes/{}", self.slug)
    }
    /// 還沒有封面的才燒。
    pub fn fire(&self, again: bool) {
        for (name, light) in [("day", hero::daylight()), ("night", firelight())] {
            let path = format!("{}-{name}.webp", self.stem());
            if again || !Path::new(&path).exists() {
                render(self.glaze, self.slug.bytes().fold(9, |h, b| hash(h ^ b as u64)), 6.0, &light).down(2).save_webp(Path::new(&path), 84.0);
            }
        }
    }
}

fn firelight() -> Light {
    let l = hero::firelight();
    Light { near: Some((-10.0, 190.0, 150.0)), key: l.key * 0.62, ..l }
}

fn render(glaze: usize, seed: u64, r: f32, light: &Light) -> Canvas {
    let (w, h) = ((SIZE.0 as f32 * r) as usize, (SIZE.1 as f32 * r) as usize);
    let (cx, cy) = (SIZE.0 as f32 * 0.5, SIZE.1 as f32 * 0.5 - 2.0);
    let mut g = Rng(seed);
    // 拿碎坯改的：五個角，下端收尖，好插在沙裡。
    let mut p = [(-37.0, -62.0), (33.0, -66.0), (46.0, 8.0), (12.0, 68.0), (-45.0, 22.0)].map(|(x, y): (f32, f32)| (x + g.range(-6.0, 6.0), y + g.range(-5.0, 5.0)));
    if g.f() > 0.5 {
        p = p.map(|(x, y)| (-x, y));
        p.reverse();
    }
    let sd = seed & 0xffff;
    let edge = move |x: f32, y: f32| {
        let (x, y) = (x - cx, y - cy);
        let mut d = f32::MAX;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let side = (ex * (y - a.1) - ey * (x - a.0)) / ex.hypot(ey);
            d = smin(d, side, 7.0);
        }
        d + noise(x * 0.05, y * 0.05, sd + 1) * 2.4 + fbm(x * 0.16, y * 0.16, 3, sd + 2) * 1.3
    };
    let (hx, hy) = ((p[0].0 + p[1].0) * 0.5 + g.range(-7.0, 7.0), -40.0 + g.range(-3.0, 3.0));
    let hole = move |x: f32, y: f32| (x - cx - hx).hypot((y - cy - hy) * 1.04) - 8.6 - noise(x * 0.2, y * 0.2, sd + 3) * 0.7;
    let (tilt, line) = (g.range(-0.34, 0.34), g.range(-17.0, -8.0));
    let dip = move |x: f32, y: f32| y - cy - line - (x - cx) * tilt - noise(x * 0.035, 0.0, sd + 4) * 5.0 - noise(x * 0.12, 0.0, sd + 5) * 1.6;
    let at = move |x: usize, y: usize| ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
    let bend = g.range(-0.5, 0.5);
    let inside = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        edge(px, py).min(hole(px, py)) * r
    });
    let body = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let (de, dh) = (edge(px, py), hole(px, py));
        if de.min(dh) <= 0.0 {
            return 0.0;
        }
        let round = |d: f32, k: f32| (1.0 - (1.0 - sat(d / k)).powi(2)).sqrt();
        // 碗壁上的一塊，帶著原來的弧度。
        let (u, v) = ((px - cx) / 52.0, (py - cy) / 72.0);
        let dome = 9.0 * (1.0 - (u * bend.cos() + v * bend.sin()).powi(2)) + 4.0 * (1.0 - v * v);
        let rough = fbm(px * 0.5, py * 0.5, 4, sd + 6) * 0.30 * smooth(4.0, -4.0, dip(px, py));
        let throw = noise(px * 0.01, py * 0.16, sd + 7) * 0.30;
        6.0 * round(de, 4.0).min(round(dh, 3.0)) + dome * round(de, 16.0) + rough + throw
    });
    let coats = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let d = dip(px, py);
        if d <= 0.0 {
            return 0.0;
        }
        let roll = 1.0 + 1.0 * smooth(0.0, 2.5, d) * smooth(13.0, 3.0, d);
        (mix(1.35, 2.7, sat(d / 80.0)) + fbm(px * 0.02, py * 0.02, 3, sd + 8) * 0.6) * roll * (1.0 - (1.0 - sat(d / 2.6)).powi(2)).sqrt()
    });
    let flush = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let n = fbm(px * 0.05, py * 0.05, 3, sd + 9);
        smooth(15.0 + n * 15.0, 0.0, -dip(px, py)) * 0.95 + smooth(6.0, 0.0, edge(px, py)) * 0.2
    });
    let piece = Piece { r, inside, body, coats, flush, tension: 3.4, thin: (0.22, 0.80), seed: sd };
    let b = piece.bake(light);
    let base = Glaze { crackle_size: 21.0, ..hero::celadon() };
    piece.shade(
        &b,
        light,
        |px, py| match GLAZES[glaze] {
            "天青" => Glaze { absorb: v3(0.105, 0.045, 0.040), milk: 0.85, milk_color: hex(0xa6b5ba), crackle: 0.45, ..base.clone() },
            "鈞紫" => {
                let f = fbm(px * 0.022, py * 0.020, 4, sd + 10) + 0.05;
                let c = mix3(mix3(hex(0x7f97b8), hex(0xa3b6c6), sat(0.5 + fbm(px * 0.09, py * 0.09, 3, sd + 11))), hex(0x7a4f80), smooth(-0.08, 0.26, f));
                Glaze { absorb: v3(0.10, 0.085, 0.03), milk: 1.15, milk_color: mix3(c, hex(0x7e2a45), smooth(0.16, 0.46, f)), crackle: 0.0, ..base.clone() }
            }
            "霽紅" => {
                let run = 0.9 + 0.35 * fbm(px * 0.05, py * 0.02, 3, sd + 12);
                Glaze { absorb: v3(0.20, 1.25, 1.05) * run, milk: 0.03, milk_color: hex(0x8e3a34), crackle: 0.0, ..base.clone() }
            }
            "烏金" => Glaze { absorb: v3(0.62, 0.95, 1.30), milk: 0.012, milk_color: hex(0x30201a), crackle: 0.0, ..base.clone() },
            _ => base.clone(),
        },
        |_, _| if GLAZES[glaze] == "烏金" { Clay { body: hex(0x8d7a69), ..hero::stoneware() } } else { hero::stoneware() },
        |_, _| V3::ZERO,
    )
}
