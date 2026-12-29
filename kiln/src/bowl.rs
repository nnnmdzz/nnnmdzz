//! 盞：拉坯、上釉、入窯。
//!
//! 每一只都由種子決定：坯的高矮與歪斜、釉浸到哪裡、窯火走到哪裡。
//! 「入窯一色，出窯萬彩」：選的是釉，出來什麼樣子由火決定。
use crate::image::Canvas;
use crate::math::*;
use crate::slab::incandescent;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// 天青
    Sky,
    /// 梅子青
    Plum,
    /// 鈞紫
    Jun,
    /// 霽紅
    Red,
    /// 兔毫
    Hare,
    /// 油滴
    Oil,
    /// 曜變：選不到，只能遇到。
    Yohen,
}

pub const CHOICES: [(Kind, &str); 6] =
    [(Kind::Sky, "sky"), (Kind::Plum, "plum"), (Kind::Jun, "jun"), (Kind::Red, "red"), (Kind::Hare, "hare"), (Kind::Oil, "oil")];

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::Yohen => "yohen",
            k => CHOICES.iter().find(|c| c.0 == k).unwrap().1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Sky => "天青",
            Kind::Plum => "梅子青",
            Kind::Jun => "鈞紫",
            Kind::Red => "霽紅",
            Kind::Hare => "兔毫",
            Kind::Oil => "油滴",
            Kind::Yohen => "曜變",
        }
    }
    fn dark_body(self) -> bool {
        matches!(self, Kind::Hare | Kind::Oil | Kind::Yohen)
    }
}

const GRID: usize = 640;
const EXT: f32 = 1.45;

/// 拉好的坯：剖面的距離場，附帶每一點對應到剖面的位置。
pub struct Bowl {
    pub kind: Kind,
    seed: u64,
    /// (距離, 沿剖面的位置 −1 盞心 … 0 口沿 … 1 圈足)
    grid: Vec<(f32, f32)>,
    wob: [f32; 4],
    height: f32,
    line: f32,
    thick: f32,
}

