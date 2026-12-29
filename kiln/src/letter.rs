//! 刻字：半刀泥。
//!
//! 刀是一段有寬度的刃，沿著筆畫走；刃的一端吃得深、另一端幾乎不入胎，
//! 所以每一筆的一側是陡壁、另一側是緩坡。釉流進去之後，陡的那一側最厚、顏色最深。
use crate::image::Field;
use crate::math::*;

/// 一筆：三次貝茲曲線的節點，刀刃角度（度）與寬度（字高的比例）。
struct Stroke {
    nib: f32,
    width: f32,
    pts: &'static [(f32, f32)],
}

struct Glyph {
    advance: f32,
    strokes: &'static [Stroke],
}

const NIB: f32 = 38.0;
const W: f32 = 0.205;

// 座標：小寫字高 = 1，基線 y = 0，向上為正。曲線節點依序是 起點、控制點、控制點、終點、控制點……
const N: Glyph = Glyph {
    advance: 0.93,
    strokes: &[
        Stroke { nib: NIB, width: W, pts: &[(-0.13, 0.80), (-0.07, 0.90), (0.0, 1.02), (0.05, 0.97), (0.075, 0.93), (0.05, 0.70), (0.05, 0.50), (0.05, 0.33), (0.05, 0.17), (0.05, 0.0)] },
        Stroke { nib: NIB, width: W, pts: &[(0.05, 0.36), (0.10, 0.62), (0.24, 1.0), (0.43, 1.0), (0.58, 1.0), (0.555, 0.83), (0.555, 0.68), (0.555, 0.48), (0.545, 0.33), (0.545, 0.20), (0.545, 0.0), (0.66, -0.03), (0.80, 0.16)] },
    ],
};
const M: Glyph = Glyph {
    advance: 1.44,
    strokes: &[
        Stroke { nib: NIB, width: W, pts: &[(-0.13, 0.80), (-0.07, 0.90), (0.0, 1.02), (0.05, 0.97), (0.075, 0.93), (0.05, 0.70), (0.05, 0.50), (0.05, 0.33), (0.05, 0.17), (0.05, 0.0)] },
        Stroke { nib: NIB, width: W, pts: &[(0.05, 0.36), (0.10, 0.62), (0.24, 1.0), (0.41, 1.0), (0.56, 1.0), (0.545, 0.83), (0.545, 0.68), (0.545, 0.45), (0.545, 0.22), (0.545, 0.0)] },
        Stroke { nib: NIB, width: W, pts: &[(0.545, 0.36), (0.60, 0.62), (0.74, 1.0), (0.93, 1.0), (1.08, 1.0), (1.055, 0.83), (1.055, 0.68), (1.055, 0.48), (1.045, 0.33), (1.045, 0.20), (1.045, 0.0), (1.16, -0.03), (1.30, 0.16)] },
    ],
};
const D: Glyph = Glyph {
    advance: 1.03,
    strokes: &[
        Stroke { nib: NIB, width: W, pts: &[(0.60, 0.88), (0.50, 1.02), (0.36, 1.02), (0.25, 0.93), (0.06, 0.78), (-0.02, 0.52), (-0.02, 0.30), (-0.02, 0.10), (0.06, -0.01), (0.18, -0.01), (0.36, -0.01), (0.52, 0.24), (0.585, 0.52)] },
        Stroke { nib: NIB, width: W, pts: &[(0.34, 1.62), (0.40, 1.76), (0.55, 1.80), (0.60, 1.68), (0.63, 1.58), (0.595, 1.36), (0.595, 1.12), (0.595, 0.85), (0.585, 0.40), (0.585, 0.20), (0.585, 0.0), (0.70, -0.03), (0.86, 0.17)] },
    ],
};
const Z: Glyph = Glyph {
    advance: 0.90,
    strokes: &[
        Stroke { nib: 34.0, width: 0.19, pts: &[(-0.03, 0.80), (0.02, 1.04), (0.12, 1.00), (0.26, 0.95), (0.40, 0.90), (0.52, 0.90), (0.66, 1.0)] },
        Stroke { nib: 8.0, width: 0.15, pts: &[(0.66, 1.0), (0.46, 0.66), (0.22, 0.34), (-0.02, 0.02)] },
        Stroke { nib: 34.0, width: 0.19, pts: &[(-0.02, 0.02), (0.14, 0.14), (0.24, 0.10), (0.36, 0.045), (0.50, -0.02), (0.66, -0.06), (0.76, 0.20)] },
    ],
};
/// 收筆的 z：最後一刀拖出去。
const Z_END: Glyph = Glyph {
    advance: 0.90,
    strokes: &[
        Stroke { nib: 34.0, width: 0.19, pts: &[(-0.03, 0.80), (0.02, 1.04), (0.12, 1.00), (0.26, 0.95), (0.40, 0.90), (0.52, 0.90), (0.66, 1.0)] },
        Stroke { nib: 8.0, width: 0.15, pts: &[(0.66, 1.0), (0.46, 0.66), (0.22, 0.34), (-0.02, 0.02)] },
        Stroke { nib: 34.0, width: 0.19, pts: &[(-0.02, 0.02), (0.16, 0.15), (0.30, 0.10), (0.44, 0.02), (0.64, -0.10), (0.90, -0.17), (1.14, 0.03), (1.24, 0.12), (1.31, 0.19), (1.40, 0.22)] },
    ],
};

