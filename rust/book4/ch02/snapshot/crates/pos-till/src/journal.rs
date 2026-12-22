//! The electronic journal (Book 2, chapter 15): every invoice, void and Z reading, as issued, in one append-only
//! table, each entry chained to the one before by a SHA-256 hash, so a change anywhere shows.
use sha2::{Digest, Sha256};
use sqlx::sqlite::SqliteConnection;

// ANCHOR: hash
/// The hash before the first entry.
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// An entry's hash covers the previous entry's hash, so changing any entry changes every hash after it.
pub fn entry_hash(prev_hash: &str, seq: i64, at: &str, kind: &str, document: &str) -> String {
    let mut h = Sha256::new();
    for field in [prev_hash, &seq.to_string(), at, kind, document] {
        h.update((field.len() as u64).to_be_bytes()); // each field's length first: no two entries hash alike
        h.update(field.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
// ANCHOR_END: hash

// ANCHOR: append
/// Adds a document to the journal. Called inside the transaction that saves the sale, void or reading, so the
/// document and its journal entry are saved together or not at all.
pub async fn append(
    conn: &mut SqliteConnection,
    at: &str,
    kind: &str,
    document: &str,
) -> Result<(), sqlx::Error> {
    let last: Option<(i64, String)> =
        sqlx::query_as("SELECT seq, hash FROM journal ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&mut *conn)
            .await?;
    let (seq, prev_hash) = last.map_or((1, GENESIS.to_string()), |(s, h)| (s + 1, h));
    let hash = entry_hash(&prev_hash, seq, at, kind, document);
    sqlx::query("INSERT INTO journal VALUES (?, ?, ?, ?, ?, ?)")
        .bind(seq)
        .bind(at)
        .bind(kind)
        .bind(document)
        .bind(&prev_hash)
        .bind(&hash)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
// ANCHOR_END: append

// ANCHOR: verify
/// What a check of the journal found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// Every entry's hash is right and chains to the one before.
    Intact { entries: i64 },
    /// The first entry whose hash or link doesn't match: it, or something before it, was changed or removed.
    BrokenAt { seq: i64 },
}

/// Recomputes every hash from the start.
pub async fn verify(conn: &mut SqliteConnection) -> Result<Check, sqlx::Error> {
    let rows: Vec<(i64, String, String, String, String, String)> =
        sqlx::query_as("SELECT seq, at, kind, document, prev_hash, hash FROM journal ORDER BY seq")
            .fetch_all(&mut *conn)
            .await?;
    let mut expected_prev = GENESIS.to_string();
    for (n, (seq, at, kind, document, prev_hash, hash)) in rows.iter().enumerate() {
        let in_order = *seq == n as i64 + 1;
        if !in_order
            || *prev_hash != expected_prev
            || *hash != entry_hash(prev_hash, *seq, at, kind, document)
        {
            return Ok(Check::BrokenAt { seq: n as i64 + 1 });
        }
        expected_prev = hash.clone();
    }
    Ok(Check::Intact {
        entries: rows.len() as i64,
    })
}
// ANCHOR_END: verify
