//! A stand-in for an electronic invoicing system (Book 4, chapter 8): receives signed e-invoices, checks the
//! signature with the shop's public key, reads the invoice, and acknowledges it. It is not the BIR's system and
//! knows nothing of its real rules; it exists so the back office's sender can be tested end to end.
//!     cargo run -p back-office --example eis -- <public key hex> 3100
//! EIS_FAIL_FIRST=N makes it answer 503 to the first N requests, as a busy service would.
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use ed25519_dalek::VerifyingKey;
use pos_protocol::EInvoice;

struct Receiver {
    key: VerifyingKey,
    fail_first: AtomicU32,
}

// ANCHOR: receive
async fn receive(
    State(r): State<Arc<Receiver>>,
    jws: String,
) -> (StatusCode, Json<serde_json::Value>) {
    if r.fail_first.load(Ordering::SeqCst) > 0 {
        r.fail_first.fetch_sub(1, Ordering::SeqCst);
        println!("busy: 503");
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error": "busy, try later"})),
        );
    }
    let payload = match back_office::einvoice::verify(&jws, &r.key) {
        Ok(payload) => payload,
        Err(why) => {
            println!("refused: {why}");
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": why })),
            );
        }
    };
    match serde_json::from_slice::<EInvoice>(&payload) {
        Ok(e) => {
            println!(
                "accepted {} {:010}: {} lines, amount due {}",
                e.till,
                e.invoice,
                e.lines.len(),
                e.amount_due
            );
            let ack = format!("SIM-{}-{:010}", e.till.replace(' ', ""), e.invoice);
            (StatusCode::CREATED, Json(serde_json::json!({ "ack": ack })))
        }
        Err(e) => {
            println!("refused: {e}");
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        }
    }
}
// ANCHOR_END: receive

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bytes: [u8; 32] = hex::decode(&args[0])
        .ok()
        .and_then(|b| b.try_into().ok())
        .expect("a public key: 64 hex digits");
    let key = VerifyingKey::from_bytes(&bytes).expect("an Ed25519 public key");
    let fail_first = std::env::var("EIS_FAIL_FIRST")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let state = Arc::new(Receiver {
        key,
        fail_first: AtomicU32::new(fail_first),
    });
    let app = Router::new()
        .route("/einvoices", post(receive))
        .with_state(state);
    let listener =
        tokio::net::TcpListener::bind(("127.0.0.1", args[1].parse::<u16>().expect("a port")))
            .await
            .unwrap();
    axum::serve(listener, app).await.unwrap();
}