const TWO: Glyph = Glyph {
    advance: 0.84,
    strokes: &[
        Stroke { nib: NIB, width: W, pts: &[(0.02, 0.72), (0.08, 0.96), (0.24, 1.02), (0.36, 1.0), (0.62, 0.96), (0.62, 0.68), (0.42, 0.44), (0.28, 0.27), (0.12, 0.12), (-0.02, 0.02)] },
        Stroke { nib: 34.0, width: 0.19, pts: &[(-0.02, 0.02), (0.14, 0.12), (0.24, 0.08), (0.36, 0.03), (0.50, -0.03), (0.60, -0.03), (0.70, 0.16)] },
    ],
};
const ZERO: Glyph = Glyph {
    advance: 0.90,
    strokes: &[Stroke { nib: NIB, width: W, pts: &[(0.36, 1.0), (0.02, 0.98), (-0.08, 0.0), (0.30, 0.0), (0.70, 0.0), (0.72, 0.98), (0.36, 1.0)] }],
};
const SIX: Glyph = Glyph {
    advance: 0.84,
    strokes: &[Stroke { nib: NIB, width: W, pts: &[(0.62, 1.56), (0.28, 1.36), (0.0, 0.92), (0.0, 0.42), (0.0, 0.12), (0.14, 0.0), (0.30, 0.0), (0.56, 0.0), (0.68, 0.30), (0.60, 0.58), (0.52, 0.86), (0.18, 0.88), (0.05, 0.50)] }],
};

fn glyph(c: char, last: bool) -> &'static Glyph {
    match c {
        'n' => &N,
        'm' => &M,
        'd' => &D,
        'z' if last => &Z_END,
        'z' => &Z,
        '2' => &TWO,
        '0' => &ZERO,
        '6' => &SIX,
        _ => panic!("還沒有刻過這個字：{c}"),
    }
}

pub fn width_of(word: &str) -> f32 {
    word.chars().map(|c| glyph(c, false).advance).sum()
}

/// 把字刻進一張深度圖。`x`、`base` 是左端與基線的位置，`size` 是小寫字高，單位都是格；深度 0..1。
pub fn carve(f: &mut Field, word: &str, x: f32, base: f32, size: f32, slant: f32) {
    let mut pen = x;
    let n = word.chars().count();
    for (i, c) in word.chars().enumerate() {
        let g = glyph(c, i + 1 == n);
        for s in g.strokes {
            stroke(f, s, pen, base, size, slant);
        }
        pen += g.advance * size;
    }
}

