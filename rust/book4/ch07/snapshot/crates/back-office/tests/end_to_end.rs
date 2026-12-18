//! End to end (chapter 6): the real server on a real port, a real HTTP client with a cookie jar, and a fresh
//! database loaded from the fixtures. Slower than the router tests, so there are only a few of these.
use back_office::{AppState, app};
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

// ANCHOR: spawn
/// Starts the back office on a free port (port 0 asks the system for one) and returns its base URL.
/// The server runs on a background task and stops when the test's runtime does.
async fn spawn(pool: PgPool) -> String {
    back_office::einvoice::install_crypto_provider(); // for the test's own reqwest clients (Book 4, chapter 8)
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(
        axum::serve(
            listener,
            app(AppState {
                pool,
                metrics: None,
                site: "target/site".into(),
            }),
        )
        .into_future(),
    );
    format!("http://{address}/v1")
}

/// A client that keeps cookies, like a browser.
fn browser() -> reqwest::Client {
    reqwest::Client::builder()
        .cookie_store(true)
        .build()
        .unwrap()
}
// ANCHOR_END: spawn

// ANCHOR: test
#[sqlx::test(fixtures(path = "../src/fixtures", scripts("staff", "products")))]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn a_manager_signs_in_changes_a_price_and_signs_out(pool: PgPool) {
    let base = spawn(pool.clone()).await;
    let ana = browser();

    let signed_in = ana
        .post(format!("{base}/sign-in"))
        .json(&json!({ "username": "ana", "password": "correct horse battery" }))
        .send()
        .await
        .unwrap();
    assert_eq!(signed_in.status(), StatusCode::NO_CONTENT);
    let cookie = signed_in.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Lax"),
        "{cookie}"
    );

    let changed = ana
        .put(format!("{base}/products/4801000000016/price"))
        .json(&json!({ "price": "155" }))
        .send()
        .await
        .unwrap();
    assert_eq!(changed.status(), StatusCode::OK);
    assert_eq!(changed.json::<Value>().await.unwrap()["price"], "155.00");

    ana.post(format!("{base}/sign-out")).send().await.unwrap();
    let after = ana.get(format!("{base}/me")).send().await.unwrap();
    assert_eq!(after.status(), StatusCode::UNAUTHORIZED); // the cookie and the session are both gone

    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);
}

#[sqlx::test(fixtures(path = "../src/fixtures", scripts("staff", "products")))]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn many_tills_read_the_catalogue_at_once(pool: PgPool) {
    let base = spawn(pool.clone()).await;
    let mut tokens = Vec::new();
    for n in 1..=20 {
        tokens.push(
            back_office::auth::new_till_token(&pool, &format!("Counter {n}"))
                .await
                .unwrap(),
        );
    }
    let client = reqwest::Client::new();
    let requests = tokens.iter().map(|token| {
        client
            .get(format!("{base}/products"))
            .bearer_auth(token)
            .send()
    });
    // Twenty requests in flight together, over twenty connections.
    for response in futures_util::future::join_all(requests).await {
        let products: Vec<Value> = response.unwrap().json().await.unwrap();
        assert_eq!(products.len(), 6);
    }
}
// ANCHOR_END: test
