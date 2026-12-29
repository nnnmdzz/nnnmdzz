//! 寫 README.md：整頁都是圖，名字寫在圖上，只有作品與盞可以點。
use crate::bowl::{Kind, CHOICES};
use crate::{me, shelf};
use std::fmt::Write;

const ME: &str = "nnnmdzz";
const SHOWN: usize = 12;

/// 深淺兩張圖，跟著 GitHub 的外觀換。
fn duo(stem: &str, width: &str, alt: &str) -> String {
    format!("<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{stem}-night.webp\"><img src=\"{stem}-day.webp\" width=\"{width}\" align=\"top\" alt=\"{alt}\"></picture>")
}

/// 會動的圖：系統設定減少動態效果時換成靜止的那一張。
///
/// 前兩個條件的冒號後面刻意不留空格：使用者把 GitHub 固定在深色或淺色時，
/// GitHub 會改寫「prefers-color-scheme: dark」這個寫法的條件，不留空格的不會被改到。
fn moving(stem: &str, width: &str, alt: &str) -> String {
    format!(
        "<picture><source media=\"(prefers-reduced-motion:reduce) and (prefers-color-scheme:dark)\" srcset=\"{stem}-night-still.webp\"><source media=\"(prefers-reduced-motion:reduce)\" srcset=\"{stem}-day-still.webp\"><source media=\"(prefers-color-scheme: dark)\" srcset=\"{stem}-night.svg\"><img src=\"{stem}-day.svg\" width=\"{width}\" align=\"top\" alt=\"{alt}\"></picture>"
    )
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn write() {
    let me = me::load();
    let list = |k: &str| me[k].as_array().cloned().unwrap_or_default();
    let text = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or("").to_string();
    let mut o = String::from("<!-- 這一頁由 kiln/ 寫出：名字改 me.json，版面改 kiln/src/readme.rs，不要直接改這裡。 -->\n");
    let mut row = |s: String| writeln!(o, "\n<p align=\"center\">{s}</p>").unwrap();

    row(moving("art/hero", "100%", ME));
    row(moving("art/year", "100%", "过去一年的贡献，一天一片，今天那片刚从窑里钩出来"));
    row(moving("art/wall", "100%", "一只瓷猫蹲在窑口看火"));
    row(list("works").iter().enumerate().map(|(i, w)| format!("<a href=\"{}\">{}</a>", text(w, "link"), duo(&format!("art/work-{i}"), "50%", &text(w, "name")))).collect());
    row(moving("art/board", "100%", &list("glazes").iter().map(|g| text(g, "name")).collect::<Vec<_>>().join("、")));

    let link = |k: Kind| format!("https://github.com/{ME}/{ME}/issues/new?title={}&body={}", encode(&shelf::title(k)), encode("直接点击“Create”即可，标题请不要修改。"));
    row(CHOICES.iter().map(|(k, id)| format!("<a href=\"{}\" title=\"{}\">{}</a>", link(*k), k.name(), duo(&format!("art/{id}"), "33%", &format!("{}盏", k.name())))).collect());
    row("选一种釉，留一只盏。".into());

    let all = shelf::pieces();
    if !all.is_empty() {
        row(all
            .iter()
            .take(SHOWN)
            .map(|p| {
                let who = text(p, "login");
                format!("<a href=\"https://github.com/{who}\" title=\"{who}\">{}</a>", duo(&format!("shelf/{:04}", p["number"].as_u64().unwrap_or(0)), "16%", &format!("{who} 留的盏")))
            })
            .collect());
    }
    row(format!("{}{}", moving("art/dish", "42%", "盘中两尾鱼"), duo("art/foot", "42%", "盘的底足，刻着 nnnmdzz 2026")));
    std::fs::write("README.md", o).unwrap();
}
