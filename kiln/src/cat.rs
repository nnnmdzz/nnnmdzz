//! 守窯的貓：白地黑花的小瓷塑，背對著人，蹲在窯口看火。
use crate::image::Canvas;
use crate::math::*;
use crate::studio::{shoot, Shot, Skin, Studio, Thing};

/// 距離先烘成立體的格點再查：光線走一步只要讀八個數，不必重算整隻貓。
const STEP: f32 = 0.0105;
const NX: usize = 128;
const NZ: usize = 112;
const LOW: V3 = V3 { x: -0.667, y: -0.667, z: -0.02 };

/// 尾巴一節一節接起來；`sway` 讓尾巴尖左右擺，`ear` 讓一隻耳朵抖一下。
pub struct Cat {
    tail: Vec<(V3, f32)>,
    ear: f32,
    turn: (f32, f32),
    grid: Vec<f32>,
}

impl Cat {
    pub fn sit(sway: f32, ear: f32) -> Cat {
        let n = 26;
        let mut tail = vec![];
        for i in 0..=n {
            let s = i as f32 / n as f32;
            // 從尾根貼著地面繞到右邊，末段翹起來。
            let a = mix(-1.85, 0.42, s) + sway * 0.36 * s * s;
            let rad = mix(0.22, 0.43, smooth(0.0, 0.32, s)) + 0.06 * s + 0.05 * sway * s;
            let lift = mix(0.12, 0.058, smooth(0.0, 0.25, s)) + smooth(0.55, 1.0, s) * (0.17 + 0.05 * sway);
            tail.push((v3(rad * a.cos(), rad * a.sin() * 0.92, lift), mix(0.070, 0.043, s)));
        }
        let t = 24f32.to_radians();
        let mut cat = Cat { tail, ear, turn: (t.cos(), t.sin()), grid: vec![] };
        let mut grid = vec![0.0; NX * NX * NZ];
        par_rows(&mut grid, NX, |row, line| {
            let (y, z) = (row % NX, row / NX);
            for (x, o) in line.iter_mut().enumerate() {
                *o = cat.sd(LOW + v3(x as f32, y as f32, z as f32) * STEP);
            }
        });
        cat.grid = grid;
        cat
    }

    /// 查格點；`q` 是貓自己的座標，一定在格子裡。
    fn near(&self, q: V3) -> f32 {
        let g = (q - LOW) * (1.0 / STEP);
        let (gx, gy, gz) = (g.x.clamp(0.0, NX as f32 - 1.01), g.y.clamp(0.0, NX as f32 - 1.01), g.z.clamp(0.0, NZ as f32 - 1.01));
        let (ix, iy, iz) = (gx as usize, gy as usize, gz as usize);
        let (u, v, w) = (gx - ix as f32, gy - iy as f32, gz - iz as f32);
        let at = |y: usize, z: usize| {
            let i = ((iz + z) * NX + iy + y) * NX + ix;
            mix(self.grid[i], self.grid[i + 1], u)
        };
        mix(mix(at(0, 0), at(1, 0), v), mix(at(0, 1), at(1, 1), v), w)
    }

    /// 轉到貓自己的座標：y 朝牠看的方向。
    fn own(&self, p: V3) -> V3 {
        let (c, s) = self.turn;
        v3(p.x * c + p.y * s, p.y * c - p.x * s, p.z)
    }

    fn head(&self, q: V3) -> f32 {
        // 頭再往火的方向偏一點。
        let (c, s) = (0.94, 0.34);
        let (x, y) = (q.x * c + (q.y - 0.10) * s, (q.y - 0.10) * c - q.x * s);
        let h = ball(v3(x, y, q.z - 0.825), v3(0.236, 0.205, 0.182));
        let muzzle = ball(v3(x, y - 0.150, q.z - 0.770), v3(0.085, 0.065, 0.058));
        let mut d = smin(h, muzzle, 0.05);
        for side in [-1.0f32, 1.0] {
            let tip = if side > 0.0 { self.ear } else { 0.0 };
            d = smin(d, ear(v3((x - 0.132 * side) * side, y, q.z - 0.950), tip), 0.028);
        }
        d
    }

