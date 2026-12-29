//! 窯：這一頁所有的圖都從這裡出來。
//!
//! kiln page               燒主視覺、觀火孔、底足與六只試燒的盞（改了程式才需要）
//! kiln trials             依 data/contributions.json 燒一天一片的火照（每天）
//! kiln notes [all]       替 notes/ 裡還沒有封面的文章各燒一片（all：全部重燒）
//! kiln fire <issue 標題> <帳號> <編號> <日期>   替訪客燒一只盞
//! kiln readme             依現有的資料重寫 README.md
//!
//! 一律在專案根目錄執行。
mod bowl;
mod foot;
mod hero;
mod image;
mod letter;
mod math;
mod note;
mod page;
mod readme;
mod shelf;
mod slab;
mod trials;
mod wall;

use std::path::Path;

pub fn weeks() -> (u64, Vec<trials::Week>) {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("data/contributions.json").unwrap()).unwrap();
    let w = v["weeks"].as_array().unwrap().iter();
    let w = w.map(|w| trials::Week {
        start: w["start"].as_str().unwrap().into(),
        days: w["days"].as_array().unwrap().iter().map(|d| d.as_u64().unwrap() as u32).collect(),
    });
    (v["total"].as_u64().unwrap(), w.collect())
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
                if has("wall") {
                    page::wall(art, day);
                }
                if has("foot") {
                    page::foot(art, day);
                }
            }
            if has("bowls") {
                shelf::samples(art);
            }
        }
        ["trials"] => {
            let dir = Path::new("trials");
            std::fs::create_dir_all(dir).unwrap();
            let (_, w) = weeks();
            for day in [true, false] {
                page::trials(dir, &w, day);
            }
        }
        ["notes", ref more @ ..] => {
            std::fs::create_dir_all("art/notes").unwrap();
            for n in note::all() {
                n.fire(more == ["all"]);
            }
        }
        ["fire", title, login, number, date] => shelf::fire(title, login, number.parse().expect("編號"), date),
        ["readme"] => readme::write(),
        _ => {
            eprintln!("用法：kiln page|trials|notes|readme|fire <標題> <帳號> <編號> <日期>");
            std::process::exit(2);
        }
    }
    eprintln!("{} {:.1?}", args.first().unwrap(), t.elapsed());
}
