//! 作品的瓷牌、試釉片，以及養著兩尾魚的盤。名字都在專案根目錄的 me.json。
use crate::brush;
use crate::hero;
use crate::image::*;
use crate::math::*;
use crate::slab::*;
use serde_json::Value;

pub const DISH: usize = 340;
pub const PLAQUE: (usize, usize) = (423, 150);
pub const TEST: (usize, usize) = (120, 176);

pub fn load() -> Value {
    serde_json::from_str(&std::fs::read_to_string("me.json").expect("找不到 me.json")).expect("me.json 的格式有誤")
}

/// 釉色表。
pub fn glaze(id: &str, seed: u64) -> impl Fn(f32, f32) -> Glaze + Sync + use<> {
    let base = Glaze { crackle: 0.0, crackle_size: 24.0, ..hero::celadon() };
    let id = id.to_string();
    move |px: f32, py: f32| {
        let n = |k: f32, o: u32, s: u64| fbm(px * k, py * k, o, seed + s);
        match id.as_str() {
            "sky" => Glaze { absorb: v3(0.105, 0.045, 0.040), milk: 0.85, milk_color: hex(0xa6b5ba), crackle: 0.4, ..base.clone() },
            "jun" => {
                let c = mix3(mix3(hex(0x7f97b8), hex(0xa3b6c6), sat(0.5 + n(0.09, 3, 11))), hex(0x7a4f80), smooth(-0.08, 0.26, n(0.022, 4, 10) + 0.05));
                Glaze { absorb: v3(0.10, 0.085, 0.03), milk: 1.15, milk_color: mix3(c, hex(0x7e2a45), smooth(0.16, 0.46, n(0.022, 4, 10) + 0.05)), ..base.clone() }
            }
            "red" => Glaze { absorb: v3(0.20, 1.25, 1.05) * (0.9 + 0.35 * n(0.05, 3, 12)), milk: 0.03, milk_color: hex(0x8e3a34), ..base.clone() },
            "black" => Glaze { absorb: v3(0.62, 0.95, 1.30), milk: 0.012, milk_color: hex(0x30201a), ..base.clone() },
            // 柿釉：鐵多，冷得慢，表面析出一層柿紅。
            "persimmon" => Glaze { absorb: v3(0.05, 0.16, 0.30), milk: 1.3 + 0.5 * n(0.10, 3, 13), milk_color: hex(0xb4562a), ..base.clone() },
            // 鐵鏽花：黑底上浮出一片片鏽紅。
            "rust" => Glaze { absorb: v3(0.10, 0.25, 0.32), milk: 1.5, milk_color: mix3(hex(0x7d3d24), hex(0x2a1c1a), smooth(-0.05, 0.22, n(0.075, 4, 14))), ..base.clone() },
            "blue" => Glaze { absorb: v3(0.62, 0.24, 0.085), milk: 0.30, milk_color: hex(0x9fc0cf), ..base.clone() },
            "yellow" => Glaze { absorb: v3(0.055, 0.155, 0.62), milk: 0.28, milk_color: hex(0xd9b766), ..base.clone() },
            _ => Glaze { crackle: 0.5, ..base.clone() },
        }
    }
}

const INK: u32 = 0x1c1411;

fn round(d: f32, k: f32) -> f32 {
    (1.0 - (1.0 - sat(d / k)).powi(2)).sqrt()
}

