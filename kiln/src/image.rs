//! 線性光的畫布，與沖印成檔案的最後一步。
use crate::math::*;
use std::path::Path;

/// 預乘透明度的線性 RGBA。
#[derive(Clone)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

/// 沖印曲線：中間調照實，亮部慢慢收，釉面的反光才不會死白。
pub fn tone(c: V3) -> V3 {
    let f = |x: f32| {
        let x = x.max(0.0);
        let k = 0.72;
        if x < k { x } else { k + (1.0 - k) * (1.0 - (-(x - k) / (1.0 - k)).exp()) }
    };
    // 很亮的地方稍微往白走，跟底片一樣。
    let m = c.max_c();
    let c = if m > 0.9 { mix3(c, V3::splat(m), smooth(0.9, 5.0, m) * 0.7) } else { c };
    c.map(f)
}
fn srgb(x: f32) -> f32 {
    let x = sat(x);
    if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }
    /// 縮小 n 倍（逐格平均），先沖印再平均，邊緣才乾淨。
    pub fn down(&self, n: usize) -> Canvas {
        let (w, h) = (self.w / n, self.h / n);
        let mut o = Canvas::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let mut s = [0.0f32; 4];
                for j in 0..n {
                    for i in 0..n {
                        let p = self.px[(y * n + j) * self.w + x * n + i];
                        for k in 0..4 {
                            s[k] += p[k];
                        }
                    }
                }
                o.px[y * w + x] = s.map(|v| v / (n * n) as f32);
            }
        }
        o
    }
    /// 疊在另一張上面。
    pub fn over(&mut self, back: &Canvas, x0: usize, y0: usize) {
        for y in 0..back.h {
            for x in 0..back.w {
                let o = &mut self.px[(y + y0) * self.w + x + x0];
                let (q, k) = (back.px[y * back.w + x], 1.0 - o[3]);
                *o = [o[0] + q[0] * k, o[1] + q[1] * k, o[2] + q[2] * k, o[3] + q[3] * k];
            }
        }
    }
    pub fn crop(&self, x0: usize, y0: usize, w: usize, h: usize) -> Canvas {
        let mut o = Canvas::new(w, h);
        for y in 0..h {
            o.px[y * w..(y + 1) * w].copy_from_slice(&self.px[(y0 + y) * self.w + x0..(y0 + y) * self.w + x0 + w]);
        }
        o
    }
    /// 轉成一般的 8 位元 RGBA（帶極淡的顆粒，避免漸層出現色階）。
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for (i, p) in self.px.iter().enumerate() {
            let a = sat(p[3]);
            let g = ((hash(i as u64 * 7 + 1) >> 48) as f32 / 65535.0 - 0.5) * 1.2;
            for k in 0..3 {
                let v = if a > 1e-4 { srgb(p[k] / a) } else { 0.0 };
                out.push((v * 255.0 + 0.5 + g).clamp(0.0, 255.0) as u8);
            }
            out.push((a * 255.0 + 0.5) as u8);
        }
        out
    }
    pub fn save_webp(&self, path: &Path, quality: f32) {
        std::fs::write(path, self.webp(quality, 90)).unwrap();
    }
    pub fn webp(&self, quality: f32, alpha: i32) -> Vec<u8> {
        encode(&self.rgba(), self.w, self.h, quality, alpha)
    }
}

/// 兩種光之間的差別，做成可以疊上去的一層（單一顏色加透明度）。
pub struct Layer {
    /// 在原圖裡的位置（格）：x、y、寬、高。
    pub at: [usize; 4],
    pub webp: Vec<u8>,
}
pub fn layer(base: &Canvas, full: &Canvas, tint: [f32; 3], quality: i32) -> Layer {
    let (w, h) = (base.w, base.h);
    let mut a = vec![0.0f32; w * h];
    par_rows(&mut a, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let (b, f) = (base.px[y * w + x], full.px[y * w + x]);
            if b[3] < 1e-3 {
                continue;
            }
            // 三個色版一起求最接近的透明度：單看一版時，已經飽和的那一版會放大誤差。
            let (mut up, mut dn) = (0.0, 4e-3);
            for k in 0..3 {
                let (p, q) = (srgb(b[k] / b[3]), srgb(f[k] / f[3].max(1e-3)));
                up += (q - p) * (tint[k] - p);
                dn += (tint[k] - p).powi(2);
            }
            *o = sat(up / dn) * b[3];
        }
    });
    let on = |x: usize, y: usize| a[y * w + x] > 0.016;
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if on(x, y) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 {
        (x0, y0, x1, y1) = (0, 0, 2, 2);
    }
    // 對齊到偶數格，疊回去時不會差半個像素。
    (x0, y0) = (x0 & !1, y0 & !1);
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut rgba = Vec::with_capacity(cw * ch * 4);
    for y in y0..y1 {
        for x in x0..x1 {
            rgba.extend(tint.map(|v| (v * 255.0) as u8));
            rgba.push((sat(a[y * w + x] - 0.008) * 255.0 + 0.5) as u8);
        }
    }
    Layer { at: [x0, y0, cw, ch], webp: encode(&rgba, cw, ch, 40.0, quality) }
}

