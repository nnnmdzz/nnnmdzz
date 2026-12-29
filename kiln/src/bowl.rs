//! 盞：拉坯、上釉、入窯。
//!
//! 每一只都由種子決定：坯的高矮與歪斜、釉浸到哪裡、窯火走到哪裡。
//! 「入窯一色，出窯萬彩」：選的是釉，出來什麼樣子由火決定。
use crate::image::Canvas;
use crate::math::*;
use crate::studio::{shoot, Shot, Skin, Studio, Thing};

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
            Kind::Jun => "钧紫",
            Kind::Red => "霁红",
            Kind::Hare => "兔毫",
            Kind::Oil => "油滴",
            Kind::Yohen => "曜变",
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

    fn walk(&self, o: V3, d: V3, tmax: f32) -> Option<f32> {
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

impl Thing for Bowl {
    fn march(&self, o: V3, d: V3, tmax: f32) -> Option<f32> {
        self.walk(o, d, tmax)
    }
    fn touch(&self, p: V3) -> (V3, Skin) {
        let (_, pos) = self.sample(p);
        let n = self.normal(p);
        (n, self.surface(p, pos, n))
    }
}

/// 燒出一只盞。
pub fn fire(b: &Bowl, w: usize, h: usize, spp: u32, day: bool) -> Canvas {
    let shot = Shot { w, h, spp, look: v3(0.06, 0.0, b.height * 0.42), elev: 33.0, zoom: 1.30, lift: 0.03, pool: [0.52, 0.64, 0.48, 0.36], shade: if day { 0.62 } else { 0.5 } };
    shoot(b, &Studio::new(day), &shot)
}