/// 白地黑花的盤，從正上方看：口沿兩道弦紋，盤心留白給魚。
pub fn dish(r: f32, light: &Light) -> Canvas {
    let n = (DISH as f32 * r) as usize;
    let c = DISH as f32 * 0.5;
    let sd = 91;
    const RIM: f32 = 152.0;
    let polar = move |x: usize, y: usize| {
        let (px, py) = ((x as f32 + 0.5) / r - c, (y as f32 + 0.5) / r - c + 2.0);
        let a = py.atan2(px);
        (px, py, px.hypot(py) + noise(a.cos() * 1.4, a.sin() * 1.4, sd) * 1.8)
    };
    let inside = Field::from_fn(n, n, |x, y| (RIM - polar(x, y).2) * r);
    let body = Field::from_fn(n, n, |x, y| {
        let (px, py, d) = polar(x, y);
        if d >= RIM {
            return 0.0;
        }
        // 折沿：外圈平，過了轉折往下收成盤心。
        let well = 15.0 * smooth(92.0, 126.0, d) + 3.0 * (d / 100.0).powi(2).min(1.0);
        let spin = noise(d * 0.22, 0.0, sd + 1) * 0.35;
        4.0 + well + 4.0 * round(RIM - d, 4.0) + spin + fbm(px * 0.03, py * 0.03, 3, sd + 2) * 0.5
    });
    let coats = Field::from_fn(n, n, |x, y| (1.2 + 0.5 * smooth(110.0, 60.0, polar(x, y).2)) * round(RIM + 2.0 - polar(x, y).2, 3.0));
    let p = Piece { r, inside, body, coats, flush: Field::new(n, n, 0.0), tension: 2.0, thin: (0.10, 0.42), seed: sd };
    let b = p.bake(light);
    p.shade(
        &b,
        light,
        |_, _| Glaze { absorb: v3(0.012, 0.030, 0.075), milk: 0.05, milk_color: hex(0xe6dcc6), crackle: 0.42, crackle_size: 21.0, crackle_color: v3(0.74, 0.62, 0.46) },
        |px, py| {
            let slip = mix3(hex(0xeae1ce), hex(0xdfd1b8), sat(0.4 + fbm(px * 0.014, py * 0.014, 4, sd + 9)));
            let (x, y) = (px - c, py - c + 2.0);
            let d = x.hypot(y) + noise(px * 0.03, py * 0.03, sd + 7) * 1.4;
            // 弦紋是轉著盤子畫的，粗細不勻，墨也有乾濕。
            let line = |at: f32, k: f32| smooth(0.7, -0.4, (d - at).abs() - k * (1.0 + 0.5 * noise(px * 0.035, py * 0.035, sd + 8)));
            let dry = 0.95 + 0.40 * fbm(px * 0.06, py * 0.06, 4, sd + 10);
            let k = sat(line(139.0, 3.2).max(line(130.0, 0.9)).max(line(101.0, 1.0)) * dry);
            Clay { body: mix3(slip, mix3(hex(0x4a2c1c), hex(INK), smooth(0.3, 0.8, k)), k), iron: hex(0x8a5a3c), flash: hex(0xb06a42) }
        },
        |_, _| V3::ZERO,
    )
}

