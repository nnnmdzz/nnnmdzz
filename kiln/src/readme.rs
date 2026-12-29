//! 寫 README.md。文字放在這裡，數字從資料來。
use crate::bowl::CHOICES;
use crate::note;
use crate::shelf;
use crate::trials::Week;
use std::fmt::Write;

const ME: &str = "nnnmdzz";
const TAP: &str = "https://github.com/tapaixx/tapcode";
const SHOWN: usize = 12;

/// 深淺兩張圖，跟著 GitHub 的外觀換。
fn duo(stem: &str, ext: &str, width: &str, alt: &str) -> String {
    format!(
        "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{stem}-night.{ext}\"><img src=\"{stem}-day.{ext}\" width=\"{width}\" align=\"top\" alt=\"{alt}\"></picture>"
    )
}

fn comma(n: u64) -> String {
    if n < 1000 { n.to_string() } else { format!("{},{:03}", comma(n / 1000), n % 1000) }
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

/// 某一天之後第 n 天（公曆）。
fn after(date: &str, n: i64) -> (i64, i64, i64) {
    let p: Vec<i64> = date.split('-').map(|x| x.parse().unwrap()).collect();
    let (y, m) = if p[1] <= 2 { (p[0] - 1, p[1] + 9) } else { (p[0], p[1] - 3) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + p[2] - 1 + n;
    let era = days / 146097;
    let e = days - era * 146097;
    let yoe = (e - e / 1460 + e / 36524 - e / 146096) / 365;
    let doy = e - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

fn column(i: usize, last: bool, w: &Week, width: &str) -> String {
    let (a, b) = (after(&w.start, 0), after(&w.start, w.days.len() as i64 - 1));
    let sum: u32 = w.days.iter().sum();
    let span = format!("{}月{}日－{}月{}日", a.1, a.2, b.1, b.2);
    let what = if sum == 0 { "素胎".into() } else { format!("{sum} 次") };
    let iso = |d: (i64, i64, i64)| format!("{}-{:02}-{:02}", d.0, d.1, d.2);
    let img = if last { moving("trials/today", width, &format!("{span}，{what}，今天那片還是紅的")) } else { duo(&format!("trials/{i:02}"), "webp", width, &format!("{span}，{what}")) };
    format!("<a href=\"https://github.com/{ME}?tab=overview&from={}&to={}\" title=\"{span} · {what}\">{img}</a>", iso(a), iso(b))
}

/// 摘要取整句，不從中間切斷。
fn clip(s: &str, most: usize) -> String {
    let mut o = String::new();
    for part in s.split_inclusive(['。', '？', '！']) {
        if !o.is_empty() && o.chars().count() + part.chars().count() > most {
            break;
        }
        o += part;
    }
    o
}

fn notes(o: &mut String) {
    const SHOWN: usize = 6;
    let all = note::all();
    for n in all.iter().take(SHOWN) {
        let link = format!("https://github.com/{ME}/{ME}/blob/main/notes/{}.md", n.slug);
        let d: Vec<&str> = n.date.split('-').collect();
        let day = format!("{} 年 {} 月 {} 日", d[0], d[1].trim_start_matches('0'), d[2].trim_start_matches('0'));
        // 圖靠左浮動，文字排在右邊；手機上也不會換行到圖下面。
        let img = duo(&n.stem(), "webp", "104", &format!("〈{}〉的火照", n.title)).replace("align=\"top\"", "align=\"left\"");
        writeln!(
            o,
            "<a href=\"{link}\" title=\"{}\">{img}</a>\n<p><b><a href=\"{link}\">{}</a></b><br>\n<sub>{day} · {} 字</sub><br>\n{}</p>\n<br clear=\"left\">\n",
            n.title,
            n.title,
            n.words,
            clip(&n.lead, 60)
        )
        .unwrap();
    }
    if all.len() > SHOWN {
        writeln!(o, "[其餘 {} 篇 →](notes)\n", all.len() - SHOWN).unwrap();
    }
}

pub fn write() {
    let (total, weeks) = crate::weeks();
    let days: usize = weeks.iter().map(|w| w.days.len()).sum();
    let glazed: usize = weeks.iter().flat_map(|w| &w.days).filter(|d| **d > 0).count();
    let mut o = String::new();
    writeln!(o, "<!-- 這一頁由 kiln/ 寫出，請改 kiln/src/readme.rs，不要直接改這裡。 -->\n").unwrap();
    writeln!(o, "<p align=\"center\">{}</p>\n", moving("art/hero", "100%", "nnnmdzz，刻在一片青瓷火照上")).unwrap();
    writeln!(o, "<p align=\"center\">\n窯門一封上，裡面的事就看不見了，<br>\n只好隔一陣子，鉤一片出來看。<br>\n這裡放的，都是鉤出來的那些片。<br>\n<sub>Shards hooked from a burning kiln: words written, days spent, and what is still in the fire.</sub>\n</p>\n").unwrap();

    writeln!(o, "<br>\n\n### 窯記\n").unwrap();
    notes(&mut o);

    writeln!(o, "<br>\n\n### 一天一片\n").unwrap();
    let width = format!("{:.2}%", (10000 / weeks.len()) as f32 / 100.0);
    let n = weeks.len();
    writeln!(o, "<p align=\"center\">{}</p>\n", weeks.iter().enumerate().map(|(i, w)| column(i, i + 1 == n, w, &width)).collect::<String>()).unwrap();
    writeln!(o, "{days} 天，{days} 片。沒有動手的日子是素胎；做得越多，釉上得越厚。上了釉的有 {glazed} 片，一共 {} 次。<br>\n最右邊那一片還紅著，是今天。點任何一欄，翻到那一週。<br>\n<sub>One shard per day: bare clay when idle, thicker glaze when busy. The one still glowing is today.</sub>\n", comma(total)).unwrap();

    writeln!(o, "<br>\n\n### 此刻\n").unwrap();
    writeln!(o, "<p align=\"center\"><a href=\"{TAP}\" title=\"隔著觀火孔看一眼\">{}</a></p>\n", moving("art/wall", "76%", "窯壁上兩個觀火孔，一橫一直，裡面是同一窯火與同一個游標")).unwrap();
    writeln!(o, "<p align=\"center\">\n近來的火，都花在 <a href=\"{TAP}\">Tap-Code</a> 上。<br>\n電腦前點著，出了門從手機接著看。<br>\n人可以離開，火不必熄。<br>\n<sub>Now: what the fire is being spent on these days.</sub>\n</p>\n").unwrap();

    writeln!(o, "<br>\n\n### 留一只盞\n").unwrap();
    writeln!(o, "來過的人，可以留一只盞。**選一種釉，窯會替你燒一只新的**，擺上架子；想說的話，寫在裡面就好。\n").unwrap();
    let ask = "（想說的話寫在這裡，會跟著這只盞留下來。什麼都不寫也可以，直接按「Create」就點火。標題請不要改。）";
    let link = |k: usize| format!("https://github.com/{ME}/{ME}/issues/new?title={}&body={}", encode(&shelf::title(CHOICES[k].0)), encode(ask));
    let cups: String = (0..6)
        .map(|k| {
            let (kind, id) = CHOICES[k];
            let br = if k == 2 { "<br>" } else { "" };
            format!("<a href=\"{}\" title=\"{}，選它入窯\">{}</a>{br}", link(k), kind.name(), duo(&format!("art/{id}"), "webp", "33%", &format!("{}釉的盞", kind.name())))
        })
        .collect();
    writeln!(o, "<p align=\"center\">{cups}</p>\n").unwrap();
    let name = |k: usize| format!("[{}]({})", CHOICES[k].0.name(), link(k));
    writeln!(o, "上排由左起：{}、{}、{}。下排：{}、{}、{}。\n", name(0), name(1), name(2), name(3), name(4), name(5)).unwrap();
    writeln!(o, "選得了釉色，選不了它長成什麼樣子：高矮、厚薄、紫斑落在哪裡，都由你的帳號與這一次的編號決定，不會有第二只。另有一種**曜變**，選不到，只能碰上。<br>\n<sub>The guestbook. Pick a glaze, leave a word if you like, press “Create”, and a bowl is fired for you alone.</sub>\n").unwrap();

    let all = shelf::pieces();
    if all.is_empty() {
        writeln!(o, "架子還空著，第一只等你來留。\n").unwrap();
    } else {
        let s = |p: &serde_json::Value, k: &str| p[k].as_str().unwrap_or("").to_string();
        let row: String = all
            .iter()
            .take(SHOWN)
            .map(|p| {
                let num = p["number"].as_u64().unwrap_or(0);
                let t = format!("{} · {} · {}", s(p, "name"), s(p, "login"), s(p, "date"));
                format!("<a href=\"https://github.com/{ME}/{ME}/issues/{num}\" title=\"{t}\">{}</a>", duo(&format!("shelf/{num:04}"), "webp", "24%", &t))
            })
            .collect();
        writeln!(o, "#### 架子\n\n<p>{row}</p>\n").unwrap();
        let who: Vec<String> = all.iter().take(SHOWN).map(|p| format!("[{}](https://github.com/{}) 的{}", s(p, "login"), s(p, "login"), s(p, "name"))).collect();
        let rare = all.iter().filter(|p| p["kind"] == "yohen").count();
        writeln!(o, "由新到舊：{}。<br>\n<sub>一共留下 {} 只，碰上曜變 {} 次。</sub>\n", who.join("、"), all.len(), rare).unwrap();
    }

    writeln!(o, "<br>\n\n<details>\n<summary>翻過來看底足</summary>\n<br>\n").unwrap();
    writeln!(o, "<p align=\"center\">{}</p>\n", duo("art/foot", "webp", "340", "盞的底足，露胎處刻著 nnnmdzz 2026")).unwrap();
    writeln!(o, "<p align=\"center\">圈足不上釉，做的人把名字留在這裡。</p>\n\n</details>").unwrap();
    std::fs::write("README.md", o).unwrap();
}
