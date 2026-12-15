//! Chapter 17 · tills send their sales down a channel to one reporting thread.
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

fn main() {
    // ANCHOR: channel
    let (sender, receiver) = mpsc::channel::<(&str, i64)>();

    let report = thread::spawn(move || {
        let mut by_till = BTreeMap::new();
        for (till, amount) in receiver {
            *by_till.entry(till).or_insert(0) += amount; // ends when every sender is gone
        }
        by_till
    });

    for (till, sales) in [("front", [15_000, 8_500]), ("back", [39_500, 12_000])] {
        let sender = sender.clone();
        thread::spawn(move || {
            for amount in sales {
                sender
                    .send((till, amount))
                    .expect("the report thread stopped");
            }
        });
    }
    drop(sender); // our own sender: once the tills' copies are dropped too, the channel closes

    for (till, total) in report.join().unwrap() {
        println!("{till}: {total}");
    }
    // ANCHOR_END: channel
}
