//! 平放的器物（盤、試片、底足），從正上方看。
//!
//! 光走的路是真的：碰到釉面先反射一部分，剩下的折進釉裡，被釉吸走一些顏色，
//! 碰到胎再散出來。釉面是胎面加上釉之後「被表面張力拉平」的樣子，
//! 所以凹處自然積得厚、稜線自然薄到露胎，不用另外畫。
use crate::image::{tone, Canvas, Field};
use crate::math::*;

/// 一種釉。長度單位都是頁面上的像素。
#[derive(Clone)]
pub struct Glaze {
    /// 每走一個單位吸走多少紅、綠、藍。
    pub absorb: V3,
    /// 釉裡細小氣泡的乳光：散射強度與顏色。
    pub milk: f32,
    pub milk_color: V3,
    /// 開片：強度、大小、顏色。
    pub crackle: f32,
    pub crackle_size: f32,
    pub crackle_color: V3,
}

#[derive(Clone)]
pub struct Clay {
    pub body: V3,
    /// 釉薄處，胎裡的鐵氧化成的顏色（紫口鐵足）。
    pub iron: V3,
    /// 釉線旁、窯火舔過的地方（火石紅）。
    pub flash: V3,
}

/// 照明。方向：x 向右、y 向上、z 朝看的人。
#[derive(Clone)]
pub struct Light {
    pub key_dir: V3,
    pub key: V3,
    pub key_size: (f32, f32),
    /// 窗格：幾欄幾列（1,1 就是沒有窗格）。
    pub panes: (u32, u32),
    pub sky_top: V3,
    pub sky_side: V3,
    /// 另一側的弱光。
    pub fill_dir: V3,
    pub fill: V3,
    pub shadow: f32,
    pub shadow_color: V3,
    /// 主光就在近處時的位置與亮度減半的距離（頁面像素）；沒有就是遠方的光。
    pub near: Option<(f32, f32, f32)>,
    /// 還燒紅著的東西：位置、離面高度與顏色，會照亮旁邊。
    pub embers: Vec<(f32, f32, f32, V3)>,
}

impl Light {
    fn falloff(&self, px: f32, py: f32) -> f32 {
        self.near.map_or(1.0, |(x, y, r)| 1.0 / (1.0 + ((px - x).powi(2) + (py - y).powi(2)) / (r * r)))
    }
    fn basis(&self) -> (V3, V3, V3) {
        let c = self.key_dir.norm();
        let u = v3(0.0, 0.0, 1.0).cross(c).norm();
        (c, u, c.cross(u))
    }
    /// 從某個方向看過去的亮度（反射用）。`soft` 是釉面的粗糙程度。
    pub fn env(&self, d: V3, soft: f32, key: f32) -> V3 {
        let up = sat(d.z);
        let mut e = mix3(self.sky_side, self.sky_top, up.powf(0.6));
        let (c, u, v) = self.basis();
        let k = d.dot(c);
        if k > 0.05 {
            let (a, b) = (d.dot(u) / k, d.dot(v) / k);
            let (hw, hh) = self.key_size;
            let mut w = smooth(hw + soft, hw - soft, a.abs()) * smooth(hh + soft, hh - soft, b.abs());
            let bar = |x: f32, h: f32, n: u32| {
                let mut m = 1.0f32;
                for i in 1..n {
                    let p = -h + 2.0 * h * i as f32 / n as f32;
                    m *= 1.0 - smooth(0.035 + soft, 0.0, (x - p).abs());
                }
                m
            };
            w *= bar(a, hw, self.panes.0) * bar(b, hh, self.panes.1);
            e += self.key * (w * key);
        }
        let f = d.dot(self.fill_dir.norm());
        e + self.fill * smooth(0.90, 0.99, f)
    }
    /// 漫射用的一組方向與能量。
    fn samples(&self) -> (Vec<(V3, V3)>, usize) {
        let mut o = vec![];
        let (c, u, v) = self.basis();
        let (n, m) = (5, 7);
        let (hw, hh) = self.key_size;
        for j in 0..m {
            for i in 0..n {
                let a = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * hw;
                let b = ((j as f32 + 0.5) / m as f32 * 2.0 - 1.0) * hh;
                let r = (1.0 + a * a + b * b).sqrt();
                let d = (c + u * a + v * b) / r;
                let solid = 4.0 * hw * hh / (n * m) as f32 / (r * r * r);
                o.push((d, self.key * (solid * 0.86)));
            }
        }
        let keys = o.len();
        let k = 28;
        for i in 0..k {
            // 半球上均勻分布。
            let z = (i as f32 + 0.5) / k as f32;
            let r = (1.0 - z * z).sqrt();
            let a = i as f32 * 2.399963;
            let d = v3(r * a.cos(), r * a.sin(), z);
            let e = mix3(self.sky_side, self.sky_top, z.powf(0.6));
            o.push((d, e * (std::f32::consts::TAU / k as f32)));
        }
        o.push((self.fill_dir.norm(), self.fill * 0.12));
        (o, keys)
    }
}

