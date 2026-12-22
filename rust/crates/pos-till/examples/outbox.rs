//! The till's outbox without its window (Book 4, chapter 4): the real store, the real till logic and the real HTTP
//! uplink, driven from the command line, so a terminal session can show what the background task does.
//!     cargo run -p pos-till --example outbox -- till.db sell 3
//!     cargo run -p pos-till --example outbox -- till.db send http://127.0.0.1:3000 "$(cat till.token)"
//!     cargo run -p pos-till --example outbox -- till.db status
//! `forget N` marks a delivered sale as waiting again, as if the back office's answer had been lost; `tamper N`
//! changes a waiting sale's amount, as a bug would. Chapter 5 adds the catalogue's direction:
//!     ... till.db pull http://127.0.0.1:3000 "$(cat till.token)" "2026-12-18 12:00"   (pull, then apply what's due)
//!     ... till.db apply "2030-01-01 06:00"                                         (apply what's due, offline)
//! Chapter 6: `sell N "2031-01-01 09:00"` dates the sales as a till with a wrong clock would; `resolve N "note"`
//! records a person's decision about a held sale.
use pos_core::sample::at;
use pos_sync::drain;
use pos_till_lib::store::Store;
use pos_till_lib::sync::{self, HttpUplink, SyncSettings};
use pos_till_lib::till::clock::philippine_time;
use pos_till_lib::till::{BuyerInput, Till};
use pos_till_lib::{VERSION, diagnostics, journal};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let store = Store::open(&format!("sqlite://{}", args[0]))
        .await
        .expect("the till's database");
    match args[1..] {
        ["sell", n] | ["sell", n, _] => {
            // an optional time for every sale, as from a till whose clock is wrong (chapter 6)
            let fixed: Option<pos_core::DateTime> = args.get(3).map(|t| t.parse().expect("a time"));
            for i in 0..n.parse::<usize>().expect("a number of sales") {
                let catalogue = store.catalogue().await.expect("the catalogue");
                let next = store.next_invoice_number(1_024).await.expect("a number");
                let mut till = Till::from_parts(catalogue, next);
                till.add(i % 4).unwrap();
                till.add(4).unwrap();
                let sale = store.begin_sale(1_024).await.expect("the write lock");
                let (invoice, view) = till
                    .checkout_numbered(
                        sale.number(),
                        fixed.unwrap_or(at(9, 42 + i as u8)),
                        &BuyerInput::default(),
                        32,
                    )
                    .expect("an invoice");
                let message =
                    serde_json::to_string(&till.sale_message(&invoice, "cash").unwrap()).unwrap();
                sale.save(&invoice, &view.receipt, &message)
                    .await
                    .expect("saved");
                println!("sold {}  {}", invoice.number_text(), view.total);
            }
        }
        ["send", server, token] => {
            let settings = SyncSettings {
                server: server.into(),
                name: "till-1".into(),
                token: token.into(),
                send_crash_reports: false,
            };
            let (mut outbox, mut uplink) = (store.outbox(), uplink_for(settings));
            // a fixed jitter, so the output is the same each time
            let round = drain(&mut outbox, &mut uplink, sync::unix_now(), || 0.5).await;
            println!("{round:?}");
        }
        ["status"] => {}
        ["pull", server, token, now] => {
            let settings = SyncSettings {
                server: server.into(),
                name: "till-1".into(),
                token: token.into(),
                send_crash_reports: false,
            };
            let pulled = sync::pull(&store, &uplink_for(settings))
                .await
                .expect("the feed");
            println!(
                "pulled {pulled} change(s); cursor {}",
                store.catalogue_cursor().await.unwrap()
            );
            return apply(&store, now).await;
        }
        ["apply", now] => return apply(&store, now).await,
        // Chapter 7: the tills in the field.
        ["z", at] => {
            let (reading, _) = store.z_reading(at, 32).await.expect("a Z reading");
            println!(
                "Z reading {} taken at {at}; journal {}",
                reading.z_counter,
                reading.journal_hash.unwrap_or_default()
            );
            return;
        }
        ["heartbeat", server, token] => {
            let settings = SyncSettings {
                server: server.into(),
                name: "till-1".into(),
                token: token.into(),
                send_crash_reports: false,
            };
            let now = philippine_time(std::time::SystemTime::now());
            let status = sync::send_heartbeat(&store, &uplink_for(settings), now)
                .await
                .expect("sent");
            println!("heartbeat: {status}");
            return;
        }
        ["verify"] => {
            println!("{:?}", store.verify_journal().await.expect("the journal"));
            return;
        }
        ["rewrite-journal", seq, from, to] => {
            return rewrite_journal(args[0], seq.parse().unwrap(), from, to).await;
        }
        ["crash", dir] => {
            let report = diagnostics::crash_report(
                VERSION,
                "2026-12-18 10:40",
                "the printer went away",
                "src/hardware.rs:91:14",
                "(backtrace)",
            );
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(
                std::path::Path::new(dir).join("crash-2026-12-18-10-40.txt"),
                report,
            )
            .unwrap();
            println!("wrote {dir}/crash-2026-12-18-10-40.txt");
            return;
        }
        ["send-crashes", dir, server, token, consent] => {
            let settings = SyncSettings {
                server: server.into(),
                name: "till-1".into(),
                token: token.into(),
                send_crash_reports: consent == "yes",
            };
            let sent = sync::send_crash_reports(std::path::Path::new(dir), &uplink_for(settings))
                .await
                .expect("sent");
            println!("sent {sent} crash report(s)");
            return;
        }
        ["resolve", n, note] => {
            let done = store
                .resolve_held(n.parse().unwrap(), note)
                .await
                .expect("updated");
            println!(
                "{}",
                if done {
                    "resolved"
                } else {
                    "not held: nothing to resolve"
                }
            );
        }
        ["forget", n] => store
            .outbox_forget(n.parse().unwrap())
            .await
            .expect("updated"),
        ["tamper", n] => store
            .outbox_tamper(n.parse().unwrap())
            .await
            .expect("updated"),
        _ => panic!("usage: see the top of examples/outbox.rs"),
    }
    for line in sync::describe(store.outbox().pool_ref())
        .await
        .expect("the outbox")
    {
        println!("  {line}");
    }
}

