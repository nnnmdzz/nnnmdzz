//! 把燒好的圖組成頁面上會動的 SVG。
//!
//! README 裡不能放程式，所以動的部分全是事先算好的光：
//! 每一層是同一片瓷在另一個角度的反光，或同一座窯在另一刻的熱氣，用 CSS 輪流淡入淡出。
use crate::image::{layer, Canvas, Layer};
use crate::math::*;
use crate::slab::Light;
use crate::{foot, hero, trials, wall};
use std::fmt::Write;
use std::path::Path;

const DENSITY: f32 = 4.0;
const HALF: usize = 2;
/// 圖檔的密度：每個頁面像素兩格。
const PX: f32 = 2.0;

fn base64(d: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            o.push(if k <= c.len() { T[(v >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
        }
    }
    o
}

fn picture(webp: &[u8], at: [f32; 4], attr: &str) -> String {
    format!("<image {attr} x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" href=\"data:image/webp;base64,{}\"/>\n", at[0], at[1], at[2], at[3], base64(webp))
}
fn place(l: &Layer) -> [f32; 4] {
    l.at.map(|v| v as f32 / PX)
}
fn svg(w: usize, h: usize, title: &str, css: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\"><title>{title}</title>\n<style>{css}\n@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}</style>\n{body}</svg>\n"
    )
}

/// 不動的版本。系統設定「減少動態效果」傳不進 <img> 裡的 SVG，只能由 README 的 <picture> 挑這一張。
fn still(out: &Path, stem: &str, c: &Canvas) {
    c.save_webp(&out.join(format!("{stem}-still.webp")), 84.0);
}

/// 白天：窗光在釉面上慢慢滑過去，再滑回來。
pub fn hero_day(out: &Path) {
    const N: usize = 26;
    let light = hero::daylight();
    let mut looks = vec![Light { key: V3::ZERO, ..light.clone() }];
    for i in 0..N {
        let k = i as f32 / (N - 1) as f32;
        looks.push(Light { key_dir: v3(mix(-0.86, 0.34, k), mix(0.40, 0.60, k), 0.86), ..light.clone() });
    }
    looks.push(light.clone());
    let all: Vec<Canvas> = hero::render(DENSITY, &light, &looks).iter().map(|c| c.down(HALF)).collect();
    still(out, "hero-day", &all[N + 1]);
    let mut css = String::from(".g{opacity:0;visibility:hidden;animation:0s linear infinite alternate}\n");
    let mut body = picture(&all[0].webp(80.0, 90), [0.0, 0.0, hero::W as f32, hero::H as f32], "");
    // 兩端走得慢，像有人拿在手裡轉了一下又停住。
    let when = |i: i32| 100.0 * (1.0 - 2.0 * i as f32 / (N - 1) as f32).clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
    for i in 0..N {
        let l = layer(&all[0], &all[i + 1], [1.0, 0.988, 0.965], 55);
        let (a, b, c) = (when(i as i32 - 1), when(i as i32), when(i as i32 + 1));
        let mut k = String::new();
        if i > 0 {
            write!(k, "0%,{a:.2}%{{opacity:0;visibility:hidden}}").unwrap();
        }
        write!(k, "{b:.2}%{{opacity:1;visibility:visible}}").unwrap();
        if i + 1 < N {
            write!(k, "{c:.2}%,100%{{opacity:0;visibility:hidden}}").unwrap();
        }
        let still = if i == 9 { "opacity:1;visibility:visible;" } else { "" };
        writeln!(css, "@keyframes g{i}{{{k}}}.g{i}{{{still}animation-name:g{i};animation-duration:11s}}").unwrap();
        body += &picture(&l.webp, place(&l), &format!("class=\"g g{i}\""));
    }
    std::fs::write(out.join("hero-day.svg"), svg(hero::W, hero::H, "nnnmdzz", &css, &body)).unwrap();
}

/// 夜裡：火光一明一滅。兩種亮度的同一片瓷疊在一起，用兩條不同步的節奏淡入淡出。
pub fn hero_night(out: &Path) {
    let light = hero::firelight();
    let low = Light { key: light.key * 0.24, ..light.clone() };
    let full = [&low, &light].map(|l| hero::render(DENSITY, l, std::slice::from_ref(l))[0].down(HALF));
    still(out, "hero-night", &full[1]);
    let css = ".a{animation:a 7.3s ease-in-out infinite}.b{animation:b 4.7s ease-in-out infinite}\n\
        @keyframes a{0%,100%{opacity:.92}9%{opacity:.70}14%{opacity:.86}31%{opacity:1}38%{opacity:.62}43%{opacity:.78}60%{opacity:.96}71%{opacity:.52}76%{opacity:.74}88%{opacity:1}}\n\
        @keyframes b{0%,100%{opacity:1}17%{opacity:.82}23%{opacity:.95}49%{opacity:.74}58%{opacity:1}81%{opacity:.86}}";
    let at = [0.0, 0.0, hero::W as f32, hero::H as f32];
    let body = picture(&full[0].webp(78.0, 90), at, "") + "<g class=\"a\"><g class=\"b\">" + &picture(&full[1].webp(78.0, 90), at, "") + "</g></g>";
    std::fs::write(out.join("hero-night.svg"), svg(hero::W, hero::H, "nnnmdzz", css, &body)).unwrap();
}

/// 觀火孔：窯壁不動，孔後面的熱氣一直在流。
pub fn wall(out: &Path, day: bool) {
    const N: usize = 14;
    const LOOP: f32 = 9.0;
    let shell = wall::shell(DENSITY, day).down(HALF);
    let mut css = format!(".f{{opacity:0;animation:0s linear infinite}}.b{{animation:b 3.4s ease-in-out infinite}}@keyframes b{{0%,18%,100%{{opacity:1}}55%,68%{{opacity:.12}}}}\n.f0{{opacity:1}}\n");
    let step = 100.0 / N as f32;
    for i in 1..=N {
        // 後一刻蓋上前一刻；最後一張就是第一張，接起來看不出頭尾。
        let (a, b) = ((i - 1) as f32 * step, i as f32 * step);
        let c = b + step;
        let tail = if i < N { format!("{b:.2}%,{c:.2}%{{opacity:1}}{:.2}%,100%{{opacity:0}}", c + 0.01) } else { "100%{opacity:1}".into() };
        writeln!(css, "@keyframes f{i}{{0%,{a:.2}%{{opacity:0}}{tail}}}.f{i}{{animation-name:f{i};animation-duration:{LOOP}s}}").unwrap();
    }
    let (mut defs, mut frames, mut blocks) = (String::from("<defs>"), String::new(), String::new());
    for i in 0..=N {
        write!(frames, "<g class=\"f f{i}\">").unwrap();
        for h in 0..2 {
            let id = i % N;
            if i < N {
                let (c, at) = wall::window(h, DENSITY, i as f32 / N as f32, 0.0);
                defs += &picture(&c.down(HALF).webp(62.0, 90), at, &format!("id=\"w{h}-{i}\""));
            }
            write!(frames, "<use href=\"#w{h}-{id}\"/>").unwrap();
        }
        frames += "</g>\n";
    }
    for h in 0..2 {
        let [(dark, at), (lit, _)] = [0.0, 1.0].map(|b| wall::window(h, DENSITY, 0.0, b));
        let l = layer(&dark.down(HALF), &lit.down(HALF), [1.0, 0.975, 0.86], 80);
        let p = place(&l);
        blocks += &picture(&l.webp, [p[0] + at[0], p[1] + at[1], p[2], p[3]], "class=\"b\"");
    }
    let mut calm = shell.clone();
    for h in 0..2 {
        let (c, at) = wall::window(h, DENSITY, 0.0, 1.0);
        calm.over(&c.down(HALF), (at[0] * PX) as usize, (at[1] * PX) as usize);
    }
    still(out, if day { "wall-day" } else { "wall-night" }, &calm);
    let body = defs + "</defs>\n" + &frames + &blocks + &picture(&shell.webp(78.0, 92), [0.0, 0.0, wall::W as f32, wall::H as f32], "");
    std::fs::write(out.join(format!("wall-{}.svg", if day { "day" } else { "night" })), svg(wall::W, wall::H, "Tap-Code", &css, &body)).unwrap();
}

pub fn foot(out: &Path, day: bool) {
    let c = foot::render(DENSITY, &if day { hero::daylight() } else { hero::firelight() }).down(HALF);
    c.save_webp(&out.join(format!("foot-{}.webp", if day { "day" } else { "night" })), 82.0);
}

/// 一天一片，每一週切成一張圖，才能各自點開。
pub fn trials(out: &Path, weeks: &[trials::Week], day: bool) {
    let mut light = if day { hero::daylight() } else { hero::firelight() };
    if !day {
        // 夜裡的火燒在今天這一側。
        light.near = Some((weeks.len() as f32 * trials::PITCH - 46.0, 210.0, 300.0));
        light.key_dir = v3(0.62, -0.40, 0.66);
        light.key = v3(1.0, 0.50, 0.20) * 13.0;
        light.fill_dir = v3(-0.40, 0.55, 0.72);
    }
    let [low, high] = [0.66, 0.80].map(|heat| trials::render(weeks, 6.0, &light, heat).down(3));
    let w = (trials::PITCH * PX) as usize;
    let name = if day { "day" } else { "night" };
    for i in 0..weeks.len() - 1 {
        low.crop(i * w, 0, w, low.h).save_webp(&out.join(format!("{i:02}-{name}.webp")), 86.0);
    }
    let i = weeks.len() - 1;
    let at = [0.0, 0.0, trials::PITCH, trials::H as f32];
    let [a, b] = [&low, &high].map(|c| picture(&c.crop(i * w, 0, w, c.h).webp(90.0, 95), at, ""));
    still(out, &format!("today-{name}"), &high.crop(i * w, 0, w, high.h));
    let css = ".h{animation:h 4.2s ease-in-out infinite}@keyframes h{0%,100%{opacity:1}52%{opacity:0}}";
    std::fs::write(out.join(format!("today-{name}.svg")), svg(trials::PITCH as usize, trials::H, "今天", css, &format!("{a}<g class=\"h\">{b}</g>\n"))).unwrap();
}
