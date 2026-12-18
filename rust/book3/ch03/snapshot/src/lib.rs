//! The back office (Book 3): an Axum server the tills, the owner and the accountant talk to.
pub mod catalogue;
pub mod db;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use catalogue::{NewProduct, Product, Refused, validate};
use db::Failure;
use serde::Deserialize;
use sqlx::PgPool;

// ANCHOR: state
/// What every handler shares: a pool of database connections. The pool is already shared and thread-safe, so the
/// state needs no `Arc` or lock of its own (chapter 2's `RwLock` is gone).
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}
// ANCHOR_END: state

/// The whole API: every route, and the handler for each.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/products", get(list_products).post(add_product))
        .route("/products/{barcode}", get(get_product))
        .route("/products/{barcode}/price", put(set_price))
        .with_state(state)
}

/// `?q=coffee&page=2`: both optional.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    q: Option<String>,
    #[serde(default = "first_page")]
    page: i64,
}

fn first_page() -> i64 {
    1
}

// ANCHOR: handlers
type Answer<T> = Result<T, (StatusCode, String)>;

async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Answer<Json<Vec<Product>>> {
    db::list(&state.pool, query.q.as_deref(), query.page, 20)
        .await
        .map(Json)
        .map_err(failure)
}

async fn get_product(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
) -> Answer<Json<Product>> {
    match db::get(&state.pool, &barcode).await.map_err(failure)? {
        Some(product) => Ok(Json(product)),
        None => Err(failure(Refused::NoSuchProduct(barcode).into())),
    }
}

async fn add_product(
    State(state): State<AppState>,
    Json(new): Json<NewProduct>,
) -> Answer<(StatusCode, Json<Product>)> {
    let valid = validate(new).map_err(|r| failure(r.into()))?;
    let product = db::insert(&state.pool, valid).await.map_err(failure)?;
    Ok((StatusCode::CREATED, Json(product)))
}

#[derive(Debug, Deserialize)]
pub struct NewPrice {
    price: String,
}

async fn set_price(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
    Json(body): Json<NewPrice>,
) -> Answer<Json<Product>> {
    db::set_price(&state.pool, &barcode, &body.price)
        .await
        .map(Json)
        .map_err(failure)
}

/// A refusal or a failure as a status code and a line of text. Chapter 4 replaces this with structured errors.
fn failure(f: Failure) -> (StatusCode, String) {
    match f {
        Failure::Refused(Refused::NoSuchProduct(b)) => {
            (StatusCode::NOT_FOUND, format!("no product {b}"))
        }
        Failure::Refused(Refused::AlreadyExists(b)) => {
            (StatusCode::CONFLICT, format!("product {b} already exists"))
        }
        Failure::Refused(other) => (StatusCode::UNPROCESSABLE_ENTITY, format!("{other:?}")),
        Failure::Database(e) => {
            eprintln!("database error: {e}"); // chapter 7 makes this a proper log line
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the database failed".into(),
            )
        }
    }
}
// ANCHOR_END: handlers

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Sends one request to the router with the given database, and returns the status and body.
    async fn send(
        pool: &PgPool,
        method: &str,
        uri: &str,
        json: Option<&str>,
    ) -> (StatusCode, String) {
        let mut request = Request::builder().method(method).uri(uri);
        if json.is_some() {
            request = request.header("content-type", "application/json");
        }
        let request = request
            .body(Body::from(json.unwrap_or("").to_string()))
            .unwrap();
        let response = app(AppState { pool: pool.clone() })
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    // ANCHOR: test
    /// Each `#[sqlx::test]` gets a fresh, empty database with the migrations applied, and drops it afterwards.
    /// They need a Postgres server: DATABASE_URL, for a role that may create databases. Run them with
    /// `cargo test -p back-office -- --include-ignored`.
    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn products_round_trip_through_the_database(pool: PgPool) {
        let sagada =
            r#"{"barcode":"4801000000078","name":"Sagada beans 1 kg","price":"1150","vat":"V"}"#;
        assert_eq!(
            send(&pool, "POST", "/products", Some(sagada)).await.0,
            StatusCode::CREATED
        );
        assert_eq!(
            send(&pool, "POST", "/products", Some(sagada)).await.0,
            StatusCode::CONFLICT
        );
        let (status, body) = send(&pool, "GET", "/products/4801000000078", None).await;
        assert_eq!(
            (status, body.contains(r#""price":"1150.00""#)),
            (StatusCode::OK, true)
        );

        let price = Some(r#"{"price":"1199.50"}"#);
        assert_eq!(
            send(&pool, "PUT", "/products/4801000000078/price", price)
                .await
                .0,
            StatusCode::OK
        );
        let history = sqlx::query!("SELECT old_centavos, new_centavos FROM price_changes")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(
            (history[0].old_centavos, history[0].new_centavos),
            (115_000, 119_950)
        );
        assert_eq!(
            send(&pool, "PUT", "/products/4809999999999/price", price)
                .await
                .0,
            StatusCode::NOT_FOUND
        );
    }

    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn a_search_for_a_wildcard_finds_only_that_character(pool: PgPool) {
        for (barcode, name) in [
            ("4801000000085", "Polvoron 50% off"),
            ("4801000000092", "Polvoron 500 g"),
        ] {
            let json =
                format!(r#"{{"barcode":"{barcode}","name":"{name}","price":"12","vat":"V"}}"#);
            assert_eq!(
                send(&pool, "POST", "/products", Some(&json)).await.0,
                StatusCode::CREATED
            );
        }
        let (_, body) = send(&pool, "GET", "/products?q=50%25", None).await; // %25 is "%" in a URL
        assert!(
            body.contains("50% off") && !body.contains("500 g"),
            "{body}"
        );
    }
    // ANCHOR_END: test
}
