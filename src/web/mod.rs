mod admin;
mod views;

use crate::service::{self, GameService};
use axum::{extract::State, response::{IntoResponse, Redirect, Response}, routing::{get, post}, Form, Router};
use axum::{extract::Request, http::{header, HeaderValue, Method, Uri}, middleware::{self, Next}};
use serde::Deserialize;
use tower_sessions::{MemoryStore, Session, SessionManagerLayer};

type Game = State<GameService>;

async fn back(req: Request, next: Next) -> Response {
    let from = req.headers().get(header::REFERER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<Uri>().ok())
        .map(|u| u.path().to_string());
    let is_form = req.method() == Method::POST && req.uri().path() != "/logout";
    let mut res = next.run(req).await;
    if let Some(path) = from.filter(|p| is_form && views::PAGES.iter().any(|x| x.0 == p.as_str())) {
        if let Ok(value) = HeaderValue::from_str(&path) {
            res.headers_mut().insert(header::LOCATION, value);
        }
    }
    res
}

pub fn router(game: GameService) -> Router {
    let mut app = Router::new()
        .route("/", get(home))
        .route("/skills", get(home))
        .route("/hunting", get(home))
        .route("/town", get(home))
        .route("/ranking", get(home))
        .route("/admin", get(home))
        .route("/panel", get(admin::panel).post(admin::act))
        .route("/buildings", get(admin::buildings).post(admin::build))
        .route("/village.jpg", get(background))
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/activity", post(activity))
        .route("/join", post(join))
        .route("/outlaw", post(outlaw))
        .route("/rename", post(rename))
        .route("/delete-village", post(delete_village))
        .route("/donate", post(donate))
        .route("/village", post(village))
        .route("/delete-player", post(delete_player))
        .route("/hunt", post(hunt))
        .route("/gender", post(gender))
        .route("/train", post(train))
        .route("/job", post(job));
    for (name, bytes) in views::hunt::IMAGES {
        app = app.route(&format!("/boss/{name}.jpg"),
            get(move || async move { ([(axum::http::header::CONTENT_TYPE, "image/jpeg")], bytes) }));
    }
    for (name, _) in views::hunt::IMAGES {
        app = app.route(&format!("/video/{name}.mp4"), get(move || video(name)));
    }
    app.layer(middleware::from_fn(back))
        .layer(SessionManagerLayer::new(MemoryStore::default()).with_secure(false))
        .with_state(game)
}

#[derive(Deserialize)]
struct Auth { username: String, password: String, nickname: Option<String> }
#[derive(Deserialize)]
struct Act { resource: String, quantity: Option<i32> }
#[derive(Deserialize)]
struct VillageId { village_id: i32 }
#[derive(Deserialize)]
struct Name { name: String }
#[derive(Deserialize)]
struct Prey { animal: String }

#[derive(Deserialize)]
struct Gender { gender: String }
#[derive(Deserialize)]
struct Skill { skill: String, accept: Option<bool> }

#[derive(Deserialize)]
struct Target { username: String }

async fn delete_player(State(game): Game, s: Session, Form(f): Form<Target>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    match game.delete_player(&u, &f.username).await {
        Some(r) => flash(&s, r, "بازیکن حذف شد").await,
        None => Redirect::to("/"),
    }
}

async fn video(name: &'static str) -> Response {
    match std::fs::read(format!("videos/{name}.mp4")) {
        Ok(bytes) => ([(header::CONTENT_TYPE, "video/mp4")], bytes).into_response(),
        Err(_) => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

async fn notify(s: &Session, r: service::Result<(bool, String)>) -> Redirect {
    let msg = r.unwrap_or_else(|e| (false, e.message()));
    let _ = s.insert("msg", msg).await;
    Redirect::to("/")
}

async fn gender(State(game): Game, s: Session, Form(f): Form<Gender>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.set_gender(&u, &f.gender).await;
    notify(&s, r).await
}

async fn train(State(game): Game, s: Session, Form(f): Form<Skill>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.train(&u, &f.skill).await;
    notify(&s, r).await
}

async fn job(State(game): Game, s: Session, Form(f): Form<Skill>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.choose_job(&u, &f.skill, f.accept == Some(true)).await;
    notify(&s, r).await
}

async fn hunt(State(game): Game, s: Session, Form(f): Form<Prey>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    match game.hunt(&u, &f.animal).await {
        Ok(h) if !h.log.is_empty() => {
            let _ = s.insert("fight", (h.animal, h.log, h.ok, h.text)).await;
        }
        Ok(h) => {
            let _ = s.insert("msg", (h.ok, h.text)).await;
        }
        Err(e) => {
            let _ = s.insert("msg", (false, e.message())).await;
        }
    }
    Redirect::to("/")
}

async fn user(s: &Session) -> Option<String> {
    s.get("user").await.ok().flatten()
}

async fn flash(s: &Session, r: service::Result, ok: &str) -> Redirect {
    let msg = match r {
        Ok(()) => (true, ok.to_string()),
        Err(e) => (false, e.message()),
    };
    let _ = s.insert("msg", msg).await;
    Redirect::to("/")
}

async fn background() -> impl IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "image/jpeg")], include_bytes!("village.jpg").as_slice())
}

