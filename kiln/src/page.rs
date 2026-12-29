//! 把燒好的圖組成頁面上會動的 SVG。
//!
//! README 裡不能放程式，所以動的部分全是事先算好的光：
//! 每一層是同一片瓷在另一個角度的反光，或同一座窯在另一刻的熱氣，用 CSS 輪流淡入淡出。
use crate::image::{layer, Canvas, Layer};
use crate::math::*;
use crate::slab::Light;
use crate::{cat, foot, hero, me, trials, wall};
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
    let (cat_css, cats, first) = watcher(day);
    calm = {
        let mut c = first;
        let mut full = Canvas::new(calm.w, calm.h);
        for y in 0..c.h.min(full.h - (CAT.1 * PX) as usize) {
            let at = (y + (CAT.1 * PX) as usize) * full.w + (CAT.0 * PX) as usize;
            let n = c.w.min(full.w - (CAT.0 * PX) as usize);
            full.px[at..at + n].copy_from_slice(&c.px[y * c.w..y * c.w + n]);
        }
        c = full;
        c.over(&calm, 0, 0);
        c
    };
    still(out, if day { "wall-day" } else { "wall-night" }, &calm);
    css += &cat_css;
    let body = defs + "</defs>\n" + &frames + &blocks + &picture(&shell.webp(78.0, 92), [0.0, 0.0, wall::W as f32, wall::H as f32], "") + &cats;
    std::fs::write(out.join(format!("wall-{}.svg", if day { "day" } else { "night" })), svg(wall::W, wall::H, "Tap-Code", &css, &body)).unwrap();
}

pub fn foot(out: &Path, day: bool) {
    let c = foot::render(DENSITY, &if day { hero::daylight() } else { hero::firelight() }).down(HALF);
    c.save_webp(&out.join(format!("foot-{}.webp", if day { "day" } else { "night" })), 82.0);
}

/// 貓在頁面上的位置：左上角與邊長。
const CAT: (f32, f32, f32) = (604.0, 150.0, 240.0);

/// 一張一張翻的動畫：`seq` 是每一格要亮哪一張。
fn flip(css: &mut String, name: &str, count: usize, seq: &[usize], secs: f32) {
    writeln!(css, ".{name}{{visibility:hidden;animation:0s step-end infinite}}").unwrap();
    for f in 0..count {
        let mut k = String::new();
        let mut on = false;
        for (i, s) in seq.iter().enumerate() {
            if (*s == f) != on || i == 0 {
                on = *s == f;
                write!(k, "{:.2}%{{visibility:{}}}", 100.0 * i as f32 / seq.len() as f32, if on { "visible" } else { "hidden" }).unwrap();
            }
        }
        let still = if f == 0 { "visibility:visible;" } else { "" };
        writeln!(css, "@keyframes {name}{f}{{{k}}}.{name}{f}{{{still}animation-name:{name}{f};animation-duration:{secs}s}}").unwrap();
    }
}

/// 守窯的貓：尾巴掃過去、掃回來，停一會兒，耳朵抖兩下。
fn watcher(day: bool) -> (String, String, Canvas) {
    const N: usize = 18;
    let px = (CAT.2 * PX) as usize;
    let ease = |i: usize| -(std::f32::consts::PI * i as f32 / (N - 1) as f32).cos();
    let mut poses: Vec<(f32, f32)> = (0..N).map(|i| (ease(i), 0.0)).collect();
    poses.extend([(-1.0, 0.5), (-1.0, 1.0)]);
    let shots: Vec<Canvas> = poses.iter().map(|(s, e)| cat::shot(&cat::Cat::sit(*s, *e), px, px, 49, day)).collect();
    let mut seq: Vec<usize> = vec![];
    seq.extend(0..N);
    seq.extend((0..N).rev());
    seq.extend([0; 16]);
    seq.extend([N, N + 1, N + 1, N, 0, 0, N, N + 1, N, 0]);
    seq.extend([0; 12]);
    seq.extend(0..N);
    seq.extend([N - 1; 5]);
    seq.extend((0..N).rev());
    seq.extend([0; 22]);
    let mut css = String::new();
    flip(&mut css, "c", poses.len(), &seq, seq.len() as f32 / 15.0);
    let at = [CAT.0, CAT.1, CAT.2, CAT.2];
    let body = shots.iter().enumerate().map(|(i, c)| picture(&c.webp(72.0, 85), at, &format!("class=\"c c{i}\""))).collect();
    (css, body, shots[0].clone())
}

