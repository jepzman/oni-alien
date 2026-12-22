//! Electronic invoicing (Book 4, chapter 8). Every posted sale gets an e-invoice in an outbox, in the posting's
//! transaction; a background task signs each one and sends it to the configured receiving system, with chapter 4's
//! rules (pos-sync's `drain`) and two adapters for Postgres and the receiver's API. What the BIR's system requires
//! (its schema, signing algorithm and certificates, encryption, the Permit to Transmit, the three-day limit) is to
//! verify; the session sends to a simulator, and nothing here talks to the BIR.
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use pos_core::invoice::Breakdown;
use pos_protocol::{EInvoice, Sale, amount_text};
use pos_sync::{Kind, Message, Outbox, Reply, Uplink};
use sqlx::{PgPool, Postgres, Transaction};

use crate::db::Failure;

// ANCHOR: payload
/// The e-invoice for a sale the back office has just worked out again (`b` is its own breakdown, not the till's).
pub fn payload(seller_tin: &str, till: &str, sale: &Sale, b: &Breakdown) -> EInvoice {
    EInvoice {
        seller_tin: seller_tin.into(),
        till: till.into(),
        invoice: sale.invoice,
        issued_at: sale.at.clone(),
        buyer: sale.buyer.clone(),
        lines: sale.lines.clone(),
        vatable_sales: amount_text(b.vatable_sales),
        vat: amount_text(b.vat_amount),
        vat_exempt_sales: amount_text(b.vat_exempt_sales),
        zero_rated_sales: amount_text(b.zero_rated_sales),
        discount: amount_text(b.less_vat + b.less_discount),
        amount_due: amount_text(b.amount_due),
    }
}

/// Puts a sale's e-invoice in the outbox, inside the transaction that posts the sale.
pub async fn enqueue(
    tx: &mut Transaction<'_, Postgres>,
    till: &str,
    sale: &Sale,
    b: &Breakdown,
) -> Result<(), Failure> {
    let seller = pos_core::sample::shop(pos_core::VatStatus::VatRegistered).seller;
    let body = serde_json::to_string(&payload(&seller.tin.to_string(), till, sale, b))
        .expect("an e-invoice serializes");
    sqlx::query!(
        "INSERT INTO einvoice_outbox (till, invoice_no, body) VALUES ($1, $2, $3)",
        till,
        sale.invoice as i64,
        body
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
// ANCHOR_END: payload

// ANCHOR: sign
/// A JWS in compact form, `header.payload.signature`, each part base64url without padding, the signature over
/// `header.payload`. Ed25519 ("EdDSA") here; the BIR's system is reported to expect RS256 (RSA with SHA-256) and
/// keys under its certification, which is to verify: only this function and its key would change.
pub fn sign(payload: &[u8], key: &SigningKey) -> String {
    let header = B64.encode(br#"{"alg":"EdDSA","typ":"JOSE"}"#);
    let signing_input = format!("{header}.{}", B64.encode(payload));
    let signature = key.sign(signing_input.as_bytes());
    format!("{signing_input}.{}", B64.encode(signature.to_bytes()))
}

/// The payload of a compact JWS whose signature `key` verifies, or why not: what a receiver does first.
pub fn verify(jws: &str, key: &VerifyingKey) -> Result<Vec<u8>, String> {
    let mut parts = jws.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err("not a compact JWS: three parts expected".into());
    };
    let signature = B64
        .decode(signature)
        .map_err(|_| "the signature isn't base64url")?;
    let signature = Signature::from_slice(&signature)
        .map_err(|_| "the signature isn't an Ed25519 signature")?;
    key.verify(format!("{header}.{payload}").as_bytes(), &signature)
        .map_err(
            |_| "the signature doesn't match: changed on the way, or signed with another key",
        )?;
    B64.decode(payload)
        .map_err(|_| "the payload isn't base64url".into())
}
// ANCHOR_END: sign

/// A signing key from a file of 64 hex digits, as `back-office einvoice-key` writes it.
pub fn read_key(path: &std::path::Path) -> Result<SigningKey, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("can't read the e-invoice key {}: {e}", path.display()))?;
    let bytes: [u8; 32] = hex::decode(text.trim())
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| format!("{} isn't 64 hex digits", path.display()))?;
    Ok(SigningKey::from_bytes(&bytes))
}

// ANCHOR: adapters
/// The outbox port on Postgres.
pub struct PgOutbox {
    pub pool: PgPool,
}

