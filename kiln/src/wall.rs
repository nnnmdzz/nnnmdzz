//! 一座窯，兩個觀火孔：一個橫的，一個直的。
//!
//! 孔裡看見的是同一窯火。人可以離開，火一直燒。
use crate::hero;
use crate::image::*;
use crate::math::*;
use crate::slab::*;

pub const W: usize = 846;
pub const H: usize = 392;
const SEED: u64 = 33;

/// 兩個孔：中心、半寬、半高、圓角。
pub const HOLES: [(f32, f32, f32, f32, f32); 2] = [(338.0, 178.0, 158.0, 99.0, 9.0), (601.0, 178.0, 47.0, 99.0, 15.0)];

fn hole(x: f32, y: f32) -> f32 {
    let w = noise(x * 0.028, y * 0.028, 61) * 1.5 + noise(x * 0.09, y * 0.09, 62) * 0.5;
    HOLES.iter().map(|h| -round_rect(x, y, h.0, h.1, h.2, h.3, h.4)).fold(f32::MAX, f32::min) + w
}

fn edge(x: f32, y: f32) -> f32 {
    let (cx, cy) = (W as f32 * 0.5, 178.0);
    let wob = noise(x * 0.0042, y * 0.005, SEED) * 6.0 + fbm(x * 0.022, y * 0.022, 4, SEED + 1) * 3.4;
    round_rect(x, y + (x - cx) * 0.004, cx, cy, W as f32 * 0.5 - 17.0, 148.0, 13.0) + wob
}

/// 窯裡的光。`t` 是 0..1 的循環時間。
pub fn chamber(x: f32, y: f32, t: f32, breath: f32) -> V3 {
    let h = if x < 500.0 { HOLES[0] } else { HOLES[1] };
    // 熱氣緩緩往上：兩份錯開的時間交疊，首尾才接得起來。
    let flow = |sx: f32, sy: f32, speed: f32, seed: u64| {
        let one = |p: f32| fbm(x * sx, y * sy + p * speed, 3, seed);
        one(t) * (1.0 - t) + one(t - 1.0) * t
    };
    let haze = flow(0.016, 0.009, 1.0, 40);
    let shimmer = flow(0.05, 0.035, 2.0, 45);
    let (u, v) = (x - h.0 + shimmer * 1.6, y - h.1 + haze * 1.2);
    let up = sat(0.5 - v / (h.3 * 2.0));
    // 火床在下，越往上越暗；不畫火苗，只有溫度。
    let mut temp = mix(0.83, 0.33, up.powf(0.72)) + haze * 0.13;
    let side = (u / h.2).abs();
    temp -= 0.07 * side * side;
    let k = if h.2 > h.3 { 1.0 } else { 0.56 };
    let (gx, gy) = ((u + 1.0 * k) / k, (v + 6.0) / k);
    let seg = |ax: f32, ay: f32, bx: f32, by: f32| {
        let (dx, dy, px, py) = (bx - ax, by - ay, gx - ax, gy - ay);
        let q = sat((px * dx + py * dy) / (dx * dx + dy * dy));
        ((px - dx * q).powi(2) + (py - dy * q).powi(2)).sqrt() - 4.6
    };
    let chev = seg(-44.0, -29.0, -14.0, 0.0).min(seg(-14.0, 0.0, -44.0, 29.0));
    let block = -round_rect(gx, gy, 27.0, 0.0, 14.5, 32.0, 2.5);
    // 隔著熱氣看，邊緣是化開的。
    let lit = |d: f32| smooth(2.6 / k, -2.6 / k, d) + 0.30 * (-d.max(0.0) / 15.0).exp();
    let g = lit(chev) * 0.40 + lit(block) * breath * 0.46;
    let mut c = incandescent(temp + g);
    let rim = round_rect(x, y, h.0, h.1, h.2, h.3, h.4);
    c = c * mix(0.62, 1.0, smooth(0.0, 20.0, rim));
    c
}

