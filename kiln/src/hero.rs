//! 刻名字的那一片火照。
use crate::image::*;
use crate::letter;
use crate::math::*;
use crate::slab::*;

pub const W: usize = 846;
pub const H: usize = 318;

pub fn celadon() -> Glaze {
    Glaze {
        absorb: v3(0.158, 0.068, 0.100),
        milk: 0.30,
        milk_color: hex(0xb9c3b0),
        crackle: 0.55,
        crackle_size: 34.0,
        crackle_color: v3(0.60, 0.50, 0.36),
    }
}
pub fn stoneware() -> Clay {
    Clay { body: hex(0xc4b9a8), iron: hex(0x6b4530), flash: hex(0xb8623a) }
}
pub fn daylight() -> Light {
    Light {
        key_dir: v3(-0.40, 0.52, 0.86),
        key: v3(1.0, 0.965, 0.91) * 9.5,
        key_size: (0.25, 0.34),
        panes: (2, 3),
        sky_top: v3(0.66, 0.69, 0.73) * 0.55,
        sky_side: v3(0.72, 0.74, 0.78) * 0.85,
        fill_dir: v3(0.75, -0.25, 0.55),
        fill: v3(0.92, 0.95, 1.0) * 1.4,
        shadow: 0.66,
        shadow_color: hex(0x1a201c),
        near: None,
        embers: vec![],
    }
}

/// 夜裡：窯火在左下，月光從右上補一點冷色，青釉才不會被火光吃掉。
pub fn firelight() -> Light {
    Light {
        key_dir: v3(-0.72, -0.42, 0.60),
        key: v3(1.0, 0.43, 0.13) * 21.0,
        key_size: (0.40, 0.30),
        panes: (1, 1),
        sky_top: v3(0.13, 0.27, 0.36) * 0.50,
        sky_side: v3(0.08, 0.15, 0.25) * 0.6,
        fill_dir: v3(0.42, 0.60, 0.68),
        fill: v3(0.55, 0.84, 1.0) * 8.4,
        shadow: 0.55,
        shadow_color: hex(0x020304),
        near: Some((40.0, 330.0, 250.0)),
        embers: vec![],
    }
}

pub fn piece(r: f32) -> Piece {
    let (w, h) = ((W as f32 * r) as usize, (H as f32 * r) as usize);
    let seed = 7;
    let (cx, cy) = (W as f32 * 0.5, H as f32 * 0.485);
    let (hw, hh) = (W as f32 * 0.5 - 16.0, H as f32 * 0.5 - 30.0);
    // 刀裁的外形：左窄右寬、四邊都不直、轉角各自不同。
    let edge = move |x: f32, y: f32| {
        let u = (x - cx) / hw;
        let taper = mix(0.86, 1.0, smooth(-1.0, 0.1, u));
        let rad = mix(30.0, 17.0, smooth(-0.6, 0.6, u));
        let tilt = (x - cx) * 0.006;
        let wob = noise(x * 0.0045, y * 0.004, seed + 1) * 5.0 + fbm(x * 0.03, y * 0.03, 3, seed + 2) * 1.5;
        round_rect(x, y - tilt, cx, cy, hw, hh * taper, rad) + wob
    };
    // 穿鉤子的孔。
    let hole = move |x: f32, y: f32| {
        let (dx, dy) = (x - 66.0, y - (cy - 3.0));
        (dx * dx + dy * dy * 1.08).sqrt() - 15.0 - noise(x * 0.08, y * 0.08, seed + 12) * 0.9
    };
    let inside = Field::from_fn(w, h, |x, y| {
        let (px, py) = ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
        edge(px, py).min(hole(px, py)) * r
    });
    let mut cut = Field::new(w, h, 0.0);
    let size = 88.0;
    let span = letter::width_of("nnnmdzz") * size;
    letter::carve(&mut cut, "nnnmdzz", (mix(120.0, W as f32 - 34.0, 0.5) - span * 0.5 - 2.0) * r, (cy + 54.0) * r, size * r, 0.10);
    let cut = cut.blur(0.25 * r);
    // 浸釉的線：斜著進釉桶，留下一道弧。
    let dip = move |x: f32, y: f32| x - 108.0 - (y - cy) * 0.17 - ((y - cy) * 0.012).powi(2) * 9.0 - fbm(x * 0.012, y * 0.017, 2, seed + 14) * 15.0;
    let body = Field::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let (px, py) = ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
        let (de, dh) = (edge(px, py), hole(px, py));
        if de.min(dh) <= 0.0 {
            return 0.0;
        }
        // 碗壁上裁下來的一片，所以整體微微拱起。
        let v = ((py - cy) / hh).clamp(-1.0, 1.0);
        let u = ((px - cx) / hw).clamp(-1.0, 1.0);
        let dome = 17.0 * (1.0 - v.abs().powf(2.3)) + 5.0 * (1.0 - u.abs().powf(6.0));
        let round = |d: f32, k: f32| (1.0 - (1.0 - sat(d / k)).powi(2)).sqrt();
        let wall = 9.0 * round(de, 6.0).min(round(dh, 4.5));
        let throw = noise(px * 0.006, py * 0.10 + px * 0.004, seed + 4) * 0.22;
        let rough = fbm(px * 0.5, py * 0.5, 4, seed + 15) * 0.24 * smooth(8.0, -6.0, dip(px, py));
        wall + dome * round(de, 34.0) + throw + rough + fbm(px * 0.012, py * 0.016, 3, seed + 3) * 0.9 - cut.v[i] * 8.6
    });
    let coats = Field::from_fn(w, h, |x, y| {
        let (px, py) = ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
        let d = dip(px, py);
        if d <= 0.0 {
            return 0.0;
        }
        // 釉到線邊會捲起一道厚邊。
        let roll = 1.0 + 1.1 * smooth(0.0, 3.0, d) * smooth(17.0, 3.0, d);
        // 掛著燒，釉往下淌：離孔越遠積得越厚。
        let run = mix(1.35, 2.75, smooth(110.0, 820.0, px + (py - cy) * 0.5));
        let rim = 1.0 - 0.45 * smooth(9.0, 1.0, edge(px, py)) * (0.6 + 0.6 * noise(px * 0.02, py * 0.02, seed + 17));
        (run + fbm(px * 0.007, py * 0.014, 3, seed + 8) * 0.75) * rim * roll * (1.0 - (1.0 - sat(d / 3.0)).powi(2)).sqrt()
    });
    let flush = Field::from_fn(w, h, |x, y| {
        let (px, py) = ((x as f32 + 0.5) / r, (y as f32 + 0.5) / r);
        let d = -dip(px, py);
        let n = fbm(px * 0.03, py * 0.03, 3, seed + 16);
        smooth(26.0 + n * 26.0, 0.0, d) * 0.95 + smooth(10.0, 0.0, edge(px, py)) * 0.25
    });
    Piece { r, inside, body, coats, flush, tension: 5.6, thin: (0.22, 0.80), seed }
}

/// 同一片、同一份漫射，換幾種光來看。
pub fn render(r: f32, base: &Light, looks: &[Light]) -> Vec<Canvas> {
    let p = piece(r);
    let b = p.bake(base);
    looks.iter().map(|l| p.shade(&b, l, |_, _| celadon(), |_, _| stoneware(), |_, _| V3::ZERO)).collect()
}