fn curve(p: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    // Catmull–Rom 通過每一個控制點。
    let g = |i: i32| p[i.clamp(0, p.len() as i32 - 1) as usize];
    let mut o = vec![];
    for i in 0..p.len() as i32 - 1 {
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            o.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    o.push(p[p.len() - 1]);
    o
}

impl Bowl {
    pub fn throw(kind: Kind, seed: u64) -> Bowl {
        let mut g = Rng(hash(seed ^ 0xb0));
        let dark = kind.dark_body();
        let h = if dark { g.range(0.84, 0.94) } else { g.range(0.76, 0.94) };
        let belly = g.range(-0.03, 0.04);
        let foot = g.range(0.29, 0.33);
        // 黑釉的盞口沿有一道束口；青釉的盞口沿微微外撇。
        let mut p = vec![(0.0, 0.150), (0.17, 0.158), (0.38, 0.23), (0.64 + belly, 0.42), (0.845 + belly * 0.6, h * 0.70)];
        if dark {
            p.extend([(0.945, h * 0.86), (0.950, h * 0.93), (1.0, h)]);
        } else {
            let flare = g.range(0.0, 0.03);
            p.extend([(0.945 - flare, h * 0.88), (1.0, h)]);
        }
        let inner = curve(&p, 12);
        let total: f32 = inner.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        // 中線加上厚度就是坯；足圈另外接上。
        let half = |s: f32| mix(0.062, 0.021, smooth(0.0, 1.0, s));
        let mut grid = vec![(0.0, 0.0); GRID * GRID];
        par_rows(&mut grid, GRID, |iy, row| {
            for (ix, o) in row.iter_mut().enumerate() {
                let (x, y) = (ix as f32 / (GRID - 1) as f32 * EXT, iy as f32 / (GRID - 1) as f32 * EXT - 0.2);
                let (mut best, mut at, mut side) = (f32::MAX, 0.0, 1.0f32);
                let mut run = 0.0;
                for w in inner.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let l2 = dx * dx + dy * dy;
                    let l = l2.sqrt();
                    let t = sat(((x - a.0) * dx + (y - a.1) * dy) / l2);
                    let (ex, ey) = (x - a.0 - dx * t, y - a.1 - dy * t);
                    let s = (run + l * t) / total;
                    let d = ex.hypot(ey) - half(s);
                    if d < best {
                        (best, at) = (d, s);
                        side = if dx * ey - dy * ex > 0.0 { -1.0 } else { 1.0 };
                    }
                    run += l;
                }
                // 圈足：外直內斜。
                let (fx, fy) = ((x - foot).abs() - 0.035, (y - 0.055).abs() - 0.055);
                let fd = fx.max(0.0).hypot(fy.max(0.0)) + fx.max(fy).min(0.0) - 0.008;
                let mut pos = side * (1.0 - at);
                if fd < best {
                    pos = 1.0;
                }
                *o = (smin(best, fd, 0.035), pos);
            }
        });
        let line = if dark { g.range(0.60, 0.72) } else { g.range(0.80, 0.93) };
        Bowl {
            kind,
            seed,
            grid,
            wob: [g.range(-0.014, 0.014), g.range(0.0, 6.28), g.range(-0.010, 0.010), g.range(0.0, 6.28)],
            height: h,
            line,
            thick: g.range(0.85, 1.25),
        }
    }

    /// 開窯時看一眼會說的話。
    pub fn note(&self) -> String {
        let (lo, hi) = if self.kind.dark_body() { (0.87, 0.91) } else { (0.81, 0.89) };
        let a = if self.height < lo { "器身矮而敞" } else if self.height > hi { "器身偏高" } else { "器身勻稱" };
        let b = if self.thick < 0.97 { "釉薄，稜線透出胎色" } else if self.thick > 1.13 { "釉厚，盞心積得深" } else { "釉色勻淨" };
        let c = if self.wob[2].abs() > 0.007 { "口沿有一點歪，是手拉的" } else if self.wob[0].abs() > 0.010 { "口沿微微橢圓" } else { "口沿收得很正" };
        format!("{a}；{b}；{c}。")
    }

    /// (距離, 剖面位置)
    fn sample(&self, p: V3) -> (f32, f32) {
        let r = p.x.hypot(p.y);
        let (c, s) = if r > 1e-5 { (p.x / r, p.y / r) } else { (1.0, 0.0) };
        // 橢圓度與口沿的高低：手拉的都不正圓。
        let c2 = c * c - s * s;
        let s2 = 2.0 * c * s;
        let e = self.wob[0] * (c2 * self.wob[1].cos() + s2 * self.wob[1].sin());
        let k = sat(p.z / self.height);
        let r = r * (1.0 + e * k);
        let z = p.z - self.wob[2] * (c * self.wob[3].cos() + s * self.wob[3].sin()) * k * k;
        let f = (GRID - 1) as f32 / EXT;
        let (gx, gy) = (r * f, (z + 0.2) * f);
        let lim = (GRID - 2) as f32;
        let out = (gx - lim).max(0.0).hypot((gy - lim).max(0.0)).max((-gy).max(0.0)) / f;
        let (gx, gy) = (gx.clamp(0.0, lim), gy.clamp(0.0, lim));
        let (ix, iy) = (gx as usize, gy as usize);
        let (u, v) = (gx - ix as f32, gy - iy as f32);
        let a = &self.grid[iy * GRID + ix..];
        let b = &self.grid[(iy + 1) * GRID + ix..];
        let d = mix(mix(a[0].0, a[1].0, u), mix(b[0].0, b[1].0, u), v);
        let near = if v < 0.5 { a } else { b };
        (d + out, if u < 0.5 { near[0].1 } else { near[1].1 })
    }

    fn march(&self, o: V3, d: V3, tmax: f32) -> Option<f32> {
        // 先和外接的圓柱與高度求交，省去空走。
        let mut t = 0.0;
        let top = self.height + 0.08;
        if o.z > top {
            if d.z >= 0.0 {
                return None;
            }
            t = (top - o.z) / d.z;
        }
        for _ in 0..110 {
            let p = o + d * t;
            let (s, _) = self.sample(p);
            if s < 0.0006 {
                return Some(t);
            }
            t += s * 0.92;
            if t > tmax || (p.z > top && d.z >= 0.0) || p.z < -0.02 {
                return None;
            }
        }
        None
    }

    fn normal(&self, p: V3) -> V3 {
        let e = 0.004;
        let f = |q: V3| self.sample(q).0;
        v3(
            f(p + v3(e, 0.0, 0.0)) - f(p - v3(e, 0.0, 0.0)),
            f(p + v3(0.0, e, 0.0)) - f(p - v3(0.0, e, 0.0)),
            f(p + v3(0.0, 0.0, e)) - f(p - v3(0.0, 0.0, e)),
        )
        .norm()
    }

    /// 這一點看起來的樣子：(漫射顏色, 反光的底色強度, 粗糙度, 釉面起伏)
    fn surface(&self, p: V3, pos: f32, n: V3) -> Skin {
        let r = p.x.hypot(p.y).max(1e-4);
        let (c, s) = (p.x / r, p.y / r);
        // 攤平成一張圓：盞心在中央，翻過口沿往外是外壁。
        let rad = 1.0 + pos * if pos < 0.0 { 1.0 } else { 0.75 };
        let (qx, qy) = (c * rad, s * rad);
        let sd = self.seed;
        let ring = |k: f32, a: f32, sd: u64| noise(c * k + pos * a, s * k - pos * a * 0.7, sd);
        // 釉線：外壁下緣，隨手浸出來的弧；黑釉會垂下淚滴。
        let mut line = self.line + ring(1.1, 0.0, sd + 1) * 0.07 + ring(3.0, 0.0, sd + 2) * 0.025;
        let dark = self.kind.dark_body();
        if dark {
            line += smooth(0.25, 0.9, ring(5.0, 0.0, sd + 3)) * 0.13;
        }
        let below = pos - line;
        let grit = fbm(qx * 21.0, qy * 21.0, 4, sd + 4);
        let body = if dark { mix3(hex(0x3a2a24), hex(0x57392b), sat(0.5 + grit * 0.6)) } else { mix3(hex(0xb9a690), hex(0x9a7a60), sat(0.4 + grit * 0.7)) };
        if below > 0.0 || pos > 0.985 {
            let flush = smooth(0.09, 0.0, below) * if dark { 0.25 } else { 0.75 };
            return Skin { color: mix3(body, hex(0xa9552f), flush * sat(0.8 + grit)), f0: 0.0, rough: 1.0, bump: 0.0 };
        }
        // 厚度：口沿最薄，盞心與釉線邊積得最厚。
        let lip = smooth(0.0, 0.11, pos.abs());
        let pool = smooth(-0.72, -1.0, pos) * 1.1 + smooth(0.10, 0.0, -below) * 0.9;
        let flow = 0.85 + 0.25 * ring(2.0, 0.6, sd + 5) + 0.12 * ring(7.0, 0.8, sd + 6);
        let t = self.thick * (mix(0.10, 1.0, lip.powf(0.8)) * flow + pool);
        let clear = |absorb: V3, milk: f32, mc: V3, t: f32, body: V3| {
            let m = 1.0 - (-milk * t).exp();
            mix3(body * (absorb * (-2.0 * t)).map(f32::exp), mc * (absorb * (-1.1 * t)).map(f32::exp), m)
        };
        let mut sk = Skin { color: V3::ZERO, f0: 0.045, rough: 0.03, bump: 1.0 };
        let crack = |size: f32, w: f32| {
            let (ux, uy) = (qx * size + ring(2.0, 1.0, sd + 8) * 0.35, qy * size + ring(2.0, 1.0, sd + 9) * 0.35);
            let (_, e, _) = cells(ux, uy, 0.95, sd + 10);
            let (_, e2, id) = cells(ux * 2.6, uy * 2.6, 0.95, sd + 11);
            smooth(w, 0.0, e).max(smooth(w * 1.8, 0.0, e2) * 0.45 * ((id >> 9 & 1) as f32))
        };
        let iron = hex(0x7b4c33);
        let mood = ((hash(sd ^ 0x4d) >> 20 & 0xffff) as f32 / 65535.0) * 2.0 - 1.0;
        match self.kind {
            Kind::Sky => {
                let b = mix3(iron, body, smooth(0.08, 0.40, t));
                let mc = mix3(hex(0xa6b5ba), hex(0xacb8b0), 0.5 + 0.5 * mood);
                sk.color = clear(v3(0.115, 0.045, 0.040), 2.6, mc, t, b);
                sk.color = mix3(sk.color, sk.color * v3(0.72, 0.64, 0.52), crack(6.5, 0.022) * 0.55);
                sk.rough = 0.10;
            }
            Kind::Plum => {
                let b = mix3(iron, mix3(body, hex(0xd6d2c4), 0.6), smooth(0.06, 0.30, t));
                let a = mix3(v3(0.66, 0.33, 0.44), v3(0.60, 0.33, 0.41), 0.5 + 0.5 * mood);
                sk.color = clear(a, 1.05, hex(0xb4c0b0), t, b);
                sk.color = mix3(sk.color, sk.color * v3(0.74, 0.70, 0.55), crack(4.0, 0.018) * 0.4);
            }
            Kind::Jun => {
                let b = mix3(hex(0x6a5a34), body, smooth(0.10, 0.45, t));
                // 銅在還原焰裡燒出紫紅，落在哪裡誰也說不準。
                let f = fbm(qx * 1.7 + mood * 3.0, qy * 1.7, 4, sd + 12) + 0.28 * ring(1.0, 0.8, sd + 13);
                let copper = smooth(-0.06 - 0.10 * mood, 0.36, f);
                let core = smooth(0.20, 0.62, f);
                let blue = mix3(hex(0x7f97b4), hex(0xa3b6c4), sat(0.5 + fbm(qx * 6.0, qy * 6.0, 3, sd + 14)));
                let mut mc = mix3(blue, hex(0x76507f), copper);
                mc = mix3(mc, hex(0x7e2a45), core);
                // 蚯蚓走泥紋：釉裡乾過又被填滿的細痕。
                let (wx, wy) = (qx * 3.2 + noise(qx * 5.0, qy * 5.0, sd + 15) * 0.7, qy * 3.2 + noise(qx * 5.0, qy * 5.0, sd + 16) * 0.7);
                let worm = smooth(0.035, 0.0, noise(wx, wy, sd + 17).abs()) * smooth(0.1, 0.5, noise(qx * 2.0, qy * 2.0, sd + 18));
                mc = mix3(mc, hex(0xc9d6e6), worm * 0.35);
                sk.color = clear(v3(0.20, 0.16, 0.06), 2.9, mc, t, b);
                sk.rough = 0.07;
            }
            Kind::Red => {
                let b = hex(0xe6ddcf);
                // 燈草口：口沿的銅燒跑了，剩一圈白。
                let a = v3(0.80, 4.4, 3.8) * mix(0.85, 1.25, 0.5 + 0.5 * mood);
                let k = smooth(0.12, 0.62, t);
                let run = 0.85 + 0.12 * ring(11.0, 0.5, sd + 12) * smooth(-0.9, -0.3, pos.min(-pos)) + 0.30 * fbm(qx * 5.0, qy * 5.0, 3, sd + 13);
                sk.color = clear(a * (k * run.max(0.25)), 0.05, hex(0x8e3a34), t, b);
                // 偶爾有一塊沒還原透，留下一抹淡綠。
                let miss = smooth(0.42, 0.66, fbm(qx * 1.4, qy * 1.4, 3, sd + 14) - 0.10 * mood);
                sk.color = mix3(sk.color, hex(0x8fa58c), miss * 0.55 * k);
            }
            Kind::Hare => {
                // 鐵往下流：口沿最密，越近盞心越稀，最後融進黑裡。
                let fine = noise(c * 58.0 + ring(3.0, 1.0, sd + 12) * 1.6, s * 58.0 + pos * 1.3, sd + 13);
                let mid = noise(c * 24.0 + ring(2.0, 1.0, sd + 15), s * 24.0 + pos * 1.6, sd + 14);
                let a = pos.abs();
                let reach = 0.62 + 0.22 * mid + 0.10 * ring(4.0, 0.3, sd + 16);
                let fade = smooth(reach, 0.06, a);
                let fur = smooth(0.10, 0.85, fine * 0.62 + mid * 0.34 + 0.44 * fade) * fade * smooth(0.02, 0.10, a);
                let gold = mix3(hex(0x9a5a22), hex(0x8f8a80), smooth(0.2, 1.0, mood));
                sk.color = mix3(hex(0x0c0909), gold, fur * 0.95);
                sk.color = mix3(sk.color, hex(0x5f3218), smooth(0.40, 0.10, t));
                sk.f0 = 0.05 + 0.05 * fur;
                sk.rough = mix(0.03, 0.12, fur);
            }
            Kind::Oil => {
                sk.color = mix3(hex(0x0b0a0d), hex(0x5c311a), smooth(0.40, 0.10, t));
                let mut m = 0.0f32;
                for (k, f, keep) in [(0u64, 8.0f32, 0.62), (1, 14.0, 0.55), (2, 25.0, 0.45)] {
                    let (d, _, id) = cells(qx * f, qy * f, 0.80, sd + 20 + k);
                    let size = (id >> 12 & 0xff) as f32 / 255.0;
                    if size < keep {
                        continue;
                    }
                    let rad = mix(0.13, 0.31, (size - keep) / (1.0 - keep));
                    m = m.max(smooth(rad, rad * 0.70, d) * mix(0.72, 1.0, size));
                }
                m *= smooth(0.04, 0.20, pos.abs());
                let metal = mix3(hex(0xb4b9c2), hex(0xb58a50), smooth(0.1, 1.0, mood));
                sk.color = mix3(sk.color, metal * 0.55, m);
                sk.f0 = 0.05 + 0.26 * m;
                sk.rough = mix(0.03, 0.15, m);
            }
            Kind::Yohen => {
                sk.color = mix3(hex(0x07080f), hex(0x4a2a1c), smooth(0.34, 0.10, t));
                if pos < 0.0 {
                    // 斑點成群，每一點外面都有一圈隨角度變色的光暈。
                    let group = smooth(-0.02, 0.42, fbm(qx * 1.9, qy * 1.9, 3, sd + 30));
                    let (mut spot, mut halo) = (0.0f32, 0.0f32);
                    let (wx, wy) = (qx + fbm(qx * 7.0, qy * 7.0, 2, sd + 34) * 0.055, qy + fbm(qx * 7.0, qy * 7.0, 2, sd + 35) * 0.055);
                    for (k, f) in [(0u64, 7.0f32), (1, 12.5), (2, 21.0)] {
                        let (d, _, id) = cells(wx * f, wy * f, 0.98, sd + 31 + k);
                        let v = (id >> 12 & 0xff) as f32 / 255.0;
                        if v < 0.45 {
                            continue;
                        }
                        let size = mix(0.05, 0.25, (v - 0.45) / 0.55);
                        spot = spot.max(smooth(size, size * 0.55, d));
                        halo = halo.max(smooth(size + 0.46, size * 0.9, d));
                    }
                    let phase = halo * 2.4 + n.z * 2.8 + qx * 1.1 + mood;
                    let film = v3(
                        0.5 + 0.5 * (phase * 2.1).cos(),
                        0.5 + 0.5 * (phase * 2.1 - 1.4).cos(),
                        0.5 + 0.5 * (phase * 2.1 - 2.9).cos(),
                    ) * v3(0.07, 0.24, 0.80) + v3(0.010, 0.05, 0.24);
                    sk.color = mix3(sk.color, film * 0.95, halo * group * 0.92);
                    sk.color = mix3(sk.color, hex(0x8f9486), spot * group * 0.80);
                    sk.f0 = 0.06 + 0.12 * halo * group;
                }
            }
        }
        sk
    }
}

