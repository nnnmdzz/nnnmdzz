//! 留言簿：來過的人選一種釉，燒一只只屬於那個人的盞，擺上架子。
use crate::bowl::{fire as burn, Bowl, Kind, CHOICES};
use crate::math::hash;
use serde_json::{json, Value};
use std::path::Path;

pub const SIZE: (usize, usize) = (564, 480);
const SPP: u32 = 144;
/// 曜變選不到。大約這麼多只裡會碰上一只。
const RARE: u64 = 36;
/// 同一個帳號一天最多燒幾只。
const DAILY: usize = 3;

pub fn title(k: Kind) -> String {
    format!("留一只盞：{}", k.name())
}

fn shoot(b: &Bowl, stem: &str) {
    for (day, name) in [(true, "day"), (false, "night")] {
        burn(b, SIZE.0, SIZE.1, SPP, day, 0.0).save_webp(Path::new(&format!("{stem}-{name}.webp")), 84.0);
    }
}

/// 六只試燒：頁面上的按鈕。
pub fn samples(out: &Path) {
    for (i, (k, id)) in CHOICES.iter().enumerate() {
        shoot(&Bowl::throw(*k, 13 + i as u64), out.join(id).to_str().unwrap());
    }
}

/// 架子上的每一只，由新到舊。
pub fn pieces() -> Vec<Value> {
    let Ok(dir) = std::fs::read_dir("shelf") else { return vec![] };
    let mut v: Vec<Value> = dir
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok())
        .collect();
    v.sort_by_key(|p| std::cmp::Reverse(p["number"].as_u64()));
    v
}

pub fn fire(asked: &str, login: &str, number: u64, date: &str) {
    // 標題是陌生人寫的：只拿來比對，不拿來用。
    let Some((kind, _)) = CHOICES.iter().find(|(k, _)| asked.trim() == title(*k)) else {
        println!("skip");
        return;
    };
    let plain = !login.is_empty() && login.len() <= 39 && login.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !plain {
        println!("skip");
        return;
    }
    let mine = pieces().iter().filter(|p| p["login"] == login && p["date"] == date && p["number"] != number).count();
    if mine >= DAILY {
        println!("full");
        return;
    }
    let mut seed = hash(number ^ 0x6b69_6c6e);
    for b in login.to_ascii_lowercase().bytes().chain(kind.id().bytes()) {
        seed = hash(seed ^ b as u64);
    }
    let got = if hash(seed ^ 0x59) % RARE == 0 { Kind::Yohen } else { *kind };
    std::fs::create_dir_all("shelf").unwrap();
    let bowl = Bowl::throw(got, seed);
    let stem = format!("shelf/{number:04}");
    shoot(&bowl, &stem);
    let j = json!({
        "number": number, "login": login, "date": date, "asked": kind.id(), "kind": got.id(), "name": got.name(),
        "seed": format!("{seed:016x}"), "note": bowl.note(),
    });
    std::fs::write(format!("{stem}.json"), serde_json::to_string_pretty(&j).unwrap() + "\n").unwrap();
    println!("fired");
}
