//! What the web app asks the server, as server functions (chapter 11). Each `#[server]` function is compiled
//! twice: with `ssr`, it's the body below, served at `/api/<endpoint>`; with `hydrate`, the body is replaced by a
//! POST to that endpoint. The components call them as ordinary async functions either way.
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::catalogue::Product;

/// Who is signed in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Me {
    pub staff: String,
    pub role: String,
}

impl Me {
    /// Managers and the owner may change the catalogue (chapter 5's rule). The page uses this to decide what to
    /// show; the server functions check the real rule again.
    pub fn may_edit(&self) -> bool {
        matches!(self.role.as_str(), "manager" | "owner")
    }
}

/// The message to show a person, without the framework's "error running server function" wrapping.
pub fn reason(error: ServerFnError) -> String {
    match error {
        ServerFnError::ServerError(message) => message,
        other => other.to_string(),
    }
}

// ANCHOR: server_side
/// Server side only: an `ApiError` as a server function's error, with the API's status code on the response
/// (401 for a wrong password, not the 500 a server function answers by default). Only when the request *is* the
/// server function call: while a page renders, the same function runs inside the page's request, and a refused
/// `who_am_i` must not turn the sign-in page into a 401 (found in chapter 20).
#[cfg(feature = "ssr")]
fn refused(error: crate::errors::ApiError) -> ServerFnError {
    let calling = use_context::<axum::http::request::Parts>()
        .is_some_and(|parts| parts.uri.path().starts_with("/api/"));
    if let (true, Some(response)) = (calling, use_context::<leptos_axum::ResponseOptions>()) {
        response.set_status(error.status());
    }
    ServerFnError::new(error.detail())
}

/// Server side only: the server's state, which server.rs provides for every request. `use_context`, not
/// `expect_context`: when Axum's router is built, Leptos renders the app once, with no request, to list its routes,
/// and the resources that rendering starts call server functions with no state to find (chapter 12).
#[cfg(feature = "ssr")]
fn state() -> Result<crate::AppState, ServerFnError> {
    use_context::<crate::AppState>().ok_or_else(|| ServerFnError::new("not in a request"))
}

/// Server side only: the request's caller, through the same extractor the JSON API uses (chapter 5).
#[cfg(feature = "ssr")]
async fn caller() -> Result<(crate::AppState, crate::auth::Caller), ServerFnError> {
    use axum::extract::FromRequestParts;
    let state = state()?;
    let mut parts = use_context::<axum::http::request::Parts>() // the request's headers, from leptos_axum
        .ok_or_else(|| ServerFnError::new("not in a request"))?;
    let caller = crate::auth::Caller::from_request_parts(&mut parts, &state)
        .await
        .map_err(refused)?;
    Ok((state, caller))
}
// ANCHOR_END: server_side

// ANCHOR: functions
/// Who is signed in, or an error if no one is.
#[server(endpoint = "me")]
pub async fn who_am_i() -> Result<Me, ServerFnError> {
    use crate::auth::Caller;
    match caller().await? {
        (_, Caller::Staff { username, role }) => Ok(Me {
            staff: username,
            role: format!("{role:?}").to_lowercase(),
        }),
        (_, Caller::Till { .. }) => Err(refused(crate::errors::ApiError::Forbidden(
            "tills don't use the web app".into(),
        ))),
    }
}

/// The products whose name contains `search`: the first page, as the API's `GET /v1/products?q=` gives it.
#[server(endpoint = "products")]
pub async fn products(search: String) -> Result<Vec<Product>, ServerFnError> {
    let (state, _caller) = caller().await?;
    crate::db::list(&state.pool, Some(&search), 1, 20)
        .await
        .map_err(|e| refused(e.into()))
}