pub struct Piece {
    /// 每個頁面像素幾格。
    pub r: f32,
    /// 到外緣的距離（正的在裡面），單位是格。
    pub inside: Field,
    /// 胎面高度（頁面像素）。
    pub body: Field,
    /// 上了幾層釉（釉的平均厚度，頁面像素）；0 就是素胎。
    pub coats: Field,
    /// 胎面泛紅的程度（釉線旁的火石紅）。
    pub flush: Field,
    /// 釉面被拉平的程度（頁面像素）。
    pub tension: f32,
    /// 釉薄到多少就透出胎裡的鐵色（頁面像素）。
    pub thin: (f32, f32),
    pub seed: u64,
}

pub struct Baked {
    top: Field,
    thick: Field,
    e: [Field; 3],
    vis: Field,
    ao: Field,
}

impl Piece {
    /// 上釉：算出釉面與各處的厚度。
    fn glaze_surface(&self) -> (Field, Field) {
        let flat = self.body.blur(self.tension * self.r);
        let near = self.body.blur(self.tension * self.r * 0.4);
        let mut top = Field::new(self.body.w, self.body.h, 0.0);
        let mut thick = top.clone();
        for i in 0..top.v.len() {
            let c = self.coats.v[i];
            let want = mix(near.v[i], flat.v[i], 0.86) + c;
            let t = smax(want - self.body.v[i], 0.16 * c, 0.75 * c.max(0.02));
            thick.v[i] = t.max(0.0) * smooth(0.0, 0.25, c);
            top.v[i] = self.body.v[i] + thick.v[i];
        }
        (top.blur(0.35 * self.r), thick)
    }

    /// 算好與視線無關的部分：各處收到多少光、影子落在哪裡。
    pub fn bake(&self, light: &Light) -> Baked {
        let (top, thick) = self.glaze_surface();
        let (w, h) = (top.w, top.h);
        let half = 2usize;
        let (lw, lh) = (w / half, h / half);
        let solid = Field::from_fn(lw, lh, |x, y| {
            let (sx, sy) = ((x * half) as i32, (y * half) as i32);
            if self.inside.at(sx, sy) > 0.0 { top.at(sx, sy) } else { 0.0 }
        });
        let peak = solid.v.iter().cloned().fold(0.0, f32::max);
        let cell = half as f32 / self.r;
        let (lights, keys) = light.samples();
        let open: f32 = lights.iter().map(|(d, l)| l.lum() * d.z.max(0.0)).sum();
        let mut buf = vec![[0.0f32; 5]; lw * lh];
        par_rows(&mut buf, lw, |y, row| {
            let mut rng = Rng(hash(y as u64 + self.seed));
            for (x, o) in row.iter_mut().enumerate() {
                let z0 = solid.at(x as i32, y as i32);
                let (gx, gy) = solid.grad(x as i32, y as i32);
                let on = self.inside.at((x * half) as i32, (y * half) as i32) > 0.0;
                let n = if on { v3(-gx / cell, gy / cell, 1.0).norm() } else { v3(0.0, 0.0, 1.0) };
                let (mut e, mut seen, mut sky, mut skyn) = (V3::ZERO, 0.0, 0.0, 0.0);
                let j = rng.f();
                let (px, py) = ((x as f32 + 0.5) * cell, (y as f32 + 0.5) * cell);
                let near = light.falloff(px, py);
                for (i, (d, l)) in lights.iter().enumerate() {
                    let nl = n.dot(*d);
                    if nl <= 0.0 && on {
                        continue;
                    }
                    let mut vis = 1.0f32;
                    let hl = (d.x * d.x + d.y * d.y).sqrt();
                    if hl > 1e-3 {
                        let (sx, sy, sz) = (d.x / hl, -d.y / hl, d.z / hl * cell);
                        let mut t = 1.0 + j;
                        while vis > 0.0 {
                            let z = z0 + 0.15 + sz * t;
                            if z > peak || t > 260.0 {
                                break;
                            }
                            let q = solid.get(x as f32 + 0.5 + sx * t, y as f32 + 0.5 + sy * t);
                            vis = vis.min(1.0 - sat((q - z) * 1.6));
                            t *= 1.14;
                            t += 0.6;
                        }
                    }
                    e += *l * (nl.max(0.0) * vis * if i < keys { near } else { 1.0 });
                    seen += l.lum() * d.z.max(0.0) * vis;
                    if d.z > 0.3 {
                        sky += vis;
                        skyn += 1.0;
                    }
                }
                for (ex, ey, ez, c) in &light.embers {
                    let v = v3(ex - px, py - ey, *ez);
                    let l2 = v.dot(v);
                    e += *c * (n.dot(v * (1.0 / l2.sqrt())).max(0.0) / l2);
                }
                *o = [e.x, e.y, e.z, seen / open, sky / skyn];
            }
        });
        let pick = |k: usize| Field { w: lw, h: lh, v: buf.iter().map(|b| b[k]).collect() }.blur(0.7);
        Baked { top, thick, e: [pick(0), pick(1), pick(2)], vis: pick(3).blur(1.2), ao: pick(4) }
    }

