mod repository;
mod service;
mod web;

use repository::Repository;
use service::GameService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let repo = Repository::connect(&std::env::var("DATABASE_URL")?).await?;
    let app = web::router(GameService::new(repo));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