/// Applies the changes due at `now` ("now": the machine's time in the Philippines) and shows the catalogue.
async fn apply(store: &Store, now: &str) {
    let at = match now {
        "now" => philippine_time(std::time::SystemTime::now()),
        text => text.parse().expect("a time like 2030-01-01 06:00"),
    };
    let applied = store.apply_due_changes(at).await.expect("applied");
    println!("applied {} change(s) at {now}", applied.len());
    for (barcode, line) in store.catalogue().await.expect("the catalogue") {
        println!(
            "  {barcode}  {:<22} {:>7}",
            line.description,
            line.unit_price.to_string()
        );
    }
}

// ANCHOR: rewrite
/// What someone with the till's database file can do (Book 4, chapter 7): drop the journal's append-only triggers,
/// change an entry, recompute every hash from there on with the till's own function, and put the triggers back.
/// The till's own check then finds nothing wrong; only a copy of a hash kept somewhere else can tell.
async fn rewrite_journal(db: &str, seq: i64, from: &str, to: &str) {
    let pool = sqlx::SqlitePool::connect(&format!("sqlite://{db}"))
        .await
        .expect("the database");
    let triggers: Vec<String> = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'journal'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for drop in [
        "DROP TRIGGER journal_no_update",
        "DROP TRIGGER journal_no_delete",
    ] {
        sqlx::query(drop).execute(&pool).await.unwrap();
    }
    sqlx::query("UPDATE journal SET document = replace(document, ?, ?) WHERE seq = ?")
        .bind(from)
        .bind(to)
        .bind(seq)
        .execute(&pool)
        .await
        .unwrap();
    let rows: Vec<(i64, String, String, String)> =
        sqlx::query_as("SELECT seq, at, kind, document FROM journal WHERE seq >= ? ORDER BY seq")
            .bind(seq)
            .fetch_all(&pool)
            .await
            .unwrap();
    let mut prev: String =
        sqlx::query_scalar("SELECT COALESCE((SELECT hash FROM journal WHERE seq = ?), ?)")
            .bind(seq - 1)
            .bind(journal::GENESIS)
            .fetch_one(&pool)
            .await
            .unwrap();
    for (n, at, kind, document) in rows {
        let hash = journal::entry_hash(&prev, n, &at, &kind, &document);
        sqlx::query("UPDATE journal SET prev_hash = ?, hash = ? WHERE seq = ?")
            .bind(&prev)
            .bind(&hash)
            .bind(n)
            .execute(&pool)
            .await
            .unwrap();
        prev = hash;
    }
    for sql in triggers {
        // the triggers' own SQL, as SQLite stored it
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .unwrap();
    }
    println!("journal entry {seq} rewritten, and every hash after it recomputed");
}
// ANCHOR_END: rewrite

/// The uplink, as this till's version or, with TILL_AS_VERSION set, as another (Book 4, chapter 12's session plays
/// an older till that way).
fn uplink_for(settings: sync::SyncSettings) -> HttpUplink {
    let uplink = HttpUplink::new(settings);
    match std::env::var("TILL_AS_VERSION") {
        Ok(version) => uplink.as_version(&version),
        Err(_) => uplink,
    }
}