struct Skin {
    color: V3,
    f0: f32,
    rough: f32,
    bump: f32,
}

/// 照著盞的光：一扇窗、一片天，夜裡換成窯火與月色。
struct Studio {
    c: V3,
    u: V3,
    v: V3,
    hw: f32,
    hh: f32,
    key: V3,
    top: V3,
    side: V3,
    floor: V3,
    fill: (V3, V3),
    panes: bool,
    shadow: V3,
}

impl Studio {
    fn new(day: bool) -> Studio {
        let c = if day { v3(-0.52, 0.26, 0.90) } else { v3(-0.80, -0.30, 0.46) }.norm();
        let u = v3(0.0, 0.0, 1.0).cross(c).norm();
        if day {
            Studio { c, u, v: c.cross(u), hw: 0.27, hh: 0.37, key: v3(1.0, 0.965, 0.91) * 12.0, top: v3(0.66, 0.70, 0.76) * 0.80, side: v3(0.78, 0.80, 0.83) * 0.72, floor: v3(0.72, 0.72, 0.72) * 0.78, fill: (v3(0.8, -0.4, 0.5).norm(), v3(0.9, 0.95, 1.0) * 1.1), panes: true, shadow: hex(0x1a1c1c) }
        } else {
            Studio { c, u, v: c.cross(u), hw: 0.50, hh: 0.42, key: v3(1.0, 0.45, 0.15) * 8.5, top: v3(0.16, 0.27, 0.36) * 0.55, side: v3(0.10, 0.16, 0.25) * 0.7, floor: v3(0.05, 0.035, 0.03), fill: (v3(0.55, 0.50, 0.68).norm(), v3(0.55, 0.84, 1.0) * 5.5), panes: false, shadow: hex(0x020304) }
        }
    }
    fn window(&self, d: V3) -> f32 {
        // 夜裡是窯口的火：下緣最亮，邊緣不整齊。
        let k = d.dot(self.c);
        if k < 0.05 {
            return 0.0;
        }
        let (a, b) = (d.dot(self.u) / k, d.dot(self.v) / k);
        if a.abs() > self.hw || b.abs() > self.hh {
            return 0.0;
        }
        let bar = self.panes && (a.abs() < 0.016 || (b.abs() - self.hh / 3.0).abs() < 0.016);
        if bar {
            return 0.0;
        }
        if self.panes {
            return 1.0;
        }
        let lick = noise(a * 9.0, b * 5.0, 90) * 0.22 + noise(a * 21.0, b * 9.0, 91) * 0.10;
        let v = b / self.hh * 0.5 + 0.5;
        smooth(1.0, 0.25, v + lick) * smooth(1.0, 0.55, a.abs() / self.hw + lick.abs()) * 1.9
    }
    fn sky(&self, d: V3) -> V3 {
        let base = if d.z > 0.0 { mix3(self.side, self.top, d.z.powf(0.6)) } else { self.floor };
        base + self.moon(d)
    }
    /// 不含另一側弱光的天空：弱光另外直接取樣。
    fn dome(&self, d: V3) -> V3 {
        if d.z > 0.0 { mix3(self.side, self.top, d.z.powf(0.6)) } else { self.floor }
    }
    fn moon(&self, d: V3) -> V3 {
        self.fill.1 * smooth(0.86, 0.97, d.dot(self.fill.0))
    }
    fn pick_moon(&self, a: f32, b: f32) -> (V3, V3) {
        let c = self.fill.0;
        let t = v3(0.0, 0.0, 1.0).cross(c).norm();
        let s = c.cross(t);
        let z = 1.0 - a * 0.14;
        let r = (1.0 - z * z).sqrt();
        let p = b * std::f32::consts::TAU;
        let d = t * (r * p.cos()) + s * (r * p.sin()) + c * z;
        (d, self.moon(d) * (std::f32::consts::TAU * 0.14))
    }
    /// 朝窗上隨機一點：(方向, 除過機率的能量)
    fn pick(&self, a: f32, b: f32) -> (V3, V3) {
        let (a, b) = ((a * 2.0 - 1.0) * self.hw, (b * 2.0 - 1.0) * self.hh);
        let r2 = 1.0 + a * a + b * b;
        let d = (self.c + self.u * a + self.v * b) * (1.0 / r2.sqrt());
        (d, self.key * (4.0 * self.hw * self.hh / (r2 * r2.sqrt()) * self.window(d)))
    }
}

