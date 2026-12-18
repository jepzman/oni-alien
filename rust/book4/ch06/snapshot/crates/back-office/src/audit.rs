//! The audit trail (chapter 19). The database writes it (migrations/0008_audit.sql): a trigger on every table that
//! matters records each change, with who made it and the row before and after, chained by SHA-256. The application
//! only says who it's acting for, and can check the chain.
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Transaction};

use crate::db::Failure;

// ANCHOR: act_as
/// Names the person (or till) this transaction acts for. The audit trigger reads it; it lasts until the transaction
/// ends, so it can't leak into another request on the same pooled connection.
pub async fn act_as(tx: &mut Transaction<'_, Postgres>, actor: &str) -> Result<(), Failure> {
    sqlx::query("SELECT set_config('app.actor', $1, true)")
        .bind(actor)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
// ANCHOR_END: act_as

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Change {
    pub id: i64,
    pub at: String,
    pub actor: String,
    pub action: String,
    pub subject: String,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_row: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_row: Option<String>,
}

/// The latest changes, newest last.
pub async fn trail(pool: &PgPool, limit: i64) -> Result<Vec<Change>, Failure> {
    let mut rows = sqlx::query_as!(
        Change,
        r#"SELECT id, to_char(at AT TIME ZONE 'Asia/Manila', 'YYYY-MM-DD HH24:MI:SS') AS "at!", actor, action,
                  subject, key, old_row, new_row
           FROM audit_log ORDER BY id DESC LIMIT $1"#,
        limit
    )
    .fetch_all(pool)
    .await?;
    rows.reverse();
    Ok(rows)
}

// ANCHOR: verify
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Verification {
    pub changes: i64,
    pub intact: bool,
    /// The first change whose hash doesn't follow from its fields and the change before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_broken: Option<i64>,
}

/// The hash the trigger computes, in Rust: SHA-256 over the previous hash and the change's fields, separated by
/// the unit separator character, in hex.
pub fn hash(prev: &str, fields: [&str; 6]) -> String {
    let mut text = String::from(prev);
    for field in fields {
        text.push('\u{1f}');
        text.push_str(field);
    }
    hex::encode(Sha256::digest(text.as_bytes()))
}

/// Walks the whole trail: each change must name the hash before it and hash to its own. An edit made with the
/// trigger switched off, or a deleted row, breaks the chain from that point on.
pub async fn verify(pool: &PgPool) -> Result<Verification, Failure> {
    let rows = sqlx::query!(
        "SELECT id, actor, action, subject, key, old_row, new_row, prev_hash, hash FROM audit_log ORDER BY id"
    )
    .fetch_all(pool)
    .await?;
    let mut prev = "0".repeat(64);
    let mut first_broken = None;
    for r in &rows {
        let fields = [
            r.actor.as_str(),
            r.action.as_str(),
            r.subject.as_str(),
            r.key.as_str(),
            r.old_row.as_deref().unwrap_or(""),
            r.new_row.as_deref().unwrap_or(""),
        ];
        if r.prev_hash != prev || r.hash != hash(&prev, fields) {
            first_broken = Some(r.id);
            break;
        }
        prev = r.hash.clone();
    }
    Ok(Verification {
        changes: rows.len() as i64,
        intact: first_broken.is_none(),
        first_broken,
    })
}
// ANCHOR_END: verify

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    // ANCHOR: tests
    #[sqlx::test(fixtures(path = "fixtures", scripts("products")))]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn the_trail_names_who_and_shows_tampering(pool: PgPool) {
        crate::db::set_price(&pool, "4801000000016", "155", "ana")
            .await
            .unwrap();
        let last = trail(&pool, 1).await.unwrap().pop().unwrap();
        assert_eq!(
            (last.actor.as_str(), last.action.as_str(), last.key.as_str()),
            ("ana", "UPDATE", "4801000000016")
        );
        assert!(last.old_row.unwrap().contains("\"price_centavos\": 15000"));
        // Rust's hash agrees with the trigger's, row after row.
        assert!(verify(&pool).await.unwrap().intact);

        // Someone with the power to switch the trigger off rewrites who did it.
        sqlx::raw_sql(
            "ALTER TABLE audit_log DISABLE TRIGGER audit_log_append_only;
             UPDATE audit_log SET actor = 'olive' WHERE actor = 'ana';
             ALTER TABLE audit_log ENABLE TRIGGER audit_log_append_only;",
        )
        .execute(&pool)
        .await
        .unwrap();
        let check = verify(&pool).await.unwrap();
        assert_eq!((check.intact, check.first_broken), (false, Some(last.id)));
    }
    // ANCHOR_END: tests
}
