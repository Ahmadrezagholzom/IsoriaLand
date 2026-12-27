use super::{card, form, table};
use crate::service::hunting::{HuntStatus, ANIMALS, COST};

pub const IMAGES: [(&str, &[u8]); 6] = [
    ("rabbit", include_bytes!("../boss/rabbit.jpg")),
    ("reindeer", include_bytes!("../boss/reindeer.jpg")),
    ("fox", include_bytes!("../boss/fox.jpg")),
    ("wolf", include_bytes!("../boss/wolf.jpg")),
    ("ox", include_bytes!("../boss/ox.jpg")),
    ("bear", include_bytes!("../boss/bear.jpg")),
];

pub fn section(h: &HuntStatus) -> String {
    let cards: String = ANIMALS.iter().map(|a| {
        let group = if a.group { " | گروهی" } else { "" };
        let button = form("/hunt", &format!(r#"<button name="animal" value="{}">⚔️ شکار</button>"#, a.id));
        format!(r#"<article><img src="/boss/{}.jpg" alt="{}" loading="lazy"><h2>{}</h2>
<div class="muted">❤️ {} | ⚔️ {} | {}{group}</div>{button}</article>"#,
            a.id, a.name, a.name, a.hp, a.power, a.ability)
    }).collect();
    let pets = if h.pets.is_empty() { "ندارید".to_string() } else { h.pets.join("، ") };
    let head = format!(r#"<p>هر شکار {COST:.0}⚡ | 🐾 همراهان: {pets}</p><div class="grid">{cards}</div>"#);
    card("🐺 شکارگاه", &head) + &table("💎 غنیمت‌ها", ["آیتم", "تعداد"], &h.loot)
}

pub fn fight(id: &str, log: &[String], ok: bool, text: &str) -> String {
    let video = if std::path::Path::new(&format!("videos/{id}.mp4")).exists() {
        format!(r#"<video src="/video/{id}.mp4" autoplay muted playsinline controls></video>"#)
    } else {
        format!(r#"<article><img src="/boss/{id}.jpg" alt=""></article>"#)
    };
    let lines: String = log.iter().map(|l| format!("<p>{}</p>", super::esc(l))).collect();
    let mark = if ok { "🏆" } else { "💀" };
    format!(r#"<div class="fight"><section><h2>⚔️ میدان نبرد</h2>{video}<div class="log">{lines}</div>
<h2 class="result">{mark} {}</h2><button type="button" class="close">بستن</button></section></div>"#,
        super::esc(text))
}