impl Outbox for PgOutbox {
    async fn waiting(&mut self) -> Vec<Message> {
        let rows = sqlx::query!(
            "SELECT id, invoice_no, body, attempts, due_at FROM einvoice_outbox
             WHERE delivered_at IS NULL AND held_at IS NULL ORDER BY id LIMIT 100"
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();
        rows.into_iter()
            .map(|r| Message {
                id: r.id,
                kind: Kind::Sale,
                number: r.invoice_no as u64,
                body: r.body,
                attempts: r.attempts as u32,
                due_at: r.due_at as u64,
            })
            .collect()
    }
    async fn delivered(&mut self, id: i64, _status: u16) {
        let _ = sqlx::query!(
            "UPDATE einvoice_outbox SET delivered_at = now() WHERE id = $1",
            id
        )
        .execute(&self.pool)
        .await;
    }
    async fn retry_at(&mut self, id: i64, attempts: u32, at: u64, error: &str) {
        let _ = sqlx::query!(
            "UPDATE einvoice_outbox SET attempts = $2, due_at = $3, last_error = $4 WHERE id = $1",
            id,
            attempts as i32,
            at as i64,
            error
        )
        .execute(&self.pool)
        .await;
    }
    async fn hold(&mut self, id: i64, status: u16, problem: &str) {
        let answer = format!("{status} {problem}");
        let _ = sqlx::query!(
            "UPDATE einvoice_outbox SET held_at = now(), answer = $2 WHERE id = $1",
            id,
            answer
        )
        .execute(&self.pool)
        .await;
    }
}

/// The uplink port: the receiving system's API, each e-invoice signed as it leaves. A delivered e-invoice's answer
/// (the receiver's acknowledgement) is kept by `run`, which sees the reply.
pub struct ReceiverUplink {
    pub client: reqwest::Client,
    pub endpoint: String,
    pub key: SigningKey,
    pub pool: PgPool,
}

impl Uplink for ReceiverUplink {
    async fn send(&mut self, message: &Message) -> Reply {
        let jws = sign(message.body.as_bytes(), &self.key);
        let request = self
            .client
            .post(&self.endpoint)
            .header("content-type", "application/jose")
            .body(jws);
        match request.send().await {
            Ok(response) => {
                let status = response.status().as_u16();
                let body = response.text().await.unwrap_or_default();
                if status == 200 || status == 201 {
                    let _ = sqlx::query!(
                        "UPDATE einvoice_outbox SET answer = $2 WHERE id = $1",
                        message.id,
                        body
                    )
                    .execute(&self.pool)
                    .await;
                }
                Reply::Answered { status, body }
            }
            Err(error) => Reply::NoAnswer(error.without_url().to_string()),
        }
    }
}
// ANCHOR_END: adapters

// ANCHOR: provider
/// As on the till (chapter 4): reqwest is built without a crypto provider, so the program installs ring for
/// rustls before making a client. Features unify across a build (chapter 1), so the reqwest the back office's tests
/// use is this same reqwest: their clients need the provider too, even for plain HTTP, and the tests call this.
pub fn install_crypto_provider() {
    #[expect(
        deprecated,
        reason = "ring lacks post-quantum key exchange, but aws-lc-rs would add a C library to the server's image"
    )]
    let _ = rustls::crypto::ring::default_provider().install_default();
}
// ANCHOR_END: provider

// ANCHOR: run
/// Sends the e-invoice outbox every five seconds, for as long as the server runs.
pub async fn run(pool: PgPool, endpoint: String, key: SigningKey) {
    install_crypto_provider();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .expect("an HTTP client");
    let mut outbox = PgOutbox { pool: pool.clone() };
    let mut uplink = ReceiverUplink {
        client,
        endpoint,
        key,
        pool,
    };
    loop {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let jitter = f64::from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.subsec_nanos())
                % 1_000,
        ) / 1_000.0;
        let round = pos_sync::drain(&mut outbox, &mut uplink, now, || jitter).await;
        if round != pos_sync::Round::default() {
            tracing::info!(
                delivered = round.delivered,
                held = round.held,
                retrying = round.retrying,
                "e-invoices"
            );
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}
// ANCHOR_END: run

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_e_invoice_verifies_and_a_changed_one_doesnt() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let jws = sign(br#"{"invoice":1024,"amount_due":"270.00"}"#, &key);
        assert_eq!(
            verify(&jws, &key.verifying_key()).unwrap(),
            br#"{"invoice":1024,"amount_due":"270.00"}"#
        );

        let (head, rest) = jws.split_once('.').unwrap();
        let (_, signature) = rest.split_once('.').unwrap();
        let changed = format!(
            "{head}.{}.{signature}",
            B64.encode(br#"{"invoice":1024,"amount_due":"170.00"}"#)
        );
        assert!(
            verify(&changed, &key.verifying_key())
                .unwrap_err()
                .contains("doesn't match")
        );
        let other = SigningKey::from_bytes(&[8; 32]);
        assert!(verify(&jws, &other.verifying_key()).is_err());
    }
}
