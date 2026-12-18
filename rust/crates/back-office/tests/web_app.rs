//! The web app's server functions and pages (chapters 11 and 12), through the real server, like end_to_end.rs:
//! a browser's form posts, with a cookie jar.
use back_office::{AppState, app};
use reqwest::StatusCode;
use sqlx::PgPool;

async fn spawn(pool: PgPool) -> String {
    back_office::einvoice::install_crypto_provider(); // for the test's own reqwest clients (Book 4, chapter 8)
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let state = AppState {
        pool,
        metrics: None,
        site: "target/site".into(),
    };
    tokio::spawn(axum::serve(listener, app(state)).into_future());
    format!("http://{address}")
}

/// Calls a server function as a browser's form would: form-encoded arguments, a status and a body back.
async fn call(
    client: &reqwest::Client,
    url: String,
    form: &[(&str, &str)],
) -> (StatusCode, String) {
    let response = client.post(url).form(form).send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

// ANCHOR: web_app_test
#[sqlx::test(fixtures(path = "../src/fixtures", scripts("staff", "products")))]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn the_web_app_answers_like_the_api(pool: PgPool) {
    let base = spawn(pool).await;
    let browser = || {
        reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .unwrap()
    };
    let (ana, ben) = (browser(), browser());
    let password = "correct horse battery";

    // The sign-in page is a page like any other: 200, even though the `who_am_i` behind it refused (chapter 20).
    let page = ana.get(format!("{base}/")).send().await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);

    // A server function is a public endpoint: without a session it refuses, as the API does.
    let (status, body) = call(
        &ana,
        format!("{base}/api/products"),
        &[("search", "coffee")],
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("sign in, or send a till token"), "{body}");

    let (status, body) = call(
        &ana,
        format!("{base}/api/sign-in"),
        &[("username", "ana"), ("password", password)],
    )
    .await;
    assert_eq!(
        (status, body.as_str()),
        (StatusCode::OK, r#"{"staff":"ana","role":"manager"}"#)
    );
    let (_, body) = call(
        &ana,
        format!("{base}/api/products"),
        &[("search", "coffee")],
    )
    .await;
    assert!(
        body.contains("Iced coffee 16 oz") && body.contains("Ground coffee 250 g"),
        "{body}"
    );

    // The page comes from the server whole: who is signed in, and the catalogue.
    let page = ana
        .get(format!("{base}/"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        page.contains("Cappuccino 12 oz") && page.contains("ana"),
        "{page}"
    );

    // Only managers change prices, whatever the page shows; and the price is checked again here.
    call(
        &ben,
        format!("{base}/api/sign-in"),
        &[("username", "ben"), ("password", password)],
    )
    .await;
    let set_price = |price| [("barcode", "4801000000061"), ("price", price)];
    let (status, _) = call(&ben, format!("{base}/api/set-price"), &set_price("1")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = call(&ana, format!("{base}/api/set-price"), &set_price("-5")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("must not be negative"), "{body}");
    let (status, body) = call(&ana, format!("{base}/api/set-price"), &set_price("405")).await;
    assert_eq!(
        (status, body.contains(r#""price":"405.00""#)),
        (StatusCode::OK, true)
    );
}
// ANCHOR_END: web_app_test

/// A deploy asks /health which build answered (chapter 24).
#[sqlx::test]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn health_names_the_build(pool: PgPool) {
    let base = spawn(pool).await;
    let response = reqwest::get(format!("{base}/health")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let version = response.headers()["back-office-version"].to_str().unwrap();
    assert_eq!(version, option_env!("BACK_OFFICE_COMMIT").unwrap_or("dev"));
}
