//! The same server with Axum: routes and handlers; Axum and hyper do the rest.
// ANCHOR: axum
use axum::Router;
use axum::http::header;
use axum::routing::get;
use book3_ch01::HELLO_JSON;

async fn hello() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    ([(header::CONTENT_TYPE, "application/json")], HELLO_JSON)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/", get(hello));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003").await?;
    println!("listening on http://127.0.0.1:3003");
    axum::serve(listener, app).await
}
// ANCHOR_END: axum
