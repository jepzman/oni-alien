//! The till's side of sending sales to the back office (Book 4, chapter 4): the two adapters pos-sync's ports need,
//! the SQLite outbox and HTTP, and the background task that drains one into the other.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::sync::Arc;

use pos_core::Line;
use std::path::{Path, PathBuf};

use pos_protocol::{CatalogueChanges, CrashReport, Heartbeat};
use pos_sync::{Kind, Message, Outbox, Reply, Uplink};
use pos_till_logic::clock::Clock;

use crate::store::Store;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use sqlx::sqlite::SqlitePool;

// ANCHOR: settings
/// Where the till sends its sales, from the "sync" part of settings.json. Without it the till keeps every sale in
/// its outbox, as it would without a network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncSettings {
    /// The back office's address, such as "https://office.kapetinapay.example".
    pub server: String,
    /// The till's name in request ids: "till-1".
    pub name: String,
    /// The till token the back office issued (Book 3, chapter 5). It lives in the till's own config folder, which
    /// only the till's user account can read.
    pub token: String,
    /// Whether the shop agreed to send crash reports to its back office (Book 2, chapter 20): off unless the shop
    /// turns it on, and the reports stay in the log folder, readable, either way.
    #[serde(default)]
    pub send_crash_reports: bool,
}
// ANCHOR_END: settings

// ANCHOR: sqlite
/// The outbox port, on the till's database.
#[derive(Clone)]
pub struct SqliteOutbox {
    pub(crate) pool: SqlitePool,
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Sale => "sale",
        Kind::Refund => "refund",
    }
}

impl SqliteOutbox {
    /// The database, for `describe`.
    pub fn pool_ref(&self) -> &SqlitePool {
        &self.pool
    }
}

impl Outbox for SqliteOutbox {
    async fn waiting(&mut self) -> Vec<Message> {
        let rows = sqlx::query(
            "SELECT id, kind, number, body, attempts, due_at FROM outbox
             WHERE delivered_at IS NULL AND held_at IS NULL ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default(); // a database error now means "nothing to send this round"
        rows.iter()
            .map(|row| Message {
                id: row.get(0),
                kind: if row.get::<String, _>(1) == "refund" {
                    Kind::Refund
                } else {
                    Kind::Sale
                },
                number: row.get::<i64, _>(2) as u64,
                body: row.get(3),
                attempts: row.get::<i64, _>(4) as u32,
                due_at: row.get::<i64, _>(5) as u64,
            })
            .collect()
    }

    async fn delivered(&mut self, id: i64, status: u16) {
        let _ = sqlx::query(
            "UPDATE outbox SET delivered_at = datetime('now'), answer = ? WHERE id = ?",
        )
        .bind(status.to_string())
        .bind(id)
        .execute(&self.pool)
        .await;
    }

    async fn retry_at(&mut self, id: i64, attempts: u32, at: u64, error: &str) {
        let _ =
            sqlx::query("UPDATE outbox SET attempts = ?, due_at = ?, last_error = ? WHERE id = ?")
                .bind(attempts as i64)
                .bind(at as i64)
                .bind(error)
                .bind(id)
                .execute(&self.pool)
                .await;
    }

    async fn hold(&mut self, id: i64, status: u16, problem: &str) {
        let _ = sqlx::query("UPDATE outbox SET held_at = datetime('now'), answer = ? WHERE id = ?")
            .bind(format!("{status} {problem}"))
            .bind(id)
            .execute(&self.pool)
            .await;
    }
}
// ANCHOR_END: sqlite

/// One line per outbox row, for the session and for support: number, state, attempts.
pub async fn describe(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT kind, number, attempts,
                CASE WHEN delivered_at IS NOT NULL THEN 'delivered (' || answer || ')'
                     WHEN resolved_at IS NOT NULL THEN 'resolved: ' || resolution
                     WHEN held_at IS NOT NULL THEN 'held: ' || substr(answer, 1, 3)
                     ELSE 'waiting' || COALESCE(': ' || last_error, '') END
         FROM outbox ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let (kind, number, attempts, state): (String, i64, i64, String) =
                (r.get(0), r.get(1), r.get(2), r.get(3));
            format!("{kind} {number:010}  attempts {attempts}  {state}")
        })
        .collect())
}

// ANCHOR: http
/// The uplink port, over HTTP to the back office.
pub struct HttpUplink {
    client: reqwest::Client,
    settings: SyncSettings,
    /// Sent with every request (Book 4, chapter 12), so the back office can refuse sales from a till too old.
    version: String,
}

