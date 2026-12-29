//! 立體器物的攝影棚：光線追蹤、窗光或窯火、桌面的影子。
use crate::image::Canvas;
use crate::math::*;

/// 表面：漫射顏色、反光的底色強度、粗糙度、釉面起伏。
pub struct Skin {
    pub color: V3,
    pub f0: f32,
    pub rough: f32,
    pub bump: f32,
}

/// 照著器物的光：一扇窗、一片天，夜裡換成窯火與月色。
pub struct Studio {
    pub c: V3,
    pub u: V3,
    pub v: V3,
    pub hw: f32,
    pub hh: f32,
    pub key: V3,
    pub top: V3,
    pub side: V3,
    pub floor: V3,
    pub fill: (V3, V3),
    pub panes: bool,
    pub shadow: V3,
}

impl Studio {
    pub fn new(day: bool) -> Studio {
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

/// 怎麼看它。
pub struct Shot {
    pub w: usize,
    pub h: usize,
    pub spp: u32,
    pub look: V3,
    /// 俯角（度）。
    pub elev: f32,
    /// 畫面半寬對應的長度。
    pub zoom: f32,
    /// 畫面往上挪多少。
    pub lift: f32,
    /// 桌面影子收成的橢圓：中心與半徑（畫面比例）。
    pub pool: [f32; 4],
    pub shade: f32,
}

pub trait Thing: Sync {
    fn march(&self, o: V3, d: V3, tmax: f32) -> Option<f32>;
    /// 碰到的地方：法線與表面。
    fn touch(&self, p: V3) -> (V3, Skin);
}

pub fn shoot(b: &impl Thing, st: &Studio, s: &Shot) -> Canvas {
    let (w, h, spp) = (s.w, s.h, s.spp);
    let mut out = Canvas::new(w, h);
    let elev = s.elev.to_radians();
    let dist = 7.0;
    let eye = s.look + v3(0.0, -elev.cos(), elev.sin()) * dist;
    let fwd = (s.look - eye).norm();
    let right = v3(1.0, 0.0, 0.0);
    let up = right.cross(fwd);
    let zoom = s.zoom / dist;
    let side = (spp as f32).sqrt() as u32;
    let mut cast = crate::image::Field::new(w, h, 0.0);
    par_rows(&mut cast.v, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let mut g = Rng(hash2(x as i32, y as i32, 6));
            let n = side * side / 2 + 1;
            for _ in 0..n {
                let sx = ((x as f32 + g.f()) / w as f32 * 2.0 - 1.0) * zoom;
                let sy = (h as f32 - (y as f32 + g.f()) * 2.0) / w as f32 * zoom - s.lift * zoom;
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
                let sy = (h as f32 - (y as f32 + jy) * 2.0) / w as f32 * zoom - s.lift * zoom;
                let dir = (fwd + right * sx + up * sy).norm();
                match b.march(eye, dir, 20.0) {
                    Some(t) => {
                        let c = tone1(trace(b, st, eye + dir * t, dir, &mut g, 0, V3::ONE));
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
            let fade = smooth(1.0, 0.42, ((ex - s.pool[0]) / s.pool[2]).hypot((ey - s.pool[1]) / s.pool[3]));
            let a = cast.at(x as i32, y as i32) * fade * s.shade * (1.0 - c[3]);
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

fn trace(b: &impl Thing, st: &Studio, mut p: V3, mut d: V3, g: &mut Rng, start: u32, mut thr: V3) -> V3 {
    let mut sum = V3::ZERO;
    for depth in start..5 {
        let (mut n, sk) = b.touch(p);
        if sk.bump > 0.0 {
            // 釉面並不完全平，反光才會微微晃動。
            let (qx, qy) = (p.x * 5.0 + p.z * 3.1, p.y * 5.0 - p.z * 2.3);
            n = (n + v3(noise(qx, qy, 71), noise(qx, qy, 72), noise(qx, qy, 73)) * 0.012).norm();
        }
        if n.dot(d) > 0.0 {
            n = (n - d * (n.dot(d) * 1.02)).norm();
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
                Some(t) => trace(b, st, q + nd * t, nd, g, depth + 2, thr * fr),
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
