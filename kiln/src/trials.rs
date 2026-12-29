//! 三百六十五片火照：一天一片。
//!
//! 沒有提交的日子是素胎；有提交的日子上釉，做得越多，釉上得越厚。
//! 今天那一片剛從窯裡鉤出來，還是紅的。
use crate::hero;
use crate::image::*;
use crate::math::*;
use crate::slab::*;

/// 一欄的寬度，以及兩側留白；右邊的空位是鉤子進來的地方。
pub const PITCH: f32 = 15.0;
pub const LEFT: f32 = 3.0;
pub const W: usize = 846;
pub const ROW: f32 = 20.0;
pub const TOP: f32 = 7.0;
pub const H: usize = 156;

pub struct Week {
    pub start: String,
    pub days: Vec<u32>,
}

/// 提交次數換成釉的厚度：每多一倍就多上一層。
pub fn coats(n: u32) -> f32 {
    if n == 0 { 0.0 } else { 0.45 + 0.092 * (n as f32).log2().powf(2.05) }
}

struct Tile {
    local: (f32, f32),
    count: Option<u32>,
    seed: u64,
    today: bool,
}

fn tile(weeks: &[Week], px: f32, py: f32) -> Tile {
    let pitch = PITCH;
    let px = px - LEFT;
    let (c, r) = ((px / pitch).floor(), ((py - TOP) / ROW).floor());
    let (ci, ri) = (c as usize, r as usize);
    let ok = c >= 0.0 && ci < weeks.len() && (0.0..7.0).contains(&r);
    let count = if ok { weeks[ci].days.get(ri).copied() } else { None };
    // 種子跟著日期走，不跟著欄位走：昨天燒的那一片，明天還是同一片。
    let seed = if ok { weeks[ci].start.bytes().fold(ri as u64 + 11, |h, b| hash(h ^ b as u64)) } else { 0 };
    let today = ok && ci + 1 == weeks.len() && ri + 1 == weeks[ci].days.len();
    let (x, y) = (px - (c + 0.5) * pitch, py - TOP - (r + 0.5) * ROW);
    // 手裁的，擺放也有一點歪。
    let mut g = Rng(seed);
    let a = g.range(-0.055, 0.055);
    let (x, y) = (x + g.range(-0.35, 0.35), y + g.range(-0.5, 0.5));
    Tile { local: (x * a.cos() - y * a.sin(), y * a.cos() + x * a.sin()), count, seed, today }
}

/// 外形與孔：上窄下寬的小片。
fn shape(t: &Tile, gone: bool) -> f32 {
    if t.count.is_none() || (gone && t.today) {
        return -9.0;
    }
    let mut g = Rng(t.seed ^ 0x51);
    let (x, y) = t.local;
    let v = (y + 8.0) / 16.0;
    let hw = mix(4.75, 5.95, v) + g.range(-0.3, 0.3);
    let hh = 7.9 + g.range(-0.4, 0.4);
    let d = round_rect(x + v * g.range(-0.5, 0.5), y, 0.0, 0.0, hw, hh, g.range(1.2, 2.2)) + noise(x * 0.3, y * 0.3, t.seed) * 0.35;
    let hole = ((x - g.range(-0.4, 0.4)).powi(2) + (y + 4.7).powi(2)).sqrt() - 1.35;
    d.min(hole)
}

fn glazed(t: &Tile) -> f32 {
    let n = t.count.unwrap_or(0);
    if n == 0 {
        return 0.0;
    }
    let (x, y) = t.local;
    let mut g = Rng(t.seed ^ 0x77);
    let line = -2.0 + g.range(-0.7, 0.7) + x * g.range(-0.12, 0.12) + noise(x * 0.35, 0.0, t.seed) * 0.5;
    let d = y - line;
    if d <= 0.0 {
        return 0.0;
    }
    // 小片的尺寸小，厚度照樣要看得出層次；往下淌所以下緣略厚。
    coats(n) * sat(d / 0.9).sqrt() * mix(0.88, 1.2, sat(d / 9.0))
}

/// 今天那一片的中心在哪裡。
pub fn today(weeks: &[Week]) -> (f32, f32) {
    let d = weeks.last().map_or(0, |w| w.days.len());
    (LEFT + (weeks.len() as f32 - 0.5) * PITCH, TOP + (d as f32 - 0.5) * ROW)
}

/// `heat` 是今天那一片的溫度；沒有就是已經被鉤走，留下一個空位。
pub fn render(weeks: &[Week], r: f32, light: &Light, heat: Option<f32>) -> Canvas {
    let (w, h) = ((W as f32 * r) as usize, (H as f32 * r) as usize);
    let at = move |x: usize, y: usize| ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
    let inside = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        shape(&tile(weeks, px, py), heat.is_none()) * r
    });
    let body = Field::from_fn(w, h, |x, y| {
        let d = inside.v[y * w + x] / r;
        if d <= 0.0 {
            return 0.0;
        }
        let (px, py) = at(x, y);
        let t = tile(weeks, px, py);
        let mut g = Rng(t.seed ^ 0x99);
        let lean = t.local.0 * g.range(-0.05, 0.05) + t.local.1 * g.range(-0.05, 0.05);
        let round = (1.0 - (1.0 - sat(d / 2.0)).powi(2)).sqrt();
        2.6 * round + 0.7 * sat(d / 4.5) + lean * round + fbm(px * 1.1, py * 1.1, 2, 3) * 0.09
    });
    let coat = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        glazed(&tile(weeks, px, py))
    });
    let flush = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let t = tile(weeks, px, py);
        if t.count.unwrap_or(0) == 0 { 0.0 } else { smooth(-5.2, -2.0, t.local.1) * 0.6 }
    });
    let p = Piece { r, inside, body, coats: coat, flush, tension: 0.9, thin: (0.10, 0.34), seed: 21 };
    let mut light = light.clone();
    if heat.is_some() {
        let (x, y) = today(weeks);
        light.embers.push((x, y, 7.0, v3(1.0, 0.28, 0.04) * 170.0));
    }
    let b = p.bake(&light);
    let base = hero::celadon();
    let clay = Clay { body: hex(0xcdc2b1), ..hero::stoneware() };
    p.shade(
        &b,
        &light,
        |px, py| {
            // 每一片在窯裡的位置不同，火候就不同：有的偏藍，有的偏黃。
            let t = tile(weeks, px, py);
            let mut g = Rng(t.seed ^ 0x33);
            let k = g.range(-1.0, 1.0);
            let warm = if g.f() > 0.93 { 1.0 } else { 0.0 };
            Glaze {
                absorb: v3(0.215 - 0.03 * k - 0.10 * warm, 0.090 - 0.008 * k + 0.02 * warm, 0.125 + 0.035 * k + 0.13 * warm),
                milk: 0.26,
                crackle: 0.0,
                ..base.clone()
            }
        },
        |_, _| clay.clone(),
        |px, py| {
            let t = tile(weeks, px, py);
            if t.today { incandescent(heat.unwrap_or(0.0) - 0.22 * sat((-t.local.1 - 1.0) / 7.0) - 0.10 * sat((t.local.0.abs() - 2.0) / 4.0)) } else { V3::ZERO }
        },
    )
}