impl HttpUplink {
    pub fn new(settings: SyncSettings) -> HttpUplink {
        // reqwest is built without a crypto provider (as the updater plugin builds it), and rustls refuses to make
        // a TLS connection until the program installs one; installing it twice is harmless.
        #[expect(
            deprecated,
            reason = "ring lacks post-quantum key exchange, but it's what the updater already compiles; aws-lc-rs \
                      would add a C library to every till build"
        )]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let builder = reqwest::Client::builder().timeout(Duration::from_secs(15)); // a request that hangs failed
        #[cfg(target_os = "android")]
        let builder = builder.tls_backend_preconfigured(android_tls());
        let client = builder.build().expect("an HTTP client");
        HttpUplink {
            client,
            settings,
            version: crate::VERSION.into(),
        }
    }

    // ANCHOR: as_version
    /// The same uplink, saying it's another version: for tests and the book's sessions, which play an older till.
    pub fn as_version(mut self, version: &str) -> HttpUplink {
        self.version = version.into();
        self
    }
    // ANCHOR_END: as_version
}

impl Uplink for HttpUplink {
    async fn send(&mut self, message: &Message) -> Reply {
        let s = &self.settings;
        let request = self
            .client
            .post(format!(
                "{}{}",
                s.server.trim_end_matches('/'),
                message.kind.path()
            ))
            .bearer_auth(&s.token)
            .header("till-version", self.version.as_str())
            .header("content-type", "application/json")
            // The same id in the till's log and the back office's (Book 3, chapter 7): till-1-sale-1025.
            .header(
                "x-request-id",
                format!("{}-{}-{}", s.name, kind_name(message.kind), message.number),
            )
            .body(message.body.clone());
        match request.send().await {
            Ok(response) => {
                let status = response.status().as_u16();
                Reply::Answered {
                    status,
                    body: response.text().await.unwrap_or_default(),
                }
            }
            Err(error) => Reply::NoAnswer(error.without_url().to_string()),
        }
    }
}
// ANCHOR_END: http

// ANCHOR: android_tls
/// On Android: TLS with Mozilla's root certificates, compiled in (Book 4, chapter 10). reqwest's default asks the
/// platform, which on Android means initialising rustls-platform-verifier through JNI with a Java component.
#[cfg(target_os = "android")]
fn android_tls() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[expect(deprecated, reason = "ring, as everywhere in the till (chapter 4)")]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("ring supports TLS 1.2 and 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth()
}
// ANCHOR_END: android_tls

// ANCHOR: pull
impl HttpUplink {
    /// One page of the catalogue feed, after the change numbered `after`.
    pub async fn changes(&self, after: i64) -> Result<CatalogueChanges, String> {
        let s = &self.settings;
        let response = self
            .client
            .get(format!(
                "{}/v1/catalogue/changes?after={after}",
                s.server.trim_end_matches('/')
            ))
            .bearer_auth(&s.token)
            .header("till-version", self.version.as_str())
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;
        if response.status() != reqwest::StatusCode::OK {
            return Err(format!(
                "the catalogue feed answered {}",
                response.status().as_u16()
            ));
        }
        let body = response.text().await.map_err(|e| e.to_string())?;
        serde_json::from_str(&body).map_err(|e| format!("the catalogue feed sent {e}"))
    }
}

/// Pulls every change after the till's cursor, a page at a time, and keeps them; returns how many it got.
pub async fn pull(store: &Store, uplink: &HttpUplink) -> Result<usize, String> {
    let mut total = 0;
    loop {
        let after = store.catalogue_cursor().await.map_err(|e| e.to_string())?;
        let page = uplink.changes(after).await?;
        if page.changes.is_empty() {
            return Ok(total);
        }
        total += page.changes.len();
        store
            .record_changes(&page.changes)
            .await
            .map_err(|e| e.to_string())?;
    }
}
// ANCHOR_END: pull

// ANCHOR: field
impl HttpUplink {
    /// POSTs a JSON body to the back office and returns the status.
    pub async fn post(&self, path: &str, body: String) -> Result<u16, String> {
        let s = &self.settings;
        let response = self
            .client
            .post(format!("{}{path}", s.server.trim_end_matches('/')))
            .bearer_auth(&s.token)
            .header("till-version", self.version.as_str())
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;
        Ok(response.status().as_u16())
    }
}