/// 一天一片。鐵鉤伸進來，把今天那一片鉤出來看一眼，再放回去。
pub fn year(out: &Path, weeks: &[trials::Week], day: bool) {
    let name = if day { "day" } else { "night" };
    let mut light = if day { hero::daylight() } else { hero::firelight() };
    if !day {
        // 夜裡的火燒在今天這一側。
        light.near = Some((trials::W as f32 - 40.0, 210.0, 300.0));
        light.key_dir = v3(0.62, -0.40, 0.66);
        light.key = v3(1.0, 0.50, 0.20) * 13.0;
        light.fill_dir = v3(-0.40, 0.55, 0.72);
    }
    let [gone, low, high] = [None, Some(0.64), Some(0.82)].map(|heat| trials::render(weeks, 6.0, &light, heat).down(3));
    still(out, &format!("year-{name}"), &high);
    let (x, y) = trials::today(weeks);
    let (tw, th) = (trials::PITCH - 1.0, trials::ROW - 1.0);
    let at = [x - tw * 0.5, y - th * 0.5, tw, th];
    let cut = |c: &Canvas| c.crop((at[0] * PX) as usize, (at[1] * PX) as usize, (tw * PX) as usize, (th * PX) as usize).webp(92.0, 95);
    // 鉤子：一根長鐵條，前端彎起來穿過孔。
    let (hx, hy) = (x, y - 4.7);
    let (iron, shine) = if day { ("#2b2320", "#8d7f74") } else { ("#3a302b", "#c98a5a") };
    let rod = format!("M{:.1} {:.1}q-4.6 -.4 -4.6 -4.4q0 -3.6 4.4 -3.6L{} {:.1}", hx + 2.0, hy + 1.0, trials::W + 90, hy - 15.0);
    let css = ".k,.t,.g,.h{animation:0s ease-in-out infinite;animation-duration:11s}\n\
        .k{animation-name:k}@keyframes k{0%,8%,92%,100%{transform:translate(74px,-7px)}20%{transform:translate(3px,-5px)}25%,28%{transform:none}38%,68%{transform:translate(27px,-3px)}78%,81%{transform:none}85%{transform:translate(3px,-5px)}}\n\
        .t{animation-name:t;transform-box:fill-box;transform-origin:50% 25%}@keyframes t{0%,28%,78%,100%{transform:none}38%{transform:translate(27px,-3px) rotate(9deg)}44%{transform:translate(27px,-3px) rotate(-6deg)}50%{transform:translate(27px,-3px) rotate(4deg)}57%{transform:translate(27px,-3px) rotate(-2deg)}64%,68%{transform:translate(27px,-3px)}}\n\
        .h{animation-name:h}@keyframes h{0%,26%,84%,100%{opacity:.35}38%,66%{opacity:1}}.g{animation-name:g}@keyframes g{0%,26%,84%,100%{opacity:.30}38%,66%{opacity:.75}}";
    let body = format!(
        "<defs><radialGradient id=\"r\"><stop offset=\"0\" stop-color=\"#ff8a3c\" stop-opacity=\".62\"/><stop offset=\".45\" stop-color=\"#ff6a1e\" stop-opacity=\".20\"/><stop offset=\"1\" stop-color=\"#ff6a1e\" stop-opacity=\"0\"/></radialGradient></defs>\n{}<g class=\"t\"><rect x=\"{}\" y=\"{}\" width=\"{tw}\" height=\"{th}\" fill=\"none\"/><g class=\"g\"><circle cx=\"{x}\" cy=\"{y}\" r=\"21\" fill=\"url(#r)\"/></g>{}<g class=\"h\">{}</g></g>\n<g class=\"k\"><path d=\"{rod}\" fill=\"none\" stroke=\"{iron}\" stroke-width=\"2.3\" stroke-linecap=\"round\"/><path d=\"{rod}\" fill=\"none\" stroke=\"{shine}\" stroke-width=\".7\" stroke-linecap=\"round\" transform=\"translate(-.2 -.6)\"/></g>\n",
        picture(&gone.webp(84.0, 92), [0.0, 0.0, trials::W as f32, trials::H as f32], ""),
        at[0],
        at[1],
        picture(&cut(&low), at, ""),
        picture(&cut(&high), at, "")
    );
    std::fs::write(out.join(format!("year-{name}.svg")), svg(trials::W, trials::H, "一天一片", css, &body)).unwrap();
}