/// 窯壁。孔的位置透空，窯裡的光疊在後面。
pub fn shell(r: f32, day: bool) -> Canvas {
    let (w, h) = ((W as f32 * r) as usize, (H as f32 * r) as usize);
    let at = move |x: usize, y: usize| ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
    let inside = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        edge(px, py).min(hole(px, py)) * r
    });
    let body = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        if inside.v[y * w + x] <= 0.0 {
            return 0.0;
        }
        let round = |d: f32, k: f32| (1.0 - (1.0 - sat(d / k)).powi(2)).sqrt();
        // 拍打與刮平留下的痕跡：大片的起伏、斜向的刮痕、砂粒。
        let (sx, sy) = (px * 0.94 + py * 0.34, py * 0.94 - px * 0.34);
        let swell = fbm(px * 0.007, py * 0.011, 3, SEED + 3) * 5.0;
        let scrape = fbm(sx * 0.012, sy * 0.16, 3, SEED + 4) * 0.75;
        let grain = fbm(px * 0.42, py * 0.42, 4, SEED + 5) * 0.42;
        let (pd, _, pid) = cells(px * 0.05, py * 0.05, 1.0, SEED + 6);
        let pit = if pid >> 11 & 7 < 2 { smooth(0.09, 0.02, pd) * 1.5 } else { 0.0 };
        // 孔往裡收成寬寬的斜面，看得見被火照亮的孔壁。
        let splay = smooth(-1.0, 21.0, hole(px, py)).powf(0.75);
        (24.0 * round(edge(px, py), 9.0) + swell + scrape + grain - pit).max(1.0) * splay
    });
    let coats = Field::new(w, h, 0.0);
    let flush = Field::from_fn(w, h, |x, y| {
        // 火從孔裡舔出來：往上竄得遠，往下只有一圈。
        let (px, py) = at(x, y);
        let mut f = 0.0f32;
        for (hx, hy, hw, hh, rad) in HOLES {
            let d = -round_rect(px, py + 7.0, hx, hy, hw, hh, rad);
            let above = smooth(20.0, -90.0, py - (hy - hh));
            let n = fbm(px * 0.021, py * 0.016, 4, SEED + 7);
            f = f.max(smooth(mix(26.0, 62.0, above) * (1.0 + n * 0.9), -4.0, d));
        }
        f * 0.92 + smooth(14.0, 0.0, edge(px, py)) * 0.22
    });
    let p = Piece { r, inside, body, coats, flush, tension: 1.0, thin: (0.2, 0.7), seed: SEED };
    let mut light = if day { hero::daylight() } else { hero::firelight() };
    if !day {
        light.near = None;
        light.key = v3(1.0, 0.45, 0.16) * 0.5;
        light.fill = v3(0.72, 0.84, 1.0) * 3.4;
        light.sky_top = v3(0.20, 0.24, 0.30) * 0.42;
        light.sky_side = v3(0.14, 0.15, 0.20) * 0.42;
    }
    let power = if day { 1.0 } else { 1.25 };
    for (hx, hy, hw, hh, _) in HOLES {
        let n = (hw / 24.0).ceil() as i32;
        for i in 0..n {
            let ex = hx + ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * hw * 0.86;
            for (ey, k) in [(0.72, 0.42), (0.1, 0.33), (-0.6, 0.25)] {
                light.embers.push((ex, hy + hh * ey, 2.0, v3(1.0, 0.33, 0.065) * (k * power * 4200.0 / n as f32)));
            }
        }
    }
    let b = p.bake(&light);
    let mut out = p.shade(
        &b,
        &light,
        |_, _| hero::celadon(),
        |px, py| {
            let tint = fbm(px * 0.006, py * 0.010, 3, SEED + 8);
            let smoke = smooth(0.12, 0.75, fbm(px * 0.012, py * 0.02, 4, SEED + 9) + 0.15 * smooth(150.0, 30.0, py)) * 0.35;
            let body = mix3(mix3(hex(0xcbbfad), hex(0xb7a48c), sat(0.5 + tint)), hex(0x77706a), smoke);
            Clay { body, iron: hex(0x7a5238), flash: hex(0xb4603a) }
        },
        |px, py| {
            // 孔壁被火照亮：越靠裡越亮，朝下的上壁受光最多。
            let d = hole(px, py);
            if !(0.0..24.0).contains(&d) {
                return V3::ZERO;
            }
            let top = HOLES.iter().map(|h| smooth(-h.3 + 12.0, -h.3 - 12.0, py - h.1) * smooth(h.2 + 20.0, h.2 - 22.0, (px - h.0).abs())).fold(0.0, f32::max);
            let k = (1.0 - d / 24.0).powf(1.9) * mix(0.42, 0.62, top);
            v3(1.0, 0.30, 0.055) * k
        },
    );
    par_rows(&mut out.px, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let (px, py) = at(x, y);
            let k = sat(0.5 - hole(px, py) * r);
            if k > 0.0 {
                let a = o[3].max(1e-4);
                *o = if k < 1.0 { [o[0] / a * (1.0 - k), o[1] / a * (1.0 - k), o[2] / a * (1.0 - k), 1.0 - k] } else { [0.0; 4] };
            }
        }
    });
    out
}

/// 其中一個孔後面的窯火（比孔大一圈，邊緣由窯壁蓋住）。回傳圖與它在頁面上的位置。
pub fn window(i: usize, r: f32, t: f32, breath: f32) -> (Canvas, [f32; 4]) {
    let (hx, hy, hw, hh, _) = HOLES[i];
    let (bw, bh) = (hw + 4.0, hh + 4.0);
    let (w, h) = ((bw * 2.0 * r) as usize, (bh * 2.0 * r) as usize);
    let mut out = Canvas::new(w, h);
    par_rows(&mut out.px, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let c = tone(chamber(hx - bw + (x as f32 + 0.5) / r, hy - bh + (y as f32 + 0.5) / r, t, breath));
            *o = [c.x, c.y, c.z, 1.0];
        }
    });
    (out, [hx - bw, hy - bh, bw * 2.0, bh * 2.0])
}
