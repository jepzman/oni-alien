//! Chapter 18 · tasks and an async channel: tills send sales to one receipt printer.
use std::collections::BTreeMap;
use std::time::Duration;

use tokio::sync::mpsc;

// ANCHOR: main
#[tokio::main]
async fn main() {
    let (sender, mut receiver) = mpsc::channel::<(&str, i64)>(16);

    let printer = tokio::spawn(async move {
        let mut printed = BTreeMap::new();
        while let Some((till, amount)) = receiver.recv().await {
            *printed.entry(till).or_insert(0) += amount;
        }
        printed
    });

    for (till, sales) in [("front", vec![15_000, 8_500]), ("back", vec![39_500])] {
        let sender = sender.clone();
        tokio::spawn(async move {
            for amount in sales {
                tokio::time::sleep(Duration::from_millis(10)).await; // ringing up takes a moment
                sender.send((till, amount)).await.expect("printer stopped");
            }
        });
    }
    drop(sender);

    for (till, total) in printer.await.expect("printer panicked") {
        println!("{till}: {total}");
    }
}
// ANCHOR_END: main
