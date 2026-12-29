//! 底足：把整頁翻過來。
//!
//! 看瓷器的人最後都會看這裡——圈足不上釉，做的人把名字留在裡面。
use crate::hero;
use crate::image::*;
use crate::letter;
use crate::math::*;
use crate::slab::*;

pub const SIZE: usize = 340;
const SEED: u64 = 58;
const RIM: f32 = 150.0;
const RING: (f32, f32) = (69.0, 86.0);

pub fn render(r: f32, light: &Light) -> Canvas {
    let n = (SIZE as f32 * r) as usize;
    let c = SIZE as f32 * 0.5;
    let polar = move |x: usize, y: usize| {
        let (px, py) = ((x as f32 + 0.5) / r - c, (y as f32 + 0.5) / r - c + 2.0);
        let a = py.atan2(px);
        // 手拉的都不正圓。
        let wob = noise(a.cos() * 1.3, a.sin() * 1.3, SEED) * 1.8;
        (px, py, px.hypot(py) + wob, a)
    };
    let inside = Field::from_fn(n, n, |x, y| (RIM - polar(x, y).2) * r);
    let mut cut = Field::new(n, n, 0.0);
    for (word, size, base) in [("nnnmdzz", 15.0, 0.0), ("2026", 12.0, 27.0)] {
        let span = letter::width_of(word) * size;
        letter::carve(&mut cut, word, (c - span * 0.5 - 0.5) * r, (c + base) * r, size * r, 0.10);
    }
    let cut = cut.blur(0.18 * r);
    let line = |a: f32| RING.1 + 5.5 + noise(a.cos() * 1.6, a.sin() * 1.6, SEED + 1) * 5.0 + noise(a.cos() * 5.0, a.sin() * 5.0, SEED + 2) * 1.6;
    let round = |d: f32, k: f32| (1.0 - (1.0 - sat(d / k)).powi(2)).sqrt();
    let body = Field::from_fn(n, n, |x, y| {
        let (px, py, d, a) = polar(x, y);
        if d >= RIM {
            return 0.0;
        }
        let wall = 34.0 * (1.0 - ((d - RING.1).max(0.0) / (RIM - RING.1)).powf(1.35)) * round(RIM - d, 4.0) + 2.0 * round(RIM - d, 3.0);
        let ring = 11.0 * round(d - RING.0, 3.2).min(round(RING.1 - d, 3.2));
        // 足內：修坯刀一圈圈旋出來的痕跡，中心留一點雞心。
        let spin = noise(d * 0.34 + a * 0.32, 0.0, SEED + 3) * 0.55;
        let floor = 21.0 + 2.2 * (-(d / 8.0).powi(2)).exp() + spin + smooth(RING.0 - 9.0, RING.0, d) * 3.0;
        let base = if d < RING.0 { floor } else { wall };
        let grit = fbm(px * 0.5, py * 0.5, 4, SEED + 4) * 0.34 * smooth(line(a) + 3.0, line(a) - 2.0, d);
        base + ring + grit - cut.v[y * n + x] * 2.6
    });
    let coats = Field::from_fn(n, n, |x, y| {
        let (px, py, d, a) = polar(x, y);
        let e = d - line(a);
        if e <= 0.0 {
            return 0.0;
        }
        let roll = 1.0 + 0.9 * smooth(0.0, 2.5, e) * smooth(13.0, 3.0, e);
        (1.9 + fbm(px * 0.02, py * 0.02, 3, SEED + 5) * 0.7) * roll * round(e, 2.6)
    });
    let flush = Field::from_fn(n, n, |x, y| {
        let (px, py, d, a) = polar(x, y);
        let m = fbm(px * 0.045, py * 0.045, 3, SEED + 6);
        let near = smooth(15.0 + m * 14.0, 0.0, line(a) - d);
        let lick = smooth(0.05, 0.55, m + 0.18 * (a + 0.8).cos()) * 0.55;
        near.max(lick)
    });
    let p = Piece { r, inside, body, coats, flush, tension: 3.0, thin: (0.22, 0.80), seed: SEED };
    let b = p.bake(light);
    let clay = hero::stoneware();
    p.shade(
        &b,
        light,
        |_, _| Glaze { crackle_size: 26.0, ..hero::celadon() },
        |px, py| Clay { body: mix3(clay.body, clay.iron * 0.55, sat(cut.get(px * r, py * r) * 1.1) * 0.75), ..clay.clone() },
        |_, _| V3::ZERO,
    )
}
