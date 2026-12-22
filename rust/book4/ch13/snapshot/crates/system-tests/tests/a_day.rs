//! A day at the shop, end to end (Book 4, chapter 9): the real back office (its router, on a real port, on a real
//! Postgres) and a real till (its SQLite store, its outbox and its HTTP uplink), in one test. The till pulls the
//! catalogue, sells while the back office is unreachable, sends when it's back, takes a Z reading, and the books and
//! the reading must agree.
use back_office::{AppState, app, auth, db, releases};
use pos_core::DateTime;
use pos_sync::drain;
use pos_till_lib::store::Store;
use pos_till_lib::sync::{self, HttpUplink, SyncSettings};
use pos_till_lib::till::clock::philippine_time;
use pos_till_lib::till::{BuyerInput, Till};
use sqlx::PgPool;
use std::time::SystemTime;

// ANCHOR: helpers
/// The back office on a port the system chooses (port 0: never "address already in use"), until the test ends.
async fn back_office(pool: PgPool) -> String {
    back_office::einvoice::install_crypto_provider();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let state = AppState {
        pool,
        metrics: None,
        site: "target/site".into(),
    };
    tokio::spawn(axum::serve(listener, app(state)).into_future());
    format!("http://{address}")
}

fn uplink(server: &str, token: &str) -> HttpUplink {
    let settings = SyncSettings {
        server: server.into(),
        name: "till-1".into(),
        token: token.into(),
        send_crash_reports: false,
    };
    HttpUplink::new(settings)
}

/// One sale of the given products, rung up at `at`, saved with its message as the till's checkout does.
async fn sell(store: &Store, products: &[usize], at: &str) -> u64 {
    let mut till = Till::from_parts(store.catalogue().await.unwrap(), 1_024);
    for &p in products {
        till.add(p).unwrap();
    }
    let sale = store.begin_sale(1_024).await.unwrap();
    let at: DateTime = at.parse().unwrap();
    let (invoice, view) = till
        .checkout_numbered(sale.number(), at, &BuyerInput::default(), 32)
        .unwrap();
    let message = serde_json::to_string(&till.sale_message(&invoice, "cash").unwrap()).unwrap();
    sale.save(&invoice, &view.receipt, &message).await.unwrap();
    invoice.number
}
// ANCHOR_END: helpers

// ANCHOR: day
#[sqlx::test(
    migrations = "../back-office/migrations",
    fixtures(path = "../../back-office/src/fixtures", scripts("staff", "products"))
)]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn a_day_at_the_till_reaches_the_books(pool: PgPool) {
    let server = back_office(pool.clone()).await;
    let token = auth::new_till_token(&pool, "Counter 1").await.unwrap();
    let dir = std::env::temp_dir().join(format!("a-day-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(&format!("sqlite://{}", dir.join("till.db").display()))
        .await
        .unwrap();

    // The day happens now, by the real clock: the back office stamps an immediate price change with *its* clock,
    // so a till applying changes "as of" a fixed date in the past would never see it (the first version did).
    let now = philippine_time(SystemTime::now()).to_string();

    // Morning: the manager raises the cappuccino's price; the till pulls the catalogue and applies it.
    db::set_price(&pool, "4801000000016", "160", "ana")
        .await
        .unwrap();
    sync::pull(&store, &uplink(&server, &token)).await.unwrap();
    store.apply_due_changes(now.parse().unwrap()).await.unwrap();

    // The network is down (a port nobody listens on): three sales go into the outbox, nothing is lost.
    for products in [&[0, 4][..], &[1][..], &[0, 0, 2][..]] {
        sell(&store, products, &now).await;
    }
    let mut offline = uplink("http://127.0.0.1:9", &token);
    let round = drain(&mut store.outbox(), &mut offline, 1_000, || 0.0).await;
    assert_eq!((round.delivered, round.retrying), (0, 1));

    // Back online, later: everything is delivered, in order.
    let round = drain(
        &mut store.outbox(),
        &mut uplink(&server, &token),
        2_000,
        || 0.0,
    )
    .await;
    assert_eq!(round.delivered, 3);

    // The till's Z reading and the back office's books tell the same story.
    let (z, _) = store.z_reading(&now, 32).await.unwrap();
    let posted: i64 = sqlx::query_scalar(
        "SELECT sum(amount_due_centavos)::bigint FROM till_sales WHERE till = 'Counter 1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(z.sales, 3);
    assert_eq!(
        z.net.as_centavos(),
        posted,
        "the till's Z reading and the back office's sales differ"
    );
    assert_eq!(
        z.net.to_string(),
        "850.00",
        "160 + 120, 165, 160 + 160 + 85: the new cappuccino price everywhere"
    );
    std::fs::remove_dir_all(dir).ok();
}
// ANCHOR_END: day

// ANCHOR: old_till
/// Book 4, chapter 12: a till older than the back office's minimum keeps its sales until it's updated, and the back
/// office won't raise the minimum past a till it still hears from.
#[sqlx::test(
    migrations = "../back-office/migrations",
    fixtures(path = "../../back-office/src/fixtures", scripts("staff", "products"))
)]
#[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
async fn an_old_till_waits_for_its_update(pool: PgPool) {
    let server = back_office(pool.clone()).await;
    let token = auth::new_till_token(&pool, "Counter 1").await.unwrap();
    let dir = std::env::temp_dir().join(format!("old-till-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(&format!("sqlite://{}", dir.join("till.db").display()))
        .await
        .unwrap();
    let now = philippine_time(SystemTime::now()).to_string();
    let v020 = semver::Version::new(0, 2, 0);

    // The back office requires 0.2.0; no till has reported yet, so nothing stops it.
    releases::set_minimum(&pool, &v020, "test", false)
        .await
        .unwrap();

    // A till still on 0.1.0: its sale waits (426 is "retry", not "hold"); its heartbeat still gets through.
    sync::pull(&store, &uplink(&server, &token)).await.unwrap();
    store.apply_due_changes(now.parse().unwrap()).await.unwrap();
    sell(&store, &[0], &now).await;
    let mut old = uplink(&server, &token).as_version("0.1.0");
    let round = drain(&mut store.outbox(), &mut old, 1_000, || 0.0).await;
    assert_eq!((round.delivered, round.retrying, round.held), (0, 1, 0));
    sync::send_heartbeat(&store, &old, now.parse().unwrap())
        .await
        .unwrap();

    // So the back office knows it's there, and won't raise the minimum past it.
    let refused = releases::set_minimum(&pool, &semver::Version::new(0, 3, 0), "test", false).await;
    assert!(refused.unwrap_err().detail().contains("Counter 1 (0.1.0)"));

    // Updated, the same till sends the waiting sale.
    let round = drain(
        &mut store.outbox(),
        &mut uplink(&server, &token),
        2_000,
        || 0.0,
    )
    .await;
    assert_eq!(round.delivered, 1);
    std::fs::remove_dir_all(dir).ok();
}
// ANCHOR_END: old_till
