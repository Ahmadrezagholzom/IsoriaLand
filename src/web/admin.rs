use super::{flash, user, views, Game};
use axum::{extract::{Query, State}, response::{Html, IntoResponse, Redirect, Response}, Form};
use serde::Deserialize;
use tower_sessions::Session;

#[derive(Deserialize)]
pub struct Look { page: Option<u32>, user: Option<String> }
#[derive(Deserialize)]
pub struct Action { action: String, a: Option<String>, b: Option<String>, n: Option<String> }
#[derive(Deserialize)]
pub struct Build { id: i32 }

fn list(title: &str, lines: impl IntoIterator<Item = String>) -> String {
    let body: String = lines.into_iter().map(|l| format!("<p>{}</p>", views::esc(&l))).collect();
    format!("<section><h2>{title}</h2>{body}</section>")
}

fn form(action: &str, title: &str, fields: &str) -> String {
    format!(r#"<section><h2>{title}</h2><form method="post" action="/panel">
<input type="hidden" name="action" value="{action}">{fields}<button>ثبت</button></form></section>"#)
}

fn select(names: &[String]) -> String {
    let o: String = names.iter().map(|n| format!("<option>{}</option>", views::esc(n))).collect();
    format!(r#"<select name="b">{o}</select>"#)
}

async fn message(s: &Session) -> String {
    let m: Option<(bool, String)> = s.remove("msg").await.ok().flatten();
    m.map(|(ok, t)| views::message(ok, &t)).unwrap_or_default()
}

pub async fn panel(State(game): Game, s: Session, Query(q): Query<Look>) -> Response {
    let Some(u) = user(&s).await else { return Redirect::to("/").into_response() };
    if !game.is_admin(&u).await {
        return Redirect::to("/").into_response();
    }
    match render(&game, &q).await {
        Ok(body) => views::page(message(&s).await + &body).into_response(),
        Err(e) => Html(views::esc(&e.to_string())).into_response(),
    }
}

async fn render(game: &crate::service::GameService, q: &Look) -> crate::service::Result<String> {
    let page = q.page.unwrap_or(1).max(1);
    let o = game.overview(page).await?;
    let mut h = format!(r#"<p><a href="/">بازگشت</a></p><p>بازیکنان: {} | دهکده‌ها: {}</p>"#, o.counts.0, o.counts.1);
    h += &list("دهکده‌ها (اعضا)", o.villages.iter().map(|(n, m)| format!("{n}: {m}")));
    h += &format!(r#"<p><a href="/panel?page={}">قبلی</a> | <a href="/panel?page={}">بعدی</a></p>
<section><h2>دارایی بازیکن</h2><form action="/panel"><input name="user" placeholder="نام کاربری"><button>دیدن</button></form></section>"#,
        page.saturating_sub(1).max(1), page.saturating_add(1));
    if let Some(name) = &q.user {
        let owned = game.belongings(name).await?;
        h += &list("دارایی", owned.iter().map(|(n, c)| format!("{n}: {c}")));
    }
    let who = r#"<input name="a" placeholder="نام کاربری" required>"#;
    let num = r#"<input name="n" type="number" min="1" placeholder="تعداد" required>"#;
    let name = r#"<input name="a" placeholder="نام" maxlength="40" required>"#;
    h += &form("give", "اهدای منبع", &format!("{who}{}{num}", select(&o.resources)));
    h += &form("giveitem", "اهدای آیتم", &format!("{who}{}{num}", select(&o.items)));
    h += &form("energy", "پر کردن انرژی", who);
    h += &form("job", "تغییر شغل", &format!(r#"{who}<select name="b"><option value="strength">جنگجو</option>
<option value="dexterity">شکارچی</option><option value="knowledge">کیمیاگر</option><option value="stamina">کشاورز</option></select>"#));
    h += &form("message", "پیام همگانی", r#"<input name="a" maxlength="200" required>"#);
    h += &form("item", "ساخت آیتم", name);
    h += &form("building", "تعریف ساختمان", &format!("{name}{}{num}", select(&o.resources)));
    h += &list("گزارش کارهای ادمین", o.log);
    Ok(h)
}

pub async fn act(State(game): Game, s: Session, Form(f): Form<Action>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let n = f.n.and_then(|n| n.parse().ok());
    let r = game.admin_action(&u, &f.action, f.a.as_deref().unwrap_or(""), f.b.as_deref().unwrap_or(""), n).await;
    flash(&s, r, "انجام شد").await;
    Redirect::to("/panel")
}

pub async fn buildings(State(game): Game, s: Session) -> Response {
    let Some(u) = user(&s).await else { return Redirect::to("/").into_response() };
    let mut h = message(&s).await + r#"<p><a href="/">بازگشت</a></p><section><h2>ساختمان‌ها</h2>"#;
    for (id, text, built) in game.buildings(&u).await.unwrap_or_default() {
        let button = if built == 1 { "✅ ساخته شده".to_string() } else {
            format!(r#"<form method="post" action="/buildings"><input type="hidden" name="id" value="{id}"><button>ساختن</button></form>"#)
        };
        h += &format!("<p>{}</p>{button}", views::esc(&text));
    }
    views::page(h + "</section>").into_response()
}

pub async fn build(State(game): Game, s: Session, Form(f): Form<Build>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.build(&u, f.id).await;
    flash(&s, r, "ساختمان ساخته شد").await;
    Redirect::to("/buildings")
}
