//! The tills in the field (Book 4, chapter 7): heartbeats, the e-journal hashes they carry, crash reports, and the
//! fleet list a manager reads. The verdict for each till is pos-sync's `field::health`; this reads and writes.
use pos_protocol::{CrashReport, Heartbeat};
use pos_sync::field::{Level, Observed, health};
use serde::Serialize;
use sqlx::PgPool;

use crate::db::Failure;

// ANCHOR: heartbeat
/// Keeps a till's heartbeat: its status replaces the last one, and its last Z reading's journal hash is kept the
/// first time and compared every time after. A different hash for the same Z reading means the journal up to that
/// reading was rewritten on the till, however consistently its own hashes were recomputed.
pub async fn heartbeat(pool: &PgPool, till: &str, beat: &Heartbeat) -> Result<(), Failure> {
    let mut tx = pool.begin().await?;
    sqlx::query!(
        "INSERT INTO till_status (till, version, till_clock, skew_seconds, waiting, held, catalogue_cursor)
         VALUES ($1, $2, $3, EXTRACT(EPOCH FROM (($3 || ' Asia/Manila')::timestamptz - now()))::int, $4, $5, $6)
         ON CONFLICT (till) DO UPDATE SET version = $2, till_clock = $3, skew_seconds = EXCLUDED.skew_seconds,
             waiting = $4, held = $5, catalogue_cursor = $6, last_seen_at = now()",
        till,
        beat.version,
        beat.clock,
        beat.waiting as i32,
        beat.held as i32,
        beat.catalogue_cursor,
    )
    .execute(&mut *tx)
    .await?;
    if let Some(z) = &beat.last_z {
        sqlx::query!(
            "INSERT INTO journal_heads (till, z_counter, taken_at, hash) VALUES ($1, $2, $3, $4)
             ON CONFLICT DO NOTHING",
            till,
            z.counter as i64,
            z.taken_at,
            z.journal_hash,
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO journal_mismatches (till, z_counter, reported_hash)
             SELECT $1, $2, $3 FROM journal_heads
             WHERE till = $1 AND z_counter = $2 AND hash <> $3
             ON CONFLICT DO NOTHING",
            till,
            z.counter as i64,
            z.journal_hash,
        )
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}
// ANCHOR_END: heartbeat

pub async fn crash_report(pool: &PgPool, till: &str, report: &CrashReport) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO crash_reports (till, version, report) VALUES ($1, $2, $3)",
        till,
        report.version,
        report.report
    )
    .execute(pool)
    .await?;
    Ok(())
}

// ANCHOR: fleet
#[derive(Debug, Serialize)]
pub struct TillHealth {
    pub till: String,
    pub version: String,
    pub level: &'static str,
    pub reasons: Vec<String>,
    pub seen_seconds_ago: i64,
}

/// Every till that has sent a heartbeat, most urgent first.
pub async fn fleet(pool: &PgPool) -> Result<Vec<TillHealth>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT s.till, s.version, s.skew_seconds, s.waiting, s.held,
                  EXTRACT(EPOCH FROM now() - s.last_seen_at)::bigint AS "seen!",
                  (SELECT COALESCE(MAX(seq), 0) FROM catalogue_changes) - s.catalogue_cursor AS "behind!",
                  (SELECT count(*) FROM journal_mismatches m WHERE m.till = s.till) AS "mismatches!",
                  (SELECT count(*) FROM crash_reports c
                   WHERE c.till = s.till AND c.received_at > now() - interval '7 days') AS "crashes!"
           FROM till_status s ORDER BY s.till"#
    )
    .fetch_all(pool)
    .await?;
    let mut out: Vec<(Level, TillHealth)> = rows
        .into_iter()
        .map(|r| {
            let observed = Observed {
                seen_seconds_ago: r.seen,
                skew_seconds: i64::from(r.skew_seconds),
                waiting: r.waiting as u32,
                held: r.held as u32,
                feed_behind: r.behind,
                journal_mismatches: r.mismatches as u32,
                crashes: r.crashes as u32,
            };
            let (level, reasons) = health(&observed);
            let name = match level {
                Level::Fine => "fine",
                Level::Look => "look",
                Level::Act => "act",
            };
            (
                level,
                TillHealth {
                    till: r.till,
                    version: r.version,
                    level: name,
                    reasons,
                    seen_seconds_ago: r.seen,
                },
            )
        })
        .collect();
    out.sort_by_key(|(level, _)| std::cmp::Reverse(*level));
    Ok(out.into_iter().map(|(_, t)| t).collect())
}
// ANCHOR_END: fleet
