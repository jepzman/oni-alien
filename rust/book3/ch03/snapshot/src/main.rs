// ANCHOR: main
use back_office::{AppState, app, db};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::var("BACK_OFFICE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let database = std::env::var("DATABASE_URL")
        .map_err(|_| "set DATABASE_URL, e.g. postgres://user:pass@localhost/back_office")?;
    let pool = db::open(&database).await?; // connects, migrates, seeds an empty catalogue
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("back office listening on http://{address}");
    axum::serve(listener, app(AppState { pool })).await?;
    Ok(())
}
// ANCHOR_END: main
