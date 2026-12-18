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

/// The message to show a person, without the framework's "error running server function" wrapping.
pub fn reason(error: ServerFnError) -> String {
    match error {
        ServerFnError::ServerError(message) => message,
        other => other.to_string(),
    }
}

// ANCHOR: server_side
/// Server side only: an `ApiError` as a server function's error, with the API's status code on the response
/// (401 for a wrong password, not the 500 a server function answers by default).
#[cfg(feature = "ssr")]
fn refused(error: crate::errors::ApiError) -> ServerFnError {
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(error.status());
    }
    ServerFnError::new(error.detail())
}

/// Server side only: the request's caller, through the same extractor the JSON API uses (chapter 5).
#[cfg(feature = "ssr")]
async fn caller() -> Result<(crate::AppState, crate::auth::Caller), ServerFnError> {
    use axum::extract::FromRequestParts;
    let state = expect_context::<crate::AppState>(); // provided for every request in server.rs
    let mut parts = expect_context::<axum::http::request::Parts>(); // the request's headers, from leptos_axum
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
    let state = expect_context::<crate::AppState>();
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
