//! 向量、雜湊與雜訊。整座窯只靠這些，不用現成的圖形函式庫。
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    pub const ONE: V3 = v3(1.0, 1.0, 1.0);
    pub fn splat(a: f32) -> V3 {
        v3(a, a, a)
    }
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        self * (1.0 / self.len().max(1e-12))
    }
    pub fn map(self, f: impl Fn(f32) -> f32) -> V3 {
        v3(f(self.x), f(self.y), f(self.z))
    }
    pub fn lum(self) -> f32 {
        self.x * 0.2126 + self.y * 0.7152 + self.z * 0.0722
    }
    pub fn max_c(self) -> f32 {
        self.x.max(self.y).max(self.z)
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, a: f32) -> V3 {
        v3(self.x * a, self.y * a, self.z * a)
    }
}
impl Mul for V3 {
    type Output = V3;
    fn mul(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Div<f32> for V3 {
    type Output = V3;
    fn div(self, a: f32) -> V3 {
        self * (1.0 / a)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}
impl MulAssign<f32> for V3 {
    fn mul_assign(&mut self, a: f32) {
        *self = *self * a;
    }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn mix3(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}
pub fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// 平滑的較大值／較小值：兩個面相接時不留硬邊，像泥。
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = sat(0.5 + 0.5 * (a - b) / k);
    mix(b, a, h) + k * h * (1.0 - h)
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    -smax(-a, -b, k)
}
/// 寫成 0xRRGGBB 的 sRGB 顏色轉成線性光。
pub fn hex(c: u32) -> V3 {
    let f = |v: u32| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    v3(f(c >> 16 & 255), f(c >> 8 & 255), f(c & 255))
}

pub fn hash(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub fn hash2(x: i32, y: i32, seed: u64) -> u64 {
    hash(((x as u32 as u64) | ((y as u32 as u64) << 32)) ^ hash(seed.wrapping_add(0x9e3779b97f4a7c15)))
}
fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// 可重現的亂數：同一個種子燒出同一件。
pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        unit(hash(self.0))
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// 二維梯度雜訊，約 −1..1。
pub fn noise(x: f32, y: f32, seed: u64) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (xi, yi) = (xi as i32, yi as i32);
    let g = |ix: i32, iy: i32, dx: f32, dy: f32| {
        let a = unit(hash2(ix, iy, seed)) * std::f32::consts::TAU;
        a.cos() * dx + a.sin() * dy
    };
    let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
    let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
    let a = mix(g(xi, yi, fx, fy), g(xi + 1, yi, fx - 1.0, fy), u);
    let b = mix(g(xi, yi + 1, fx, fy - 1.0), g(xi + 1, yi + 1, fx - 1.0, fy - 1.0), u);
    mix(a, b, v) * 1.5
}
pub fn fbm(mut x: f32, mut y: f32, oct: u32, seed: u64) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for o in 0..oct {
        s += a * noise(x, y, seed.wrapping_add(o as u64 * 101));
        n += a;
        a *= 0.5;
        let (nx, ny) = (x * 1.62 + y * 1.18, y * 1.62 - x * 1.18);
        x = nx + 7.3;
        y = ny - 3.1;
    }
    s / n
}

/// 細胞雜訊：最近點距離、到兩格交界的距離，以及最近那一格的編號。開片與油滴都靠它。
pub fn cells(x: f32, y: f32, jitter: f32, seed: u64) -> (f32, f32, u64) {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let pt = |cx: i32, cy: i32| {
        let h = hash2(cx, cy, seed);
        let (a, b) = (unit(h), unit(hash(h)));
        (cx as f32 + 0.5 + (a - 0.5) * jitter, cy as f32 + 0.5 + (b - 0.5) * jitter, h)
    };
    let (mut best, mut bp, mut id) = (f32::MAX, (0.0, 0.0), 0);
    for j in -1..=1 {
        for i in -1..=1 {
            let (px, py, h) = pt(xi + i, yi + j);
            let d = (px - x).powi(2) + (py - y).powi(2);
            if d < best {
                (best, bp, id) = (d, (px, py), h);
            }
        }
    }
    let mut edge = f32::MAX;
    for j in -2..=2 {
        for i in -2..=2 {
            let (px, py, h) = pt(xi + i, yi + j);
            if h == id {
                continue;
            }
            let (dx, dy) = (px - bp.0, py - bp.1);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let m = ((bp.0 + px) * 0.5 - x) * dx / l + ((bp.1 + py) * 0.5 - y) * dy / l;
            edge = edge.min(m);
        }
    }
    (best.sqrt(), edge, id)
}

/// 依列分給所有核心。
pub fn par_rows<T: Send>(data: &mut [T], w: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::Mutex::new(data.chunks_mut(w).enumerate());
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| loop {
                let item = next.lock().unwrap().next();
                match item {
                    Some((y, row)) => f(y, row),
                    None => break,
                }
            });
        }
    });
}