    /// 到貓身上的距離，用貓自己的座標。
    fn sd(&self, q: V3) -> f32 {
        // 背是一條直的錐線，不往內凹：釉面上只映出一扇窗。
        let mut d = ball(q - v3(0.0, -0.070, 0.235), v3(0.268, 0.262, 0.235));
        d = smin(d, cone(q, v3(0.0, -0.075, 0.26), v3(0.0, 0.045, 0.64), 0.240, 0.158), 0.06);
        for s in [-1.0f32, 1.0] {
            // 蜷起的後腿與後腳掌。
            d = smin(d, ball(q - v3(0.185 * s, 0.03, 0.155), v3(0.098, 0.185, 0.150)), 0.045);
            d = smin(d, ball(q - v3(0.215 * s, 0.17, 0.042), v3(0.060, 0.115, 0.044)), 0.03);
            d = smin(d, stick(q, v3(0.070 * s, 0.130, 0.36), v3(0.078 * s, 0.215, 0.04), 0.050), 0.04);
        }
        d = smin(d, self.head(q), 0.075);
        let mut t = f32::MAX;
        for w in self.tail.windows(2) {
            t = t.min(cone(q, w[0].0, w[1].0, w[0].1, w[1].1));
        }
        smin(d, t, 0.040)
    }

    /// 黑斑：頭頂、背上一塊、尾巴；用筆點上去的，邊緣不齊。
    fn paint(&self, p: V3) -> f32 {
        let q = self.own(p);
        let w = fbm(q.x * 5.0 + q.z * 2.0, q.z * 5.0 - q.y * 2.0, 3, 17) * 0.11;
        let spot = |c: V3, r: V3| ball(q - c, r) + w;
        let mut d = spot(v3(0.120, -0.02, 1.02), v3(0.165, 0.18, 0.190));
        d = d.min(spot(v3(-0.165, 0.02, 1.07), v3(0.105, 0.14, 0.125)));
        d = d.min(spot(v3(-0.085, -0.20, 0.47), v3(0.130, 0.20, 0.180)));
        d = d.min(spot(v3(0.215, -0.10, 0.17), v3(0.120, 0.15, 0.115)));
        let n = self.tail.len();
        for (i, (c, r)) in self.tail.iter().enumerate() {
            let s = i as f32 / (n - 1) as f32;
            if s > 0.62 || (0.26..0.36).contains(&s) || (0.44..0.53).contains(&s) {
                d = d.min((q - *c).len() - r * 1.25 + w * 0.3);
            }
        }
        smooth(0.012, -0.012, d)
    }
}

fn ball(p: V3, r: V3) -> f32 {
    let k = v3(p.x / r.x, p.y / r.y, p.z / r.z);
    let l = k.len();
    if l < 1e-4 {
        return -r.x.min(r.y).min(r.z);
    }
    let g = v3(k.x / r.x, k.y / r.y, k.z / r.z).len();
    l * (l - 1.0) / g
}
/// 兩頭粗細不同的一節。
fn cone(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let (ab, ap) = (b - a, p - a);
    let t = sat(ap.dot(ab) / ab.dot(ab));
    (ap - ab * t).len() - mix(ra, rb, t)
}
fn stick(p: V3, a: V3, b: V3, r: f32) -> f32 {
    cone(p, a, b, r, r)
}
/// 一隻耳朵：微微外張的三角片，邊角都捏圓了；`p.x` 朝外，`tip` 是往旁邊壓下去多少。
fn ear(p: V3, tip: f32) -> f32 {
    const H: f32 = 0.180;
    const HALF: f32 = 0.105;
    const R: f32 = 0.016;
    let (s, c) = (0.20 + 0.42 * tip).sin_cos();
    let (u, v) = (p.x * c - p.z * s, p.x * s + p.z * c);
    let l = H.hypot(HALF);
    let side = (u.abs() * H + (v + 0.02 - H) * HALF) / l;
    let flat = (p.y + 0.01 - u * u * 1.6).abs() - 0.012;
    smax(smax(side, -(v + 0.05), 0.02), flat, 0.02) + R - R * 1.9
}

