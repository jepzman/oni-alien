//! The back office (Book 3): an Axum server the tills, the owner and the accountant talk to.
pub mod catalogue;
pub mod db;
pub mod errors;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use catalogue::{NewProduct, Product, Refused, validate};
use errors::{ApiError, AppJson};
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

// ANCHOR: router
/// The whole API, under `/v1`: every route and its handler, and a JSON 404 for any other path.
pub fn app(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/products", get(list_products).post(add_product))
        .route("/products/{barcode}", get(get_product))
        .route("/products/{barcode}/price", put(set_price));
    Router::new()
        .nest("/v1", v1)
        .fallback(|| async { ApiError::NotFound("no such endpoint".into()) })
        .with_state(state)
}
// ANCHOR_END: router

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
type Answer<T> = Result<T, ApiError>;

async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Answer<Json<Vec<Product>>> {
    Ok(Json(
        db::list(&state.pool, query.q.as_deref(), query.page, 20).await?,
    ))
}

async fn get_product(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
) -> Answer<Json<Product>> {
    let product = db::get(&state.pool, &barcode).await?;
    product
        .map(Json)
        .ok_or_else(|| Refused::NoSuchProduct(barcode).into())
}

async fn add_product(
    State(state): State<AppState>,
    AppJson(new): AppJson<NewProduct>,
) -> Answer<(StatusCode, Json<Product>)> {
    let valid = validate(new)?;
    Ok((
        StatusCode::CREATED,
        Json(db::insert(&state.pool, valid).await?),
    ))
}

#[derive(Debug, Deserialize)]
pub struct NewPrice {
    price: String,
}

async fn set_price(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
    AppJson(body): AppJson<NewPrice>,
) -> Answer<Json<Product>> {
    Ok(Json(
        db::set_price(&state.pool, &barcode, &body.price).await?,
    ))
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

    // ANCHOR: problem_test
    /// Requests refused before the database is reached, so a pool that never connects will do.
    #[tokio::test]
    async fn every_error_has_the_same_shape() {
        let pool = PgPool::connect_lazy("postgres://nobody@localhost/never-used").unwrap();
        let problem = |body: &str| serde_json::from_str::<serde_json::Value>(body).unwrap();

        let (status, body) = send(&pool, "GET", "/products", None).await; // no /v1
        assert_eq!(
            (status, problem(&body)["type"].as_str()),
            (StatusCode::NOT_FOUND, Some("/problems/not-found"))
        );

        let bad = r#"{"barcode":"48010","name":" ","price":"12.345","vat":"X"}"#;
        let (status, body) = send(&pool, "POST", "/v1/products", Some(bad)).await;
        let fields: Vec<_> = problem(&body)["errors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["field"].clone())
            .collect();
        assert_eq!(
            (status, fields.len()),
            (StatusCode::UNPROCESSABLE_ENTITY, 4)
        );

        let (status, body) =
            send(&pool, "POST", "/v1/products", Some(r#"{"barcode" "4801"}"#)).await;
        assert_eq!(
            (status, problem(&body)["status"].as_u64()),
            (StatusCode::BAD_REQUEST, Some(400))
        );
    }
    // ANCHOR_END: problem_test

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
            send(&pool, "POST", "/v1/products", Some(sagada)).await.0,
            StatusCode::CREATED
        );
        assert_eq!(
            send(&pool, "POST", "/v1/products", Some(sagada)).await.0,
            StatusCode::CONFLICT
        );
        let (status, body) = send(&pool, "GET", "/v1/products/4801000000078", None).await;
        assert_eq!(
            (status, body.contains(r#""price":"1150.00""#)),
            (StatusCode::OK, true)
        );

        let price = Some(r#"{"price":"1199.50"}"#);
        assert_eq!(
            send(&pool, "PUT", "/v1/products/4801000000078/price", price)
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
            send(&pool, "PUT", "/v1/products/4809999999999/price", price)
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
                send(&pool, "POST", "/v1/products", Some(&json)).await.0,
                StatusCode::CREATED
            );
        }
        let (_, body) = send(&pool, "GET", "/v1/products?q=50%25", None).await; // %25 is "%" in a URL
        assert!(
            body.contains("50% off") && !body.contains("500 g"),
            "{body}"
        );
    }
    // ANCHOR_END: test
}