fn encode(rgba: &[u8], w: usize, h: usize, quality: f32, alpha: i32) -> Vec<u8> {
    let mut cfg = webp::WebPConfig::new().unwrap();
    cfg.quality = quality;
    cfg.method = 6;
    cfg.alpha_quality = alpha;
    cfg.use_sharp_yuv = 1;
    webp::Encoder::from_rgba(rgba, w as u32, h as u32).encode_advanced(&cfg).unwrap().to_vec()
}

/// 單一數值的圖：高度、厚度、遮罩。
#[derive(Clone)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}
impl Field {
    pub fn new(w: usize, h: usize, a: f32) -> Field {
        Field { w, h, v: vec![a; w * h] }
    }
    pub fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> f32 + Sync) -> Field {
        let mut o = Field::new(w, h, 0.0);
        par_rows(&mut o.v, w, |y, row| {
            for (x, p) in row.iter_mut().enumerate() {
                *p = f(x, y);
            }
        });
        o
    }
    pub fn at(&self, x: i32, y: i32) -> f32 {
        self.v[y.clamp(0, self.h as i32 - 1) as usize * self.w + x.clamp(0, self.w as i32 - 1) as usize]
    }
    /// 雙線性取樣（座標以格為單位）。
    pub fn get(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x - 0.5, y - 0.5);
        let (xf, yf) = (x.floor(), y.floor());
        let (xi, yi) = (xf as i32, yf as i32);
        let (u, v) = (x - xf, y - yf);
        mix(mix(self.at(xi, yi), self.at(xi + 1, yi), u), mix(self.at(xi, yi + 1), self.at(xi + 1, yi + 1), u), v)
    }
    pub fn grad(&self, x: i32, y: i32) -> (f32, f32) {
        ((self.at(x + 1, y) - self.at(x - 1, y)) * 0.5, (self.at(x, y + 1) - self.at(x, y - 1)) * 0.5)
    }
    /// 近似高斯模糊（三次方框）。釉面的表面張力就是這個。
    pub fn blur(&self, sigma: f32) -> Field {
        let mut a = self.clone();
        let r = ((sigma * sigma * 4.0 + 1.0).sqrt() * 0.5 - 0.5).max(0.0);
        for _ in 0..3 {
            a = a.box_h(r).transpose();
            a = a.box_h(r).transpose();
        }
        a
    }
    fn transpose(&self) -> Field {
        let mut o = Field::new(self.h, self.w, 0.0);
        let (w, h) = (self.w, self.h);
        par_rows(&mut o.v, h, |x, col| {
            for y in 0..h {
                col[y] = self.v[y * w + x];
            }
        });
        o
    }
    fn box_h(&self, r: f32) -> Field {
        let mut o = Field::new(self.w, self.h, 0.0);
        let w = self.w as i32;
        let (ri, rf) = (r.floor() as i32, r - r.floor());
        let norm = 1.0 / (2.0 * r + 1.0);
        par_rows(&mut o.v, self.w, |y, row| {
            let s = &self.v[y * self.w..(y + 1) * self.w];
            let g = |i: i32| s[i.clamp(0, w - 1) as usize];
            let mut sum: f64 = (-ri..=ri).map(|i| g(i) as f64).sum();
            for x in 0..w {
                row[x as usize] = ((sum + (rf * (g(x - ri - 1) + g(x + ri + 1))) as f64) as f32) * norm;
                sum += (g(x + ri + 1) - g(x - ri)) as f64;
            }
        });
        o
    }
}