    pub fn shade(&self, b: &Baked, light: &Light, glaze: impl Fn(f32, f32) -> Glaze + Sync, clay: impl Fn(f32, f32) -> Clay + Sync, emit: impl Fn(f32, f32) -> V3 + Sync) -> Canvas {
        let (w, h) = (b.top.w, b.top.h);
        let mut out = Canvas::new(w, h);
        let r = self.r;
        let seed = self.seed;
        let frame = |x: f32, y: f32| smooth(0.0, 13.0 * r, x.min(w as f32 - x).min(y).min(h as f32 - y));
        par_rows(&mut out.px, w, |y, row| {
            for (x, o) in row.iter_mut().enumerate() {
                let d = self.inside.at(x as i32, y as i32);
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cover = sat(d + 0.5);
                // 極淡的影子平順地收到零，否則會看見一圈邊緣，圖的四邊也會透出一個方框。
                let dim = 1.0 - b.vis.get(cx * 0.5, cy * 0.5);
                let shade = light.shadow * dim * smooth(0.05, 0.34, dim) * frame(cx, cy);
                let sh = light.shadow_color * shade;
                if cover <= 0.0 {
                    *o = [sh.x, sh.y, sh.z, shade];
                    continue;
                }
                let (px, py) = (cx / r, cy / r);
                let (gx, gy) = b.top.grad(x as i32, y as i32);
                let n = v3(-gx * r, gy * r, 1.0).norm();
                // 折進釉裡，走到胎面。
                let eta = 1.0 / 1.5;
                let cosi = n.z;
                let k = 1.0 - eta * eta * (1.0 - cosi * cosi);
                let tr = v3(0.0, 0.0, -eta) + n * (eta * cosi - k.sqrt());
                let t0 = b.thick.get(cx, cy);
                let run = t0 / (-tr.z).max(0.2);
                let (qx, qy) = (cx + tr.x * run * r, cy - tr.y * run * r);
                let t = mix(t0, b.thick.get(qx, qy), 0.6);
                let g = glaze(px, py);
                let clay = clay(px, py);
                let bare = smooth(0.22, 0.03, self.coats.get(cx, cy));
                // 胎：砂粒與鐵點。
                let grit = fbm(px * 0.53 + py * 0.11, py * 0.57 - px * 0.13, 4, seed + 5) * 0.55 + fbm(px * 0.09, py * 0.09, 3, seed + 6) * 0.45;
                let thin = smooth(self.thin.1, self.thin.0, t) * (1.0 - bare);
                let flush = self.flush.get(cx, cy) * bare * sat(0.75 + grit * 1.1);
                let mut body = mix3(clay.body, clay.iron, sat(thin * 0.85 + bare * sat(grit * 0.22)));
                body = mix3(body, clay.flash, sat(flush));
                body = body * (1.0 + grit * mix(0.08, 0.30, bare));
                // 鐵點大小不一，稀疏。
                let (cd, _, cid) = cells(px * 0.075, py * 0.075, 1.0, seed + 9);
                let big = (cid >> 20 & 0xff) as f32 / 255.0;
                if big > 0.55 {
                    let rad = 0.10 * (big - 0.40);
                    let s = smooth(rad, rad * 0.35, cd + noise(px * 0.8, py * 0.8, seed + 10) * rad * 0.4);
                    body = mix3(body, clay.iron * 0.35, s * 0.75);
                }
                let mut alb = body;
                if bare < 1.0 {
                    let through = (g.absorb * (-2.0 * t)).map(f32::exp);
                    let milk = 1.0 - (-g.milk * t).exp();
                    let milk_c = g.milk_color * (g.absorb * (-1.35 * t)).map(f32::exp);
                    let mut gl = mix3(body * through, milk_c, milk);
                    if g.crackle > 0.0 {
                        // 開片在釉的中層：大裂先出現，細裂在大裂之間。
                        let warp = (noise(px * 0.05, py * 0.05, seed + 20) * 5.0, noise(px * 0.05, py * 0.05, seed + 21) * 5.0);
                        let (ux, uy) = ((qx / r * 0.5 + px * 0.5 + warp.0) / g.crackle_size, (qy / r * 0.5 + py * 0.5 + warp.1) / g.crackle_size);
                        let (_, e1, _) = cells(ux, uy, 0.95, seed + 22);
                        let (_, e2, id2) = cells(ux * 2.7, uy * 2.7, 0.95, seed + 23);
                        let fade = 0.55 + 0.45 * noise(px * 0.03, py * 0.03, seed + 24);
                        let l1 = smooth(0.75 / g.crackle_size, 0.0, e1) * 0.95;
                        let l2 = smooth(1.35 / g.crackle_size, 0.0, e2) * 0.55 * smooth(0.35, 0.8, (id2 >> 13 & 0xff) as f32 / 255.0);
                        let c = g.crackle * sat(l1.max(l2)) * fade * smooth(0.5, 1.6, t);
                        gl = mix3(gl, gl * g.crackle_color, c);
                    }
                    alb = mix3(gl, body, bare);
                }
                let (hx, hy) = (mix(cx, qx, 0.7) * 0.5, mix(cy, qy, 0.7) * 0.5);
                let e = v3(b.e[0].get(hx, hy), b.e[1].get(hx, hy), b.e[2].get(hx, hy));
                let mut c = alb * e * (1.0 / std::f32::consts::PI);
                // 釉面反光。
                let f0 = 0.043 * (1.0 - bare);
                let fr = f0 + (1.0 - f0) * (1.0 - n.z).powi(5) * (1.0 - bare);
                let ripple = v3(noise(px * 0.35, py * 0.35, seed + 30), noise(px * 0.35, py * 0.35, seed + 31), 0.0) * 0.004;
                let m = (n + ripple).norm();
                let refl = v3(2.0 * m.z * m.x, 2.0 * m.z * m.y, 2.0 * m.z * m.z - 1.0);
                let occ = b.ao.get(cx * 0.5, cy * 0.5);
                c = c * (1.0 - fr) + light.env(refl, 0.05, light.falloff(px, py)) * (fr * mix(0.35, 1.0, occ));
                let hot = emit(px, py);
                if hot.x > 0.0 {
                    c = c * (1.0 - 0.6 * sat(hot.x)) + hot * (mix(0.72, 1.0, n.z) * (1.0 + 0.10 * grit));
                }
                let c = tone(c);
                let a = cover + shade * (1.0 - cover);
                *o = [c.x * cover + sh.x * (1.0 - cover), c.y * cover + sh.y * (1.0 - cover), c.z * cover + sh.z * (1.0 - cover), a];
            }
        });
        out
    }
}

/// 燒紅的顏色：暗紅、橙、黃白。
pub fn incandescent(t: f32) -> V3 {
    let t = t.max(0.0);
    v3(1.9 * t.powf(1.1), 0.62 * t.powf(2.2), 0.13 * t.powf(4.0)) * (0.4 + t)
}

/// 圓角矩形到外緣的距離（裡面為正）。
pub fn round_rect(x: f32, y: f32, cx: f32, cy: f32, hw: f32, hh: f32, rad: f32) -> f32 {
    let (dx, dy) = ((x - cx).abs() - hw + rad, (y - cy).abs() - hh + rad);
    let out = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    rad - out - dx.max(dy).min(0.0)
}
