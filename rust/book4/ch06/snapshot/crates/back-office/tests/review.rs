//! The review list (Book 4, chapter 6), on a real Postgres: a gap, a sale from the future, a refusal and its
//! resolution, with sales made by the till's own code.
use back_office::{posting, review};
use pos_core::DateTime;
use pos_till_logic::{BuyerInput, Till};
use sqlx::PgPool;

/// The till's sale number `number`, rung up at `at`, as it would send it.
fn sale(number: u64, at: &str) -> pos_protocol::Sale {
    let mut till = Till::new();
    till.add(0).unwrap();
    let at: DateTime = at.parse().unwrap();
    let (invoice, _) = till
        .checkout_numbered(number, at, &BuyerInput::default(), 32)
        .unwrap();
    till.sale_message(&invoice, "cash").unwrap()
}

// ANCHOR: review_test
#[sqlx::test(fixtures(path = "../src/fixtures", scripts("staff", "products")))]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn the_review_list_shows_gaps_the_future_and_refusals(pool: PgPool) {
    for (number, at) in [
        (1_024, "2026-12-15 09:42"),
        (1_026, "2026-12-15 09:50"),
        (1_027, "2031-01-01 09:00"),
    ] {
        posting::post_sale(&pool, "Counter 1", sale(number, at))
            .await
            .unwrap();
    }
    review::record_refusal(
        &pool,
        "Counter 1",
        "sale",
        1_025,
        "{}",
        422,
        "amount_due: the till charged 1.00",
    )
    .await
    .unwrap();

    let list = review::review(&pool).await.unwrap();
    assert_eq!(list.len(), 1);
    let counter = &list[0];
    assert_eq!(counter.gaps, [[1_025, 1_025]]);
    assert_eq!(
        counter.ahead.iter().map(|a| a.invoice).collect::<Vec<_>>(),
        [1_027]
    );
    assert_eq!(
        (counter.refused[0].number, counter.refused[0].status),
        (1_025, 422)
    );

    assert!(
        review::resolve(&pool, counter.refused[0].id, "re-rung as 1028", "ana")
            .await
            .unwrap()
    );
    assert!(
        !review::resolve(&pool, counter.refused[0].id, "again", "ana")
            .await
            .unwrap(),
        "only once"
    );
    assert!(review::review(&pool).await.unwrap()[0].refused.is_empty());
}
// ANCHOR_END: review_test