async fn home(State(game): Game, s: Session, uri: Uri) -> Response {
    let msg: Option<(bool, String)> = s.remove("msg").await.ok().flatten();
    let mut h = msg.map(|(ok, text)| views::message(ok, &text)).unwrap_or_default();
    let battle: Option<(String, Vec<String>, bool, String)> = s.remove("fight").await.ok().flatten();
    if let Some((id, log, ok, text)) = battle {
        h += &views::hunt::fight(&id, &log, ok, &text);
    }
    let mut current = user(&s).await;
    if let Some(name) = &current {
        if game.is_deleted(name).await {
            let _ = s.flush().await;
            current = None;
        }
    }
    match current {
        None => h += &views::guest(),
        Some(name) => match game.dashboard(&name).await {
            Ok(d) => {
                if let Some(m) = game.broadcast().await {
                    h += &format!("<p>📢 {}</p>", views::esc(&m));
                }
                h += r#"<p><a href="/buildings">ساختمان‌ها</a> | <a href="/panel">پنل ادمین</a></p>"#;
                h += &views::dashboard(&d, uri.path());
            }
            Err(e) => h = format!("<p>خطای دیتابیس: {}</p>", views::esc(&e.to_string())),
        },
    }
    views::page(h).into_response()
}

async fn register(State(game): Game, s: Session, Form(f): Form<Auth>) -> Redirect {
    let nickname_empty = f.nickname.as_deref().map_or(true, |n| n.trim().is_empty());
    if f.username.trim().is_empty() || nickname_empty || f.password.chars().count() < 6 {
        let _ = s.insert("msg", (false, "نام‌ها نباید خالی و رمز حداقل ۶ نویسه باشد")).await;
        return Redirect::to("/");
    }
    match game.register(&f.username, &f.nickname.unwrap_or_default(), &f.password).await {
        Some(r) => flash(&s, r, "ثبت‌نام شد، حالا وارد شوید").await,
        None => Redirect::to("/"),
    }
}

async fn login(State(game): Game, s: Session, Form(f): Form<Auth>) -> Redirect {
    if let Some(name) = game.authenticate(&f.username, &f.password).await {
        if s.cycle_id().await.is_ok() && s.insert("user", name).await.is_ok() {
            return Redirect::to("/");
        }
    }
    let _ = s.insert("msg", (false, "نام کاربری یا رمز اشتباه است")).await;
    Redirect::to("/")
}

async fn logout(s: Session) -> Redirect {
    let _ = s.flush().await;
    Redirect::to("/")
}

async fn activity(State(game): Game, s: Session, Form(f): Form<Act>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.do_activity(&u, &f.resource).await;
    flash(&s, r, "۵ واحد منبع و ۲۰ XP گرفتید").await
}

async fn donate(State(game): Game, s: Session, Form(f): Form<Act>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.donate(&u, &f.resource, f.quantity).await;
    flash(&s, r, "به انبار اضافه شد").await
}

async fn join(State(game): Game, s: Session, Form(f): Form<VillageId>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.join_village(&u, f.village_id).await;
    flash(&s, r, "به دهکده پیوستید").await
}

async fn outlaw(State(game): Game, s: Session) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.choose_outlaw(&u).await;
    flash(&s, r, "راه کوه و بیابان را برگزیدید").await
}

async fn rename(State(game): Game, s: Session, Form(f): Form<Name>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    let r = game.rename(&u, &f.name).await;
    flash(&s, r, "نام ذخیره شد").await
}

async fn village(State(game): Game, s: Session, Form(f): Form<Name>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    match game.create_village(&u, &f.name).await {
        Some(r) => flash(&s, r, "دهکده بنیان شد").await,
        None => Redirect::to("/"),
    }
}

async fn delete_village(State(game): Game, s: Session, Form(f): Form<VillageId>) -> Redirect {
    let Some(u) = user(&s).await else { return Redirect::to("/") };
    match game.delete_village(&u, f.village_id).await {
        Some(r) => flash(&s, r, "دهکده حذف شد").await,
        None => Redirect::to("/"),
    }
}
