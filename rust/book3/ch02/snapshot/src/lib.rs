//! The back office (Book 3): an Axum server the tills, the owner and the accountant talk to.
pub mod catalogue;

use std::sync::{Arc, RwLock};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use catalogue::{Catalogue, NewProduct, Product, Refused};
use serde::Deserialize;

// ANCHOR: state
/// What every handler shares. `Arc` because Axum clones the state for each request; `RwLock` because many requests
/// read the catalogue at once and few change it.
#[derive(Clone)]
pub struct AppState {
    pub catalogue: Arc<RwLock<Catalogue>>,
}
// ANCHOR_END: state

// ANCHOR: router
/// The whole API: every route, and the handler for each.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/products", get(list_products).post(add_product))
        .route("/products/{barcode}", get(get_product))
        .route("/products/{barcode}/price", put(set_price))
        .with_state(state)
}
// ANCHOR_END: router

// ANCHOR: list
/// `?q=coffee&page=2`: both optional.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    q: Option<String>,
    #[serde(default = "first_page")]
    page: usize,
}

fn first_page() -> usize {
    1
}

async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<Vec<Product>> {
    let catalogue = state.catalogue.read().expect("catalogue lock poisoned");
    Json(catalogue.list(query.q.as_deref(), query.page, 20))
}
// ANCHOR_END: list

// ANCHOR: get
async fn get_product(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
) -> Result<Json<Product>, StatusCode> {
    let catalogue = state.catalogue.read().expect("catalogue lock poisoned");
    catalogue
        .get(&barcode)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
// ANCHOR_END: get

// ANCHOR: post
/// Adds a product: 201 Created with the product, or a status and a short reason.
async fn add_product(
    State(state): State<AppState>,
    Json(new): Json<NewProduct>,
) -> Result<(StatusCode, Json<Product>), (StatusCode, String)> {
    let mut catalogue = state.catalogue.write().expect("catalogue lock poisoned");
    catalogue
        .add(new)
        .map(|p| (StatusCode::CREATED, Json(p)))
        .map_err(refusal)
}

#[derive(Debug, Deserialize)]
pub struct NewPrice {
    price: String,
}

async fn set_price(
    State(state): State<AppState>,
    Path(barcode): Path<String>,
    Json(body): Json<NewPrice>,
) -> Result<Json<Product>, (StatusCode, String)> {
    let mut catalogue = state.catalogue.write().expect("catalogue lock poisoned");
    catalogue
        .set_price(&barcode, &body.price)
        .map(Json)
        .map_err(refusal)
}

/// A refusal as a status code and a line of text. Chapter 4 replaces this with structured errors.
fn refusal(r: Refused) -> (StatusCode, String) {
    match r {
        Refused::NoSuchProduct(b) => (StatusCode::NOT_FOUND, format!("no product {b}")),
        Refused::AlreadyExists(b) => (StatusCode::CONFLICT, format!("product {b} already exists")),
        other => (StatusCode::UNPROCESSABLE_ENTITY, format!("{other:?}")),
    }
}
// ANCHOR_END: post

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    // ANCHOR: test
    /// Sends one request to the router directly, with no network, and returns the status and body.
    async fn send(method: &str, uri: &str, json: Option<&str>) -> (StatusCode, String) {
        let state = AppState {
            catalogue: Arc::new(RwLock::new(Catalogue::sample())),
        };
        let mut request = Request::builder().method(method).uri(uri);
        if json.is_some() {
            request = request.header("content-type", "application/json");
        }
        let request = request
            .body(Body::from(json.unwrap_or("").to_string()))
            .unwrap();
        let response = app(state).oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn routes_answer_with_the_right_status() {
        assert_eq!(
            send("GET", "/products?q=COFFEE", None).await.0,
            StatusCode::OK
        );
        assert_eq!(
            send("GET", "/products/0000000000000", None).await.0,
            StatusCode::NOT_FOUND
        );
        let banana = r#"{"barcode":"4802000000051","name":"Saba","price":"80","vat":"E"}"#;
        assert_eq!(
            send("POST", "/products", Some(banana)).await.0,
            StatusCode::CONFLICT
        );
        let (status, body) = send(
            "PUT",
            "/products/4801000000016/price",
            Some(r#"{"price":"155"}"#),
        )
        .await;
        assert_eq!(
            (status, body.contains(r#""price":"155.00""#)),
            (StatusCode::OK, true)
        );
    }
    // ANCHOR_END: test
}
