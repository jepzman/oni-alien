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
            };
            let (mut outbox, mut uplink) = (store.outbox(), HttpUplink::new(settings));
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
            };
            let pulled = sync::pull(&store, &HttpUplink::new(settings))
                .await
                .expect("the feed");
            println!(
                "pulled {pulled} change(s); cursor {}",
                store.catalogue_cursor().await.unwrap()
            );
            return apply(&store, now).await;
        }
        ["apply", now] => return apply(&store, now).await,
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
