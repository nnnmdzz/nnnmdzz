//! 窯：這一頁所有的圖都從這裡出來。
//!
//! kiln page [哪一件]…     燒整頁的圖；me 是照 me.json 寫名字的那幾件
//! kiln year               依 data/contributions.json 燒一天一片的火照（每天）
//! kiln fire <issue 標題> <帳號> <編號> <日期>   替訪客燒一只盞
//! kiln readme             依現有的資料重寫 README.md
//!
//! 一律在專案根目錄執行。
mod bowl;
mod brush;
mod cat;
mod foot;
mod hero;
mod image;
mod letter;
mod math;
mod me;
mod page;
mod readme;
mod shelf;
mod slab;
mod studio;
mod trials;
mod wall;

use std::path::Path;

pub fn weeks() -> Vec<trials::Week> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("data/contributions.json").unwrap()).unwrap();
    let w = v["weeks"].as_array().unwrap().iter();
    let w = w.map(|w| trials::Week {
        start: w["start"].as_str().unwrap().into(),
        days: w["days"].as_array().unwrap().iter().map(|d| d.as_u64().unwrap() as u32).collect(),
    });
    w.collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let t = std::time::Instant::now();
    let art = Path::new("art");
    std::fs::create_dir_all(art).unwrap();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["page", ref parts @ ..] => {
            let has = |a: &str| parts.is_empty() || parts.contains(&a);
            if has("hero") {
                page::hero_day(art);
                page::hero_night(art);
            }
            for day in [true, false] {
                if has("me") {
                    page::works(art, day);
                    page::board(art, day);
                }
                if has("foot") {
                    page::dish(art, day);
                    page::foot(art, day);
                }
                if has(if day { "wall-day" } else { "wall-night" }) {
                    page::wall(art, day);
                }
            }
            if has("bowls") {
                shelf::samples(art);
            }
        }
        ["year"] => {
            let w = weeks();
            for day in [true, false] {
                page::year(art, &w, day);
            }
        }
        ["fire", title, login, number, date] => shelf::fire(title, login, number.parse().expect("編號"), date),
        ["readme"] => readme::write(),
        _ => {
            eprintln!("用法：kiln page|year|readme|fire <標題> <帳號> <編號> <日期>");
            std::process::exit(2);
        }
    }
    eprintln!("{} {:.1?}", args.first().unwrap(), t.elapsed());
}