fn around(n: V3, a: f32, b: f32, power: f32) -> V3 {
    let t = if n.x.abs() < 0.8 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 1.0, 0.0) }.cross(n).norm();
    let s = n.cross(t);
    let z = (1.0 - a).powf(1.0 / (power + 1.0));
    let r = (1.0 - z * z).max(0.0).sqrt();
    let p = b * std::f32::consts::TAU;
    (t * (r * p.cos()) + s * (r * p.sin()) + n * z).norm()
}

/// 燒出一只盞。`heat` 大於零時還帶著窯溫。
pub fn fire(b: &Bowl, w: usize, h: usize, spp: u32, day: bool, heat: f32) -> Canvas {
    let st = Studio::new(day);
    let mut out = Canvas::new(w, h);
    let look = v3(0.06, 0.0, b.height * 0.42);
    let elev = 33f32.to_radians();
    let dist = 7.0;
    let eye = look + v3(0.0, -elev.cos(), elev.sin()) * dist;
    let fwd = (look - eye).norm();
    let right = v3(1.0, 0.0, 0.0);
    let up = right.cross(fwd);
    let zoom = 1.30 / dist;
    let side = (spp as f32).sqrt() as u32;
    let mut cast = crate::image::Field::new(w, h, 0.0);
    par_rows(&mut cast.v, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let mut g = Rng(hash2(x as i32, y as i32, 6));
            let n = side * side / 2 + 1;
            for _ in 0..n {
                let sx = ((x as f32 + g.f()) / w as f32 * 2.0 - 1.0) * zoom;
                let sy = (h as f32 - (y as f32 + g.f()) * 2.0) / w as f32 * zoom - 0.03 * zoom;
                let dir = (fwd + right * sx + up * sy).norm();
                let p = eye + dir * (-eye.z / dir.z) + v3(0.0, 0.0, 0.002);
                if dir.z < 0.0 && p.x.hypot(p.y) < 2.6 {
                    let d = if g.f() < 0.60 { st.pick(g.f(), g.f()).0 } else { around(v3(0.0, 0.0, 1.0), g.f(), g.f(), 1.0) };
                    if b.march(p + d * 0.003, d, 6.0).is_some() {
                        *o += 1.0 / n as f32;
                    }
                }
            }
        }
    });
    let cast = cast.blur(w as f32 / 120.0);
    par_rows(&mut out.px, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let mut g = Rng(hash2(x as i32, y as i32, 5));
            let mut sum = [0.0f32; 4];
            for k in 0..side * side {
                let (jx, jy) = (((k % side) as f32 + g.f()) / side as f32, ((k / side) as f32 + g.f()) / side as f32);
                let sx = ((x as f32 + jx) / w as f32 * 2.0 - 1.0) * zoom;
                let sy = (h as f32 - (y as f32 + jy) * 2.0) / w as f32 * zoom - 0.03 * zoom;
                let dir = (fwd + right * sx + up * sy).norm();
                match b.march(eye, dir, 20.0) {
                    Some(t) => {
                        let c = tone1(trace(b, &st, eye + dir * t, dir, &mut g, heat, 0, V3::ONE));
                        sum[0] += c.x;
                        sum[1] += c.y;
                        sum[2] += c.z;
                        sum[3] += 1.0;
                    }
                    None => {}
                }
            }
            let mut c = sum.map(|v| v / (side * side) as f32);
            // 影子收成一個橢圓，淡掉以前不會碰到圖的邊。
            let (ex, ey) = (x as f32 / w as f32, y as f32 / h as f32);
            let fade = smooth(1.0, 0.42, ((ex - 0.52) / 0.48).hypot((ey - 0.64) / 0.36));
            let a = cast.at(x as i32, y as i32) * fade * if day { 0.62 } else { 0.5 } * (1.0 - c[3]);
            c = [c[0] + st.shadow.x * a, c[1] + st.shadow.y * a, c[2] + st.shadow.z * a, c[3] + a];
            *o = c;
        }
    });
    out
}

