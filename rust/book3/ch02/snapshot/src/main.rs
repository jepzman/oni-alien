// ANCHOR: main
use std::sync::{Arc, RwLock};

use back_office::catalogue::Catalogue;
use back_office::{AppState, app};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("BACK_OFFICE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let state = AppState {
        catalogue: Arc::new(RwLock::new(Catalogue::sample())),
    };
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("back office listening on http://{address}");
    axum::serve(listener, app(state)).await
}
// ANCHOR_END: main