/// 一尾從上往下看的墨鯉：身體分四節，一節帶一節地擺。
fn koi(id: &str) -> String {
    format!(
        "<g id=\"{id}\"><path d=\"M14 -8C24 -16 27 -28 20 -35C12 -28 6 -18 7 -8ZM14 8C24 16 27 28 20 35C12 28 6 18 7 8Z\" opacity=\".62\"/>\
<path d=\"M46 0C45 -8 33 -14.5 14 -15C0 -15.4 -12 -12.6 -20 -9.6L-20 9.6C-12 12.6 0 15.4 14 15C33 14.5 45 8 46 0Z\"/>\
<g class=\"s1\"><path d=\"M-14 -12C-28 -10 -40 -7 -50 -4.6L-50 4.6C-40 7 -28 10 -14 12Z\"/><path d=\"M-24 -8C-30 -15 -38 -18 -43 -17C-41 -11 -36 -7 -31 -6ZM-24 8C-30 15 -38 18 -43 17C-41 11 -36 7 -31 6Z\" opacity=\".62\"/>\
<g class=\"s2\"><path d=\"M-46 -5.4C-56 -4 -64 -3 -70 -2.6L-70 2.6C-64 3 -56 4 -46 5.4Z\"/>\
<g class=\"s3\"><path d=\"M-66 0C-78 -4 -92 -15 -108 -18C-102 -9 -97 -4 -90 0C-97 4 -102 9 -108 18C-92 15 -78 4 -66 0Z\" opacity=\".78\"/></g></g></g>\
<g fill=\"none\" stroke=\"#e4d9c2\" stroke-width=\"1.5\" stroke-linecap=\"round\"><path d=\"M27 -11.4C22 -5 22 5 27 11.4M14 -10Q9 -5 14 0Q9 5 14 10M3 -10.5Q-2 -5.2 3 0Q-2 5.2 3 10.5M-8 -9Q-13 -4.5 -8 0Q-13 4.5 -8 9\"/></g><circle cx=\"37\" cy=\"-5.6\" r=\"1.7\" fill=\"#e4d9c2\"/><circle cx=\"37\" cy=\"5.6\" r=\"1.7\" fill=\"#e4d9c2\"/></g>"
    )
}

/// 盤裡養著兩尾魚，繞著同一個圈，一大一小；水面偶爾盪開一圈。
pub fn dish(out: &Path, day: bool) {
    let name = if day { "day" } else { "night" };
    let light = if day { hero::daylight() } else { hero::firelight() };
    let c = me::dish(DENSITY, &light).down(HALF);
    still(out, &format!("dish-{name}"), &c);
    let path = "M246 166C248 214 214 244 172 244C126 244 94 212 94 168C94 122 126 90 170 90C214 90 244 122 246 166Z";
    let swim = |begin: f32, k: f32| format!("<g><animateMotion dur=\"17s\" begin=\"{begin}s\" repeatCount=\"indefinite\" rotate=\"auto\" path=\"{path}\"/><use href=\"#f\" transform=\"scale({k})\"/></g>");
    let ink = if day { "#241a15" } else { "#1d1511" };
    let css = ".s1,.s2,.s3{animation:s 1.7s ease-in-out infinite}.s1{transform-origin:-14px 0;--a:7deg}.s2{transform-origin:-48px 0;--a:11deg;animation-delay:-1.45s}.s3{transform-origin:-67px 0;--a:20deg;animation-delay:-1.2s}\n\
        @keyframes s{0%,100%{transform:rotate(calc(var(--a) * -1))}50%{transform:rotate(var(--a))}}\n\
        .o{fill:none;transform-box:fill-box;transform-origin:center;opacity:0;animation:o 8s ease-out infinite}.p{animation-delay:.8s}.q{animation-delay:4.6s}@keyframes o{0%{transform:scale(.1);opacity:0}6%{opacity:.45}45%,100%{transform:scale(1);opacity:0}}";
    let rings = [("o", 172.0, 168.0, 34.0), ("o p", 172.0, 168.0, 22.0), ("o q", 204.0, 120.0, 20.0)].iter().map(|(c, x, y, r)| format!("<circle class=\"{c}\" cx=\"{x}\" cy=\"{y}\" r=\"{r}\" stroke=\"{ink}\" stroke-width=\"1.2\"/>")).collect::<String>();
    let size = me::DISH as f32;
    let body = format!("<defs>{}</defs>\n{}{rings}<g fill=\"{ink}\" opacity=\".9\">{}{}</g>\n", koi("f"), picture(&c.webp(82.0, 92), [0.0, 0.0, size, size], ""), swim(-2.0, 0.74), swim(-10.6, 0.50));
    std::fs::write(out.join(format!("dish-{name}.svg")), svg(me::DISH, me::DISH, "盘中两尾鱼", css, &body)).unwrap();
}