/// Tells the back office how this till is doing (Book 4, chapter 7).
pub async fn send_heartbeat(
    store: &Store,
    uplink: &HttpUplink,
    now: pos_core::DateTime,
) -> Result<u16, String> {
    let (waiting, held, catalogue_cursor, last_z) =
        store.heartbeat_facts().await.map_err(|e| e.to_string())?;
    let beat = Heartbeat {
        // The version the requests' header says, from one place (Book 4, chapter 12: the two once disagreed).
        version: uplink.version.clone(),
        clock: now.to_string(),
        waiting,
        held,
        catalogue_cursor,
        last_z,
    };
    uplink
        .post(
            "/v1/heartbeats",
            serde_json::to_string(&beat).expect("a heartbeat serializes"),
        )
        .await
}

/// Sends the crash reports in `log_dir` that haven't been sent, if the shop agreed; each sent one is renamed
/// with ".sent" on the end, and stays. Returns how many were sent.
pub async fn send_crash_reports(log_dir: &Path, uplink: &HttpUplink) -> Result<usize, String> {
    if !uplink.settings.send_crash_reports {
        return Ok(0); // no consent, nothing leaves the till
    }
    let mut sent = 0;
    let mut files: Vec<_> = std::fs::read_dir(log_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .collect();
    files.sort();
    for path in files {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if !name.starts_with("crash-") || name.ends_with(".sent") {
            continue;
        }
        let report = CrashReport {
            version: crate::VERSION.into(),
            report: std::fs::read_to_string(&path).map_err(|e| e.to_string())?,
        };
        let status = uplink
            .post(
                "/v1/crash-reports",
                serde_json::to_string(&report).expect("a report serializes"),
            )
            .await?;
        if status == 201 {
            std::fs::rename(&path, log_dir.join(format!("{name}.sent")))
                .map_err(|e| e.to_string())?;
            sent += 1;
        }
    }
    Ok(sent)
}
// ANCHOR_END: field

// ANCHOR: task
/// Unix seconds now: retry times are about elapsed time, so they use the machine's clock, never the fixed
/// demonstration clock that dates invoices (chapter 2).
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A number from 0 to 1 for the backoff's jitter: the clock's nanoseconds. Enough to spread tills apart; nothing
/// depends on it being unpredictable.
pub fn jitter() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    f64::from(nanos % 1_000) / 1_000.0
}

/// Every 10 seconds, for as long as the till runs: drains the outbox, pulls the catalogue's changes, and applies
/// those due by the till's clock (chapter 2's, which dates invoices: a price takes effect at the time of sale),
/// handing the new catalogue to `refresh` when it changed.
pub async fn run(
    store: Store,
    mut uplink: HttpUplink,
    clock: Arc<dyn Clock>,
    log_dir: PathBuf,
    refresh: impl Fn(Vec<(String, Line)>) + Send + 'static,
) {
    let mut outbox = store.outbox();
    let mut tick: u64 = 0;
    loop {
        // Book 4, chapter 7: a heartbeat, and any crash reports the shop agreed to send, about once a minute.
        if tick.is_multiple_of(6) {
            if let Err(error) = send_heartbeat(&store, &uplink, clock.now()).await {
                log::debug!("heartbeat: not sent: {error}");
            }
            if let Err(error) = send_crash_reports(&log_dir, &uplink).await {
                log::debug!("crash reports: not sent: {error}");
            }
        }
        let round = pos_sync::drain(&mut outbox, &mut uplink, unix_now(), jitter).await;
        if round != pos_sync::Round::default() {
            log::info!(
                "outbox: {} delivered, {} held, {} to retry",
                round.delivered,
                round.held,
                round.retrying
            );
        }
        if let Err(error) = pull(&store, &uplink).await {
            log::debug!("catalogue: not pulled this time: {error}"); // offline is normal
        }
        match store.apply_due_changes(clock.now()).await {
            Ok(applied) if !applied.is_empty() => {
                log::info!("catalogue: {} change(s) applied", applied.len());
                if let Ok(catalogue) = store.catalogue().await {
                    refresh(catalogue);
                }
            }
            Ok(_) => {}
            Err(error) => log::warn!("catalogue: changes not applied: {error}"),
        }
        tokio::time::sleep(Duration::from_secs(10)).await;
        tick = tick.wrapping_add(1);
    }
}
// ANCHOR_END: task