/// 圖案的刻紋：座標 −1..1，y 向下；回傳到刻線中心的距離。
fn mark(icon: &str, x: f32, y: f32) -> f32 {
    let seg = |ax: f32, ay: f32, bx: f32, by: f32| {
        let (dx, dy, px, py) = (bx - ax, by - ay, x - ax, y - ay);
        let q = sat((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-6));
        (px - dx * q).hypot(py - dy * q)
    };
    let poly = |p: &[(f32, f32)]| p.windows(2).map(|w| seg(w[0].0, w[0].1, w[1].0, w[1].1)).fold(9.0, f32::min);
    let arc = |cx: f32, cy: f32, rad: f32, a0: f32, a1: f32| {
        let n = 16;
        (0..n).map(|i| {
            let a = |i: i32| (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
            seg(cx + rad * a(i).cos(), cy + rad * a(i).sin(), cx + rad * a(i + 1).cos(), cy + rad * a(i + 1).sin())
        }).fold(9.0, f32::min)
    };
    match icon {
        "prompt" => poly(&[(-0.62, -0.42), (-0.16, 0.0), (-0.62, 0.42)]).min((-round_rect(x, y, 0.40, 0.0, 0.18, 0.44, 0.04)).max(0.0)),
        "letter" => poly(&[(-0.72, -0.48), (0.72, -0.48), (0.72, 0.50), (-0.72, 0.50), (-0.72, -0.48), (0.0, 0.10), (0.72, -0.48)]),
        "hourglass" => poly(&[(-0.48, -0.66), (0.48, -0.66), (0.40, -0.34), (0.06, 0.0), (0.40, 0.34), (0.48, 0.66), (-0.48, 0.66), (-0.40, 0.34), (-0.06, 0.0), (-0.40, -0.34), (-0.48, -0.66)]).min(poly(&[(-0.20, 0.54), (0.0, 0.32), (0.20, 0.54)])),
        "router" => poly(&[(-0.74, 0.20), (0.74, 0.20), (0.74, 0.62), (-0.74, 0.62), (-0.74, 0.20)]).min(seg(-0.56, 0.20, -0.56, -0.44)).min(seg(0.56, 0.20, 0.56, -0.44)).min(arc(0.0, -0.02, 0.17, 220.0, 320.0)).min(arc(0.0, -0.02, 0.44, 222.0, 318.0)).min((x + 0.42).hypot(y - 0.41)).min((x + 0.10).hypot(y - 0.41)),
        // 印章：框由這裡刻，中間的「印」字另外寫。
        "seal" => poly(&[(-0.66, -0.66), (0.66, -0.66), (0.66, 0.66), (-0.66, 0.66), (-0.66, -0.66)]),
        "bell" => arc(0.0, -0.12, 0.40, 180.0, 360.0).min(poly(&[(-0.40, -0.12), (-0.44, 0.24), (-0.62, 0.42), (0.62, 0.42), (0.44, 0.24), (0.40, -0.12)])).min(arc(0.0, 0.46, 0.17, 10.0, 170.0)).min(seg(0.0, -0.54, 0.0, -0.66)),
        _ => 9.0,
    }
}

/// 一件作品一塊瓷牌：左邊上釉刻圖案，右邊素胎寫名字。
pub fn plaque(r: f32, light: &Light, work: &Value, k: u64) -> Canvas {
    let s = |f: &str| work[f].as_str().unwrap_or("").to_string();
    let (w, h) = ((PLAQUE.0 as f32 * r) as usize, (PLAQUE.1 as f32 * r) as usize);
    let sd = 300 + k * 17;
    let at = move |x: usize, y: usize| ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
    let (cx, cy) = (PLAQUE.0 as f32 * 0.5, PLAQUE.1 as f32 * 0.5 - 2.0);
    let edge = move |x: f32, y: f32| {
        let wob = noise(x * 0.012, y * 0.012, sd) * 2.4 + fbm(x * 0.05, y * 0.05, 3, sd + 1) * 1.2;
        round_rect(x, y + (x - cx) * 0.012 * ((k % 3) as f32 - 1.0), cx, cy, cx - 11.0, cy - 9.0, 11.0) + wob
    };
    // 上釉的那一格往下淌一點。
    let (gx, gy, gs) = (76.0, cy, 48.0);
    let pane = move |x: f32, y: f32| round_rect(x, y, gx, gy, gs, gs, 9.0) + noise(x * 0.06, y * 0.03, sd + 2) * 1.5;
    let icon = s("icon");
    let mut sign = Field::new(w, h, 0.0);
    if icon == "seal" {
        brush::write(&mut sign, "印", (gx - brush::width("印", 46.0) * 0.5) * r, (gy + 17.0) * r, 46.0 * r);
        sign = sign.blur(0.5 * r);
    }
    let cut = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let d = mark(&icon, (px - gx) / 41.0, (py - gy) / 41.0) * 41.0;
        smooth(5.2, 1.4, d).max(sign.v[y * w + x])
    });
    let inside = Field::from_fn(w, h, |x, y| edge(at(x, y).0, at(x, y).1) * r);
    let body = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let d = edge(px, py);
        if d <= 0.0 {
            return 0.0;
        }
        let q = pane(px, py);
        let sink = 3.4 * smooth(-2.5, 3.0, q);
        let grain = fbm(px * 0.45, py * 0.45, 4, sd + 3) * 0.30 * smooth(3.0, -3.0, q);
        9.0 * round(d, 6.0) + 2.0 * round(d, 22.0) + fbm(px * 0.012, py * 0.02, 3, sd + 4) * 1.2 + grain - sink - cut.v[y * w + x] * 5.6
    });
    let coats = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let q = pane(px, py);
        if q <= 0.0 { 0.0 } else { (1.7 + fbm(px * 0.03, py * 0.03, 3, sd + 5) * 0.5 + 0.7 * smooth(gy, gy + gs, py)) * round(q, 2.6) }
    });
    let flush = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        smooth(12.0 + 9.0 * fbm(px * 0.05, py * 0.05, 3, sd + 6), 0.0, -pane(px, py)) * 0.85 + smooth(6.0, 0.0, edge(px, py)) * 0.25
    });
    let mut ink = Field::new(w, h, 0.0);
    let name = s("name");
    let size = 47.0f32.min(47.0 * 246.0 / brush::width(&name, 47.0));
    brush::write(&mut ink, &name, 148.0 * r, (cy + size * 0.33) * r, size * r);
    let ink = ink.blur(0.16 * r);
    let p = Piece { r, inside, body, coats, flush, tension: 1.7, thin: (0.16, 0.55), seed: sd };
    let b = p.bake(light);
    p.shade(
        &b,
        light,
        glaze(&s("glaze"), sd),
        |px, py| {
            let c = mix3(hex(0xd8cab4), hex(0xc9b89e), sat(0.5 + fbm(px * 0.02, py * 0.02, 3, sd + 7)));
            let k = sat(ink.get(px * r, py * r) * (0.95 + 0.25 * fbm(px * 0.09, py * 0.16, 3, sd + 8)));
            Clay { body: mix3(c, hex(0x2a1a13), k), iron: hex(0x6b4530), flash: hex(0xb8623a) }
        },
        |_, _| V3::ZERO,
    )
}

