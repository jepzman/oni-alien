//! The review list (Book 4, chapter 6): what a person in the back office should look at about each till. Gaps in its
//! invoice numbers, sales dated in the future (its clock is ahead), and documents the back office refused. Nothing
//! here changes the books: a person decides, and records what they decided.
use serde::Serialize;
use sqlx::PgPool;

use crate::db::Failure;

// ANCHOR: types
#[derive(Debug, Serialize)]
pub struct TillReview {
    pub till: String,
    /// Invoice numbers missing between the lowest and the highest received, as [first, last].
    pub gaps: Vec<[u64; 2]>,
    /// Sales whose time is more than five minutes after the back office's own clock.
    pub ahead: Vec<Ahead>,
    pub refused: Vec<Refusal>,
}

#[derive(Debug, Serialize)]
pub struct Ahead {
    pub invoice: i64,
    pub at: String,
}

#[derive(Debug, Serialize)]
pub struct Refusal {
    pub id: i64,
    pub kind: String,
    pub number: i64,
    pub status: i32,
    pub problem: String,
}
// ANCHOR_END: types

// ANCHOR: record
/// Keeps a document the back office refused, so it shows in the review list as well as in the till's outbox. Called
/// after the refusal, in a transaction of its own: the posting's transaction rolled back.
pub async fn record_refusal(
    pool: &PgPool,
    till: &str,
    kind: &str,
    number: u64,
    body: &str,
    status: u16,
    problem: &str,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO refused_documents (till, kind, number, body, status, problem) VALUES ($1, $2, $3, $4, $5, $6)",
        till,
        kind,
        number as i64,
        body,
        i32::from(status),
        problem,
    )
    .execute(pool)
    .await?;
    Ok(())
}
// ANCHOR_END: record

// ANCHOR: review
/// Every till with something to look at.
pub async fn review(pool: &PgPool) -> Result<Vec<TillReview>, Failure> {
    let tills = sqlx::query_scalar!(
        r#"SELECT till AS "till!" FROM till_sales
           UNION SELECT till FROM refused_documents WHERE resolved_at IS NULL
           ORDER BY 1"#
    )
    .fetch_all(pool)
    .await?;
    let mut out = Vec::new();
    for till in tills {
        let numbers: Vec<u64> =
            sqlx::query_scalar!("SELECT invoice_no FROM till_sales WHERE till = $1", till)
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(|n| n as u64)
                .collect();
        let ahead = sqlx::query_as!(
            Ahead,
            r#"SELECT invoice_no AS invoice, document::jsonb ->> 'at' AS "at!" FROM till_sales
               WHERE till = $1
                 AND document::jsonb ->> 'at'
                     > to_char((now() + interval '5 minutes') AT TIME ZONE 'Asia/Manila', 'YYYY-MM-DD HH24:MI')
               ORDER BY invoice_no"#,
            till
        )
        .fetch_all(pool)
        .await?;
        let refused = sqlx::query_as!(
            Refusal,
            "SELECT id, kind, number, status, problem FROM refused_documents
             WHERE till = $1 AND resolved_at IS NULL ORDER BY id",
            till
        )
        .fetch_all(pool)
        .await?;
        let gaps = pos_sync::review::gaps(&numbers)
            .into_iter()
            .map(|(a, b)| [a, b])
            .collect();
        out.push(TillReview {
            till,
            gaps,
            ahead,
            refused,
        });
    }
    Ok(out
        .into_iter()
        .filter(|t| !t.gaps.is_empty() || !t.ahead.is_empty() || !t.refused.is_empty())
        .collect())
}

/// A person's decision about a refused document: recorded, with their name and a note, and off the list.
pub async fn resolve(pool: &PgPool, id: i64, note: &str, actor: &str) -> Result<bool, Failure> {
    let updated = sqlx::query!(
        "UPDATE refused_documents SET resolved_at = now(), resolved_by = $2, note = $3
         WHERE id = $1 AND resolved_at IS NULL",
        id,
        actor,
        note
    )
    .execute(pool)
    .await?
    .rows_affected();
    Ok(updated == 1)
}
// ANCHOR_END: review