impl Thing for Cat {
    fn march(&self, o: V3, d: V3, tmax: f32) -> Option<f32> {
        let (o, d) = (self.own(o), self.own(d));
        // 只走格子裡的那一段。
        let high = LOW + v3(NX as f32 - 1.0, NX as f32 - 1.0, NZ as f32 - 1.0) * STEP;
        let (mut t, mut end) = (0.0f32, tmax);
        for (o, d, a, b) in [(o.x, d.x, LOW.x, high.x), (o.y, d.y, LOW.y, high.y), (o.z, d.z, LOW.z, high.z)] {
            let k = if d.abs() < 1e-7 { 1e7 } else { 1.0 / d };
            let (n, f) = ((a - o) * k, (b - o) * k);
            t = t.max(n.min(f));
            end = end.min(n.max(f));
        }
        for _ in 0..90 {
            if t > end {
                return None;
            }
            let s = self.near(o + d * t);
            if s < 0.0010 {
                // 格點有一點誤差：落點再用真正的距離校正，細的尾巴才不會有鋸齒。
                for _ in 0..2 {
                    t += self.sd(o + d * t);
                }
                return Some(t);
            }
            t += s * 0.88;
        }
        None
    }
    fn touch(&self, p: V3) -> (V3, Skin) {
        let e = 0.004;
        let at = |x: f32, y: f32, z: f32| self.sd(self.own(p + v3(x, y, z)));
        let n = v3(at(e, 0.0, 0.0) - at(-e, 0.0, 0.0), at(0.0, e, 0.0) - at(0.0, -e, 0.0), at(0.0, 0.0, e) - at(0.0, 0.0, -e)).norm();
        let q = self.own(p);
        let slip = mix3(hex(0xe8dec9), hex(0xdccbb0), sat(0.4 + fbm(q.x * 4.0, q.z * 4.0 + q.y * 3.0, 3, 21)));
        let k = self.paint(p);
        let ink = mix3(hex(0x5a3420), hex(0x1c1411), smooth(0.2, 0.9, k));
        // 腳底一圈沒有沾到釉。
        let foot = smooth(0.030, 0.016, p.z + fbm(q.x * 9.0, q.y * 9.0, 2, 22) * 0.008);
        let c = mix3(mix3(slip, ink, k), hex(0xa07a5c), foot);
        (n, Skin { color: c, f0: 0.045 * (1.0 - foot), rough: 0.03, bump: 1.0 - foot })
    }
}

/// 照著窯壁上那個孔的位置打光：左後方是火，左上方是窗或月色。
pub fn shot(cat: &Cat, w: usize, h: usize, spp: u32, day: bool) -> Canvas {
    let mut st = Studio::new(day);
    let fire = v3(-0.80, 0.55, 0.22).norm();
    if day {
        st.fill = (fire, v3(1.0, 0.42, 0.12) * 5.5);
        st.c = v3(-0.42, -0.52, 0.86).norm();
        st.key = st.key * 0.95;
    } else {
        st.fill = (fire, v3(1.0, 0.40, 0.11) * 13.0);
        st.c = v3(0.30, -0.62, 0.74).norm();
        st.key = v3(0.62, 0.80, 1.0) * 1.35;
        st.hw = 0.34;
        st.hh = 0.44;
        st.panes = true;
        st.floor = v3(0.10, 0.055, 0.03);
    }
    st.u = v3(0.0, 0.0, 1.0).cross(st.c).norm();
    st.v = st.c.cross(st.u);
    shoot(cat, &st, &Shot { w, h, spp, look: v3(0.10, 0.0, 0.50), elev: 13.0, zoom: 0.80, lift: 0.0, pool: [0.52, 0.86, 0.48, 0.13], shade: if day { 0.55 } else { 0.5 } })
}
