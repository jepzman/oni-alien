//! Errors as the API's clients see them (chapter 4): every failure, ours or Axum's, in one JSON shape, the
//! "problem details" of RFC 9457, with the right status code and nothing internal leaked.
use axum::extract::FromRequest;
use axum::extract::rejection::JsonRejection;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::catalogue::Refused;
use crate::db::Failure;

pub use crate::catalogue::FieldError;

// ANCHOR: problem

/// Everything the API can answer with instead of what was asked for.
#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    Conflict(String),
    /// No valid credentials: sign in, or send a till token.
    Unauthorized(String),
    /// Valid credentials, but not allowed to do this.
    Forbidden(String),
    Invalid(Vec<FieldError>),
    BadRequest(String),
    UnsupportedMediaType,
    /// A till older than the oldest version the back office accepts documents from (Book 4, chapter 12).
    UpgradeRequired {
        sent: String,
        minimum: String,
    },
    Internal,
}

/// The body of every error response: RFC 9457 problem details, plus `errors` for validation.
#[derive(Serialize)]
struct Problem {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    status: u16,
    detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    errors: Vec<FieldError>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        use ApiError::*;
        let (status, kind, title, detail, errors) = match self {
            NotFound(detail) => (
                StatusCode::NOT_FOUND,
                "/problems/not-found",
                "Not found",
                detail,
                vec![],
            ),
            Unauthorized(detail) => (
                StatusCode::UNAUTHORIZED,
                "/problems/unauthorized",
                "Not signed in",
                detail,
                vec![],
            ),
            Forbidden(detail) => (
                StatusCode::FORBIDDEN,
                "/problems/forbidden",
                "Not allowed",
                detail,
                vec![],
            ),
            Conflict(detail) => (
                StatusCode::CONFLICT,
                "/problems/conflict",
                "Already exists",
                detail,
                vec![],
            ),
            Invalid(errors) => {
                let detail = format!("{} field(s) need attention", errors.len());
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "/problems/invalid",
                    "Invalid request",
                    detail,
                    errors,
                )
            }
            BadRequest(detail) => (
                StatusCode::BAD_REQUEST,
                "/problems/bad-request",
                "Malformed request",
                detail,
                vec![],
            ),
            UnsupportedMediaType => {
                let detail = "send JSON, with content-type: application/json".to_string();
                (
                    StatusCode::UNSUPPORTED_MEDIA_TYPE,
                    "/problems/unsupported-media-type",
                    "Not JSON",
                    detail,
                    vec![],
                )
            }
            // 426: nothing wrong with the document; the till must be updated, then send it again (Book 4, chapter 12).
            UpgradeRequired { sent, minimum } => (
                StatusCode::UPGRADE_REQUIRED,
                "/problems/till-too-old",
                "Update the till",
                format!(
                    "this till is {sent}; the back office accepts sales from {minimum} or later"
                ),
                vec![],
            ),
            // The details stay in the server's log; the client learns only that it wasn't their fault.
            Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "/problems/internal",
                "Server error",
                "please try again".into(),
                vec![],
            ),
        };
        let body = Problem {
            kind,
            title,
            status: status.as_u16(),
            detail,
            errors,
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            axum::Json(body),
        )
            .into_response()
    }
}
// ANCHOR_END: problem

// ANCHOR: detail
impl ApiError {
    /// The status code this error is answered with.
    pub fn status(&self) -> StatusCode {
        use ApiError::*;
        match self {
            NotFound(_) => StatusCode::NOT_FOUND,
            Conflict(_) => StatusCode::CONFLICT,
            Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Forbidden(_) => StatusCode::FORBIDDEN,
            Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            BadRequest(_) => StatusCode::BAD_REQUEST,
            UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            UpgradeRequired { .. } => StatusCode::UPGRADE_REQUIRED,
            Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The sentence a person should read: the problem's `detail`, or for validation every field's message. The web
    /// app's server functions (chapter 11) send this instead of a whole problem document.
    pub fn detail(&self) -> String {
        use ApiError::*;
        match self {
            NotFound(d) | Conflict(d) | Unauthorized(d) | Forbidden(d) | BadRequest(d) => d.clone(),
            Invalid(errors) => errors
                .iter()
                .map(|e| format!("{}: {}", e.field, e.message))
                .collect::<Vec<_>>()
                .join("; "),
            UnsupportedMediaType => "send JSON, with content-type: application/json".into(),
            UpgradeRequired { sent, minimum } => {
                format!(
                    "this till is {sent}; the back office accepts sales from {minimum} or later"
                )
            }
            Internal => "please try again".into(),
        }
    }
}
// ANCHOR_END: detail

// ANCHOR: from
impl From<Failure> for ApiError {
    fn from(failure: Failure) -> ApiError {
        match failure {
            Failure::Refused(r) => r.into(),
            Failure::Database(e) => {
                tracing::error!(error = %e, "database error"); // in the request's span, so its id is on the line
                ApiError::Internal
            }
        }
    }
}

impl From<Refused> for ApiError {
    fn from(refused: Refused) -> ApiError {
        match refused {
            Refused::NoSuchProduct(b) => ApiError::NotFound(format!("there is no product {b}")),
            Refused::AlreadyExists(b) => ApiError::Conflict(format!("product {b} already exists")),
            Refused::Invalid(errors) => ApiError::Invalid(errors),
            Refused::Missing(detail) => ApiError::NotFound(detail),
            Refused::Conflict(detail) => ApiError::Conflict(detail),
            Refused::NoSuchEntry(id) => {
                ApiError::NotFound(format!("there is no journal entry {id}"))
            }
            Refused::AlreadyReversed { entry, by } => ApiError::Conflict(format!(
                "journal entry {entry} was already reversed by entry {by}"
            )),
        }
    }
}
// ANCHOR_END: from

// ANCHOR: json
/// Axum's `Json`, with its rejections reshaped into problem details. Handlers take `AppJson<T>` instead.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(ApiError))]
pub struct AppJson<T>(pub T);

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> ApiError {
        match rejection {
            JsonRejection::MissingJsonContentType(_) => ApiError::UnsupportedMediaType,
            // A body of the wrong shape: serde's message names the field, which is what a client needs.
            JsonRejection::JsonDataError(e) => ApiError::Invalid(vec![FieldError {
                field: "body",
                message: e.body_text(),
            }]),
            other => ApiError::BadRequest(other.body_text()),
        }
    }
}
// ANCHOR_END: json