fn stroke(f: &mut Field, s: &Stroke, ox: f32, oy: f32, size: f32, slant: f32) {
    let mut line: Vec<(f32, f32)> = vec![];
    for seg in 0..(s.pts.len() - 1) / 3 {
        let p = &s.pts[seg * 3..seg * 3 + 4];
        for i in 0..=48 {
            if i == 0 && seg > 0 {
                continue;
            }
            let t = i as f32 / 48.0;
            let u = 1.0 - t;
            let b = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let (mut a, mut c) = (0.0, 0.0);
            for k in 0..4 {
                a += b[k] * p[k].0;
                c += b[k] * p[k].1;
            }
            line.push((ox + (a + c * slant) * size, oy - c * size));
        }
    }
    let total: f32 = line.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum();
    let ang = s.nib.to_radians();
    let mut run = 0.0;
    let mut prev: Option<((f32, f32), (f32, f32), f32)> = None;
    for (i, p) in line.iter().enumerate() {
        if i > 0 {
            run += ((p.0 - line[i - 1].0).powi(2) + (p.1 - line[i - 1].1).powi(2)).sqrt();
        }
        // 入刀與收刀都輕：刃的寬度與深度一起收。
        let e = run / total;
        let press = smooth(0.0, 0.07, e).mul_add(0.55, 0.45) * mix(1.0, 0.35, smooth(0.86, 1.0, e));
        let half = s.width * size * 0.5 * mix(0.75, 1.0, press);
        let (dx, dy) = (ang.cos() * half, -ang.sin() * half);
        let cur = ((p.0 - dx, p.1 - dy), (p.0 + dx, p.1 + dy), press);
        if let Some(q) = prev {
            quad(f, q, cur);
            capsule(f, line[i - 1], *p, size * 0.030, 0.42 * press);
        }
        prev = Some(cur);
    }
}

/// 刃的剖面：u 由淺的一端到深的一端。
fn blade(u: f32) -> f32 {
    if u < 0.84 { (u / 0.84).powf(0.85) } else { smooth(1.0, 0.84, u) }
}

type Edge = ((f32, f32), (f32, f32), f32);

fn quad(f: &mut Field, a: Edge, b: Edge) {
    // 兩個三角形，各頂點帶著 (u, 壓力)。
    let v = [(a.0, 0.0, a.2), (a.1, 1.0, a.2), (b.1, 1.0, b.2), (b.0, 0.0, b.2)];
    for t in [[0, 1, 2], [0, 2, 3]] {
        let [p, q, r] = t.map(|i| v[i]);
        let area = (q.0 .0 - p.0 .0) * (r.0 .1 - p.0 .1) - (r.0 .0 - p.0 .0) * (q.0 .1 - p.0 .1);
        if area.abs() < 1e-4 {
            continue;
        }
        let xs = [p.0 .0, q.0 .0, r.0 .0];
        let ys = [p.0 .1, q.0 .1, r.0 .1];
        let lo = |v: &[f32; 3]| v.iter().cloned().fold(f32::MAX, f32::min).floor() as i32;
        let hi = |v: &[f32; 3]| v.iter().cloned().fold(f32::MIN, f32::max).ceil() as i32;
        for y in lo(&ys).max(0)..=hi(&ys).min(f.h as i32 - 1) {
            for x in lo(&xs).max(0)..=hi(&xs).min(f.w as i32 - 1) {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = ((cx - p.0 .0) * (r.0 .1 - p.0 .1) - (r.0 .0 - p.0 .0) * (cy - p.0 .1)) / area;
                let w2 = ((q.0 .0 - p.0 .0) * (cy - p.0 .1) - (cx - p.0 .0) * (q.0 .1 - p.0 .1)) / area;
                let w0 = 1.0 - w1 - w2;
                if w0 < -0.02 || w1 < -0.02 || w2 < -0.02 {
                    continue;
                }
                let u = sat(w0 * p.1 + w1 * q.1 + w2 * r.1);
                let d = blade(u) * (w0 * p.2 + w1 * q.2 + w2 * r.2);
                let c = &mut f.v[y as usize * f.w + x as usize];
                *c = c.max(d);
            }
        }
    }
}

/// 刀刃順著走時的細線，仍然有一道淺溝。
fn capsule(f: &mut Field, a: (f32, f32), b: (f32, f32), r: f32, depth: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = (dx * dx + dy * dy).max(1e-6);
    let (x0, x1) = ((a.0.min(b.0) - r).floor() as i32, (a.0.max(b.0) + r).ceil() as i32);
    let (y0, y1) = ((a.1.min(b.1) - r).floor() as i32, (a.1.max(b.1) + r).ceil() as i32);
    for y in y0.max(0)..=y1.min(f.h as i32 - 1) {
        for x in x0.max(0)..=x1.min(f.w as i32 - 1) {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = sat((px * dx + py * dy) / l2);
            let d = ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt();
            let c = &mut f.v[y as usize * f.w + x as usize];
            *c = c.max(depth * smooth(r, 0.0, d));
        }
    }
}