/// 做過的幾件，一件一塊瓷牌。
pub fn works(out: &Path, day: bool) {
    let light = if day { hero::daylight() } else { Light { near: Some((-20.0, 200.0, 330.0)), key: hero::firelight().key * 0.72, ..hero::firelight() } };
    for (i, w) in me::load()["works"].as_array().expect("me.json 缺少 works").iter().enumerate() {
        me::plaque(DENSITY, &light, w, i as u64).down(HALF).save_webp(&out.join(format!("work-{i}-{}.webp", if day { "day" } else { "night" })), 84.0);
    }
}

/// 試釉：一種語言一片，掛在釘子上，風一吹就晃。
pub fn board(out: &Path, day: bool) {
    let name = if day { "day" } else { "night" };
    let light = if day { hero::daylight() } else { Light { near: Some((-20.0, 200.0, 260.0)), key: hero::firelight().key * 0.66, ..hero::firelight() } };
    let me = me::load();
    let list = me["glazes"].as_array().expect("me.json 缺少 glazes");
    let step = 846.0 / list.len() as f32;
    let (tw, th) = (me::TEST.0 as f32, me::TEST.1 as f32);
    let mut css = String::from(".w{animation:0s ease-in-out infinite alternate}");
    let (mut body, mut nails) = (String::new(), String::new());
    let mut calm = Canvas::new((846.0 * PX) as usize, ((th + 10.0) * PX) as usize);
    let iron = if day { ("#2b2320", "#a3958a") } else { ("#40342d", "#d79a68") };
    for (i, g) in list.iter().enumerate() {
        let c = me::test(DENSITY, &light, g["name"].as_str().unwrap_or(""), g["glaze"].as_str().unwrap_or(""), i as u64).down(HALF);
        let x = ((i as f32 + 0.5) * step - tw * 0.5).round();
        calm.over(&c, (x.max(0.0) * PX) as usize, 0);
        let (cx, cy) = (x + tw * 0.5, me::HANG);
        // 每一片的長短與重心不同，擺動的快慢也不同。
        let a = 1.5 + 1.1 * ((i * 5 % 7) as f32 / 6.0);
        writeln!(css, "@keyframes w{i}{{from{{transform:rotate(-{a:.2}deg)}}to{{transform:rotate({a:.2}deg)}}}}.w{i}{{transform-origin:{cx}px {cy}px;animation-name:w{i};animation-duration:{:.2}s;animation-delay:-{:.2}s}}", 1.9 + 0.13 * (i * 3 % 5) as f32, 0.7 * i as f32).unwrap();
        body += &picture(&c.webp(84.0, 90), [x, 0.0, tw, th], &format!("class=\"w w{i}\""));
        write!(nails, "<circle cx=\"{cx}\" cy=\"{}\" r=\"4.4\" fill=\"{}\"/><circle cx=\"{}\" cy=\"{}\" r=\"1.3\" fill=\"{}\" opacity=\".85\"/>", cy - 3.0, iron.0, cx - 1.3, cy - 4.5, iron.1).unwrap();
    }
    still(out, &format!("board-{name}"), &calm);
    std::fs::write(out.join(format!("board-{name}.svg")), svg(846, th as usize + 10, "试釉", &css, &(body + &nails + "\n"))).unwrap();
}