/// Checks the password and sets the session cookie on the response, then says who signed in.
#[server(endpoint = "sign-in")]
pub async fn sign_in(username: String, password: String) -> Result<Me, ServerFnError> {
    use axum::http::{HeaderValue, header::SET_COOKIE};
    let state = state()?;
    let token = crate::auth::sign_in(&state.pool, &username, &password)
        .await
        .map_err(refused)?;
    // This request didn't carry the new cookie, so ask who the new session belongs to directly.
    let who = crate::auth::session(&state.pool, &token)
        .await
        .map_err(refused)?;
    let cookie = crate::auth::session_cookie(token).to_string();
    let response = expect_context::<leptos_axum::ResponseOptions>();
    response.insert_header(SET_COOKIE, HeaderValue::from_str(&cookie)?);
    match who {
        crate::auth::Caller::Staff { username, role } => Ok(Me {
            staff: username,
            role: format!("{role:?}").to_lowercase(),
        }),
        crate::auth::Caller::Till { .. } => unreachable!("a session belongs to staff"),
    }
}
// ANCHOR_END: functions

// ANCHOR: product_functions
/// One product, for its page.
#[server(endpoint = "product")]
pub async fn find_product(barcode: String) -> Result<Product, ServerFnError> {
    let (state, _caller) = caller().await?;
    let found = crate::db::get(&state.pool, &barcode)
        .await
        .map_err(|e| refused(e.into()))?;
    found.ok_or_else(|| refused(crate::catalogue::Refused::NoSuchProduct(barcode).into()))
}

/// Changes a price. The browser checked it already; the server checks it again, and checks who is asking.
#[server(endpoint = "set-price")]
pub async fn set_price(barcode: String, price: String) -> Result<Product, ServerFnError> {
    let (state, caller) = caller().await?;
    caller
        .require(crate::auth::Role::Manager)
        .map_err(refused)?;
    crate::db::set_price(&state.pool, &barcode, &price, &caller.name())
        .await
        .map_err(|e| refused(e.into()))
}

/// Adds a product, through the same `validate` the API uses (and the page runs as the manager types).
#[server(endpoint = "add-product")]
pub async fn add_product(
    barcode: String,
    name: String,
    price: String,
    vat: String,
) -> Result<Product, ServerFnError> {
    use crate::catalogue::{NewProduct, validate};
    let (state, caller) = caller().await?;
    caller
        .require(crate::auth::Role::Manager)
        .map_err(refused)?;
    let vat = vat.chars().next().unwrap_or(' ');
    let valid = validate(NewProduct {
        barcode,
        name,
        price,
        vat,
    })
    .map_err(|r| refused(r.into()))?;
    crate::db::insert(&state.pool, valid, &caller.name())
        .await
        .map_err(|e| refused(e.into()))
}
// ANCHOR_END: product_functions

// ANCHOR: statements_function
/// A month's income statement and its closing balance sheet, for the reports page (chapter 17). Not called
/// `Statements`: `#[server] fn statements` generates a struct of that name (chapter 11).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonthStatements {
    /// The month shown: the one asked for, or the latest with entries when none was.
    pub month: String,
    pub income: crate::reports::IncomeStatement,
    pub balance: crate::reports::BalanceSheet,
}

#[server(endpoint = "statements")]
pub async fn statements(month: String) -> Result<MonthStatements, ServerFnError> {
    let (state, caller) = caller().await?;
    caller
        .require(crate::auth::Role::Manager)
        .map_err(refused)?;
    let month = match month.trim() {
        "" => crate::reports::latest_month(&state.pool)
            .await
            .map_err(|e| refused(e.into()))?
            .ok_or_else(|| ServerFnError::new("the books have no entries yet"))?,
        given => given.to_string(),
    };
    let (first, last) = crate::reports::month(&month)
        .ok_or_else(|| ServerFnError::new(format!("{month:?} is not a month like 2026-12")))?;
    let income = crate::reports::income_statement(&state.pool, first, last)
        .await
        .map_err(|e| refused(e.into()))?;
    let balance = crate::reports::balance_sheet(&state.pool, last)
        .await
        .map_err(|e| refused(e.into()))?;
    Ok(MonthStatements {
        month,
        income,
        balance,
    })
}
// ANCHOR_END: statements_function
