//! The web app's calls to the back office's own JSON API (chapters 2 to 5), from the browser. Same origin: the
//! session cookie goes with every request without any code here.
use gloo_net::http::{Request, Response};
use serde::{Deserialize, Serialize};

use crate::catalogue::Product;

/// Who is signed in, as `GET /v1/me` answers for staff.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Me {
    pub staff: String,
    pub role: String,
}

/// The `detail` of the API's problem responses (chapter 4), which is written for people.
#[derive(Deserialize)]
struct Problem {
    detail: String,
}

// ANCHOR: calls
/// Turns any failure (no network, an error status) into a sentence the page can show.
async fn read<T: for<'de> Deserialize<'de>>(
    sent: Result<Response, gloo_net::Error>,
) -> Result<T, String> {
    let response = sent.map_err(|e| format!("the back office didn't answer: {e}"))?;
    if !response.ok() {
        let problem = response.json::<Problem>().await;
        return Err(problem
            .map(|p| p.detail)
            .unwrap_or_else(|_| response.status_text()));
    }
    response.json::<T>().await.map_err(|e| e.to_string())
}

pub async fn me() -> Result<Me, String> {
    read(Request::get("/v1/me").send().await).await
}

pub async fn products(search: String) -> Result<Vec<Product>, String> {
    let request = Request::get("/v1/products").query([("q", search)]);
    read(request.send().await).await
}

#[derive(Serialize)]
struct Credentials<'a> {
    username: &'a str,
    password: &'a str,
}

/// Signs in (the server sets the session cookie), then asks who that is.
pub async fn sign_in(username: &str, password: &str) -> Result<Me, String> {
    let body = Credentials { username, password };
    let sent = Request::post("/v1/sign-in")
        .json(&body)
        .map_err(|e| e.to_string())?
        .send()
        .await;
    let response = sent.map_err(|e| format!("the back office didn't answer: {e}"))?;
    if !response.ok() {
        return Err(response
            .json::<Problem>()
            .await
            .map(|p| p.detail)
            .unwrap_or_default());
    }
    me().await
}
// ANCHOR_END: calls
