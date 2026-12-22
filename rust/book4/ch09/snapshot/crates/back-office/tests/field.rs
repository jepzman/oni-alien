//! Heartbeats and the e-journal's hashes (Book 4, chapter 7), on a real Postgres.
use back_office::field;
use pos_protocol::{Heartbeat, ZSummary};
use sqlx::PgPool;

fn beat(hash: &str) -> Heartbeat {
    let z = ZSummary {
        counter: 1,
        taken_at: "2026-12-15 21:00".into(),
        last_invoice: Some(1_025),
        grand_total: "555.00".into(),
        journal_hash: hash.into(),
    };
    Heartbeat {
        version: "0.1.0".into(),
        clock: "2026-12-15 21:05".into(),
        waiting: 0,
        held: 0,
        catalogue_cursor: 0,
        last_z: Some(z),
    }
}

// ANCHOR: field_test
#[sqlx::test]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn a_changed_journal_hash_is_caught(pool: PgPool) {
    field::heartbeat(&pool, "Counter 1", &beat("aaaa"))
        .await
        .unwrap();
    field::heartbeat(&pool, "Counter 1", &beat("aaaa"))
        .await
        .unwrap(); // the same, a minute later: fine
    let fleet = field::fleet(&pool).await.unwrap();
    assert!(!fleet[0].reasons.iter().any(|r| r.contains("e-journal")));

    field::heartbeat(&pool, "Counter 1", &beat("bbbb"))
        .await
        .unwrap(); // the same Z reading, another hash
    let fleet = field::fleet(&pool).await.unwrap();
    assert_eq!(fleet[0].level, "act");
    assert_eq!(
        fleet[0].reasons[0],
        "the e-journal changed after 1 Z reading(s) were reported"
    );
}
// ANCHOR_END: field_test
