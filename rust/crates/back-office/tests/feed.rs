//! The catalogue feed (Book 4, chapter 5), on a real Postgres: every change in order, scheduled prices included.
use back_office::db;
use sqlx::PgPool;

// ANCHOR: feed_test
#[sqlx::test(fixtures(path = "../src/fixtures", scripts("staff", "products")))]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn every_change_reaches_the_feed_in_order(pool: PgPool) {
    let all = db::catalogue_changes(&pool, 0, 100).await.unwrap();
    assert_eq!(
        all.len(),
        6,
        "the fixture's six products, as they were added"
    );
    let last = all.last().unwrap().seq;

    db::set_price(&pool, "4801000000016", "160", "ana")
        .await
        .unwrap();
    db::schedule_price(&pool, "4801000000030", "90", "2030-01-01 06:00", "ana")
        .await
        .unwrap();
    let new = db::catalogue_changes(&pool, last, 100).await.unwrap();
    let seen: Vec<_> = new
        .iter()
        .map(|c| (c.barcode.as_str(), c.price.as_str(), c.from.as_str()))
        .collect();
    assert_eq!(seen[1], ("4801000000030", "90.00", "2030-01-01 06:00"));
    assert_eq!((seen[0].0, seen[0].1), ("4801000000016", "160.00"));
    assert!(new[0].seq < new[1].seq);

    // Not due yet: the back office's own price stays until 2030.
    assert_eq!(db::apply_scheduled_prices(&pool).await.unwrap(), 0);
    let ensaymada = db::get(&pool, "4801000000030").await.unwrap().unwrap();
    assert_eq!(ensaymada.price, "85.00");
    // Nothing after the last change: the till is up to date.
    assert!(
        db::catalogue_changes(&pool, new[1].seq, 100)
            .await
            .unwrap()
            .is_empty()
    );
}
// ANCHOR_END: feed_test