/// 試釉片：下半截浸釉，上面用鐵料記著是什麼。
pub fn test(r: f32, light: &Light, name: &str, id: &str, k: u64) -> Canvas {
    let (w, h) = ((TEST.0 as f32 * r) as usize, (TEST.1 as f32 * r) as usize);
    let sd = 700 + k * 13;
    let at = move |x: usize, y: usize| ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
    let (cx, cy) = (TEST.0 as f32 * 0.5, TEST.1 as f32 * 0.5);
    let edge = move |x: f32, y: f32| {
        let v = (y - cy) / 78.0;
        round_rect(x, y, cx, cy, 47.0 + 4.0 * v, 76.0, 12.0) + noise(x * 0.03, y * 0.03, sd) * 2.2 + fbm(x * 0.09, y * 0.09, 3, sd + 1) * 1.0
    };
    let hole = move |x: f32, y: f32| (x - cx).hypot(y - HANG) - 6.2;
    let dip = move |x: f32, y: f32| y - 88.0 - noise(x * 0.035, 0.0, sd + 2) * 8.0 - noise(x * 0.13, 0.0, sd + 3) * 2.0;
    let inside = Field::from_fn(w, h, |x, y| edge(at(x, y).0, at(x, y).1).min(hole(at(x, y).0, at(x, y).1)) * r);
    let body = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let d = edge(px, py).min(hole(px, py));
        if d <= 0.0 {
            return 0.0;
        }
        7.0 * round(d, 5.0) + 3.0 * round(edge(px, py), 20.0) + fbm(px * 0.45, py * 0.45, 4, sd + 4) * 0.28 * smooth(4.0, -4.0, dip(px, py))
    });
    let coats = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        let d = dip(px, py);
        if d <= 0.0 { 0.0 } else { mix(1.3, 2.7, sat(d / 75.0)) * (1.0 + 0.9 * smooth(0.0, 2.5, d) * smooth(12.0, 3.0, d)) * round(d, 2.6) }
    });
    let flush = Field::from_fn(w, h, |x, y| {
        let (px, py) = at(x, y);
        smooth(13.0 + 12.0 * fbm(px * 0.05, py * 0.05, 3, sd + 5), 0.0, -dip(px, py)) * 0.9
    });
    let size = 27.0f32.min(27.0 * 72.0 / brush::width(name, 27.0));
    let mut ink = Field::new(w, h, 0.0);
    brush::write(&mut ink, name, (cx - brush::width(name, size) * 0.5) * r, 66.0 * r, size * r);
    let ink = ink.blur(0.14 * r);
    let p = Piece { r, inside, body, coats, flush, tension: 3.0, thin: (0.18, 0.65), seed: sd };
    let b = p.bake(light);
    p.shade(
        &b,
        light,
        glaze(id, sd),
        |px, py| Clay { body: mix3(hex(0xd6c8b2), hex(0x2a1a13), sat(ink.get(px * r, py * r))), iron: hex(0x6b4530), flash: hex(0xb8623a) },
        |_, _| V3::ZERO,
    )
}
/// 試釉片的孔離上緣多遠。
pub const HANG: f32 = 25.0;
