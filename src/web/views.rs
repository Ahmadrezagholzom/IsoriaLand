use crate::service::{Dashboard, Membership, Row, Village, VillageInfo};
use axum::response::Html;

pub mod character;
pub mod hunt;

const CSS: &str = include_str!("style.css");
const JS: &str = include_str!("app.js");

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn page(body: String) -> Html<String> {
    Html(format!(r#"<!doctype html><html lang="fa" dir="rtl"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Isoria Land</title>
<link href="https://fonts.googleapis.com/css2?family=Vazirmatn:wght@400;700&family=Cinzel:wght@700&display=swap" rel="stylesheet">
<style>{CSS}</style></head><body><header><h1 dir="ltr">ISORIA LAND</h1></header><main>{body}</main><script>{JS}</script></body></html>"#))
}

pub fn message(ok: bool, text: &str) -> String {
    let (class, mark) = if ok { ("ok", "✅") } else { ("err", "⚠️") };
    format!(r#"<p class="msg {class}">{mark} {}</p>"#, esc(text))
}


fn card(title: &str, body: &str) -> String {
    format!("<section><h2>{title}</h2>{body}</section>")
}

fn form(action: &str, body: &str) -> String {
    format!(r#"<form method="post" action="{action}">{body}</form>"#)
}

fn icon(resource: &str) -> &'static str {
    match resource {
        "چوب" => "🪵",
        "سنگ" => "🪨",
        "غذا" => "🍞",
        "پشم" => "🧶",
        "گوشت" => "🍖",
        _ => "📦",
    }
}

fn table(title: &str, headers: [&str; 2], rows: &[Row]) -> String {
    if rows.is_empty() {
        return card(title, r#"<p class="muted">هنوز چیزی ثبت نشده است.</p>"#);
    }
    let body: String = rows.iter()
        .map(|(n, q)| format!("<tr><td>{}</td><td><bdi>{q}</bdi></td></tr>", esc(n)))
        .collect();
    let [a, b] = headers;
    card(title, &format!("<table><tr><th>{a}</th><th>{b}</th></tr>{body}</table>"))
}


pub fn guest() -> String {
    let login = form("/login", r#"<input name="username" placeholder="نام کاربری" required>
<input name="password" type="password" placeholder="رمز" required><button>ورود به دهکده</button>"#);
    let register = form("/register", r#"<input name="username" placeholder="نام کاربری" maxlength="30" required>
<input name="nickname" placeholder="نام در بازی" maxlength="50" required>
<input name="password" type="password" placeholder="رمز (حداقل ۶ نویسه)" minlength="6" required><button>ساخت حساب</button>"#);
    format!(r#"<section class="auth"><p>منبع جمع کنید، پایه بگیرید و دهکده خود را بسازید.</p>
<input type="radio" name="tab" id="tab-in"><label for="tab-in">🔑 ورود</label>
<input type="radio" name="tab" id="tab-up"><label for="tab-up">📜 ثبت‌نام</label>
<div class="panel in">{login}</div><div class="panel up">{register}</div></section>"#)
}

fn hero(d: &Dashboard) -> String {
    let p = &d.player;
    let progress = p.xp % 100;
    let left = 100 - progress;
    format!(r#"<section><div class="row"><h2>🛡️ {} <span class="badge">پایه {}</span></h2>{}</div>
<progress max="100" value="{progress}"></progress>
<div class="muted">تجربه {} | {left} تا پایه‌ی بعد</div>
<p id="energy-text">⚡ انرژی {:.0} از {}</p>
<progress max="{}" value="{}" data-energy="{}" data-rate="{}"></progress></section>"#,
        esc(&p.nickname), p.level, form("/logout", "<button>خروج</button>"), p.xp,
        d.hunting.energy.floor(), d.hunting.max_energy, d.hunting.max_energy, d.hunting.energy,
        d.hunting.energy, d.hunting.per_minute)
}

fn activity(d: &Dashboard) -> String {
    let buttons: String = d.resources.iter()
        .map(|r| format!(r#"<button name="resource" value="{0}">{1} {0}</button>"#, esc(r), icon(r)))
        .collect();
    card("⚒️ جمع‌آوری منبع", &form("/activity", &buttons))
}

fn member(d: &Dashboard, v: &VillageInfo) -> String {
    let options: String = d.resources.iter()
        .map(|r| format!(r#"<option value="{0}">{1} {0}</option>"#, esc(r), icon(r)))
        .collect();
    let donate = form("/donate", &format!(r#"<select name="resource">{options}</select>
<input name="quantity" type="number" min="1" placeholder="مقدار" required><button>اهدا</button>"#));
    card("🌾 پیشکش به انبار غله", &donate)
        + r#"<div class="grid">"#
        + &table("🏛️ انبار غله", ["منبع", "موجودی"], &v.warehouse)
        + &table("🏅 بیشترین مشارکت", ["بازیکن", "مقدار"], &v.contributors)
        + "</div>"
        + &table("📖 تاریخچه انبار", ["رویداد", "تغییر"], &v.history)
}

fn free(villages: &[Village], is_outlaw: bool, can_be_outlaw: bool) -> String {
    let mut h = String::new();
    if is_outlaw {
        h += &card("🏔️ یاغی", "<p>بیرون از دهکده‌ها و در کوه و بیابان زندگی می‌کنید.</p>");
    } else if can_be_outlaw {
        let body = "<p>به یکی از دهکده‌ها بپیوندید، یا:</p>".to_string()
            + &form("/outlaw", "<button>زندگی مستقل</button>");
        h += &card("🧭 راه خود را برگزینید", &body);
    }
    let list: String = villages.iter().map(|v| {
        let body = format!(r#"<div class="row"><span>{} ({}/{})</span>
<input type="hidden" name="village_id" value="{}"><button>پیوستن</button></div>
<progress max="{}" value="{}"></progress>"#,
            esc(&v.name), v.members, v.capacity, v.village_id, v.capacity, v.members);
        form("/join", &body)
    }).collect();
    h + &card("🏘️ دهکده‌ها", &list)
}

fn management(d: &Dashboard) -> String {
    let mut h = String::new();
    if d.can_create_village {
        h += &card("🏗️ بنیان‌گذاری دهکده", &form("/village",
            r#"<input name="name" placeholder="نام دهکده" maxlength="50" required><button>ساختن</button>"#));
    }
    if let Some(all) = &d.deletable {
        let options: String = all.iter()
            .map(|v| format!(r#"<option value="{}">{}</option>"#, v.village_id, esc(&v.name)))
            .collect();
        h += &card("🗑️ حذف دهکده", &form("/delete-village", &format!(
            r#"<select name="village_id">{options}</select>
<label><input type="checkbox" required> مطمئنم</label><button>حذف</button>"#)));
    }
    if let Some(players) = &d.players {
        let options: String = players.iter()
            .map(|(u, n)| format!(r#"<option value="{}">{} ({})</option>"#, esc(u), esc(n), esc(u)))
            .collect();
        h += &card("❌ حذف کامل بازیکن", &form("/delete-player", &format!(
            r#"<select name="username" required>{options}</select>
<label><input type="checkbox" required> مطمئنم</label><button>حذف</button>"#)));
    }
    h
}

pub const PAGES: [(&str, &str); 6] = [
    ("/", "🏠 خانه"),
    ("/skills", "🎓 مهارت‌ها"),
    ("/hunting", "🐺 شکار و منابع"),
    ("/town", "🏘️ دهکده"),
    ("/ranking", "👑 نام‌آوران"),
    ("/admin", "⚙️ مدیریت"),
];

fn menu(current: &str, staff: bool) -> String {
    let links: String = PAGES.iter()
        .filter(|(path, _)| staff || *path != "/admin")
        .map(|(path, title)| {
            let active = if *path == current { r#" aria-current="page""# } else { "" };
            format!(r#"<a href="{path}"{active}>{title}</a>"#)
        })
        .collect();
    format!("<nav>{links}</nav>")
}

pub fn dashboard(d: &Dashboard, path: &str) -> String {
    let content = match path {
        "/skills" => character::section(&d.character),
        "/hunting" => activity(d)
            + &table("🎒 دارایی من", ["منبع", "مقدار"], &d.inventory)
            + &hunt::section(&d.hunting),
        "/town" => match &d.membership {
            Membership::Member(v) => member(d, v),
            Membership::Free { villages, is_outlaw, can_be_outlaw } => free(villages, *is_outlaw, *can_be_outlaw),
        },
        "/ranking" => table("👑 نام‌آوران", ["بازیکن", "تجربه"], &d.leaderboard),
        "/admin" if d.can_create_village => management(d),
        _ => {
            let rename = card("✏️ ویرایش نام", &form("/rename",
                r#"<input name="name" placeholder="نام تازه" maxlength="50" required><button>ذخیره</button>"#));
            let first = if d.character.gender.is_none() { character::section(&d.character) } else { String::new() };
            first + &card("🗺️ خوش آمدید", "<p>از منوی بالا به بخش‌های بازی بروید.</p>") + &rename
        }
    };
    menu(path, d.can_create_village) + &hero(d) + &content
}