fn tone1(c: V3) -> V3 {
    // 單一光路偶爾太亮，先壓住再沖印，免得留下白點。
    crate::image::tone(c.map(|v| v.min(9.0)))
}

#[allow(clippy::too_many_arguments)]
fn trace(b: &Bowl, st: &Studio, mut p: V3, mut d: V3, g: &mut Rng, heat: f32, start: u32, mut thr: V3) -> V3 {
    let mut sum = V3::ZERO;
    for depth in start..5 {
        let (_, pos) = b.sample(p);
        let mut n = b.normal(p);
        let sk = b.surface(p, pos, n);
        if sk.bump > 0.0 {
            // 釉面並不完全平，反光才會微微晃動。
            let (qx, qy) = (p.x * 5.0 + p.z * 3.1, p.y * 5.0 - p.z * 2.3);
            n = (n + v3(noise(qx, qy, 71), noise(qx, qy, 72), noise(qx, qy, 73)) * 0.012).norm();
        }
        if n.dot(d) > 0.0 {
            n = (n - d * (n.dot(d) * 1.02)).norm();
        }
        if heat > 0.0 {
            let k = heat * mix(0.82, 1.04, smooth(0.0, 0.6, pos.abs()));
            sum += thr * incandescent(k);
            thr = thr * (1.0 - 0.55 * sat(heat));
        }
        let cosi = (-d.dot(n)).max(0.0);
        let fr = if sk.f0 > 0.0 { sk.f0 + (1.0 - sk.f0) * (1.0 - cosi).powi(5) } else { 0.0 };
        let q = p + n * 0.004;
        let refl = d - n * (2.0 * d.dot(n));
        let nd = if sk.rough > 0.02 { around(refl, g.f(), g.f(), 2.0 / (sk.rough * sk.rough).max(1e-4)) } else { refl };
        // 第一次碰到釉面時，反光與漫射兩條路都走，釉光才乾淨。
        let mirror = start == depth && depth <= 2;
        if mirror && fr > 0.0 && nd.dot(n) > 0.0 {
            sum += match b.march(q, nd, 6.0) {
                Some(t) => trace(b, st, q + nd * t, nd, g, heat, depth + 2, thr * fr),
                None => thr * (st.sky(nd) + st.key * st.window(nd)) * fr,
            };
        }
        if !mirror && g.f() < fr {
            if nd.dot(n) <= 0.0 {
                break;
            }
            d = nd;
            match b.march(q, d, 6.0) {
                Some(t) => p = q + d * t,
                None => {
                    // 漫射之後才經反光照到窗的路徑是焦散，取樣少時只會變成雜點。
                    sum += thr * st.dome(d);
                    break;
                }
            }
        } else {
            if mirror {
                thr = thr * (1.0 - fr);
            }
            let (ld, le) = st.pick(g.f(), g.f());
            let nl = n.dot(ld);
            if nl > 0.0 && le.x > 0.0 && b.march(q, ld, 6.0).is_none() {
                sum += thr * sk.color * le * (nl / std::f32::consts::PI);
            }
            let (ld, le) = st.pick_moon(g.f(), g.f());
            let nl = n.dot(ld);
            if nl > 0.0 && b.march(q, ld, 6.0).is_none() {
                sum += thr * sk.color * le * (nl / std::f32::consts::PI);
            }
            thr = thr * sk.color;
            d = around(n, g.f(), g.f(), 1.0);
            match b.march(q, d, 6.0) {
                Some(t) => p = q + d * t,
                None => {
                    sum += thr * st.dome(d);
                    break;
                }
            }
        }
        if thr.max_c() < 0.02 {
            break;
        }
    }
    sum
}
