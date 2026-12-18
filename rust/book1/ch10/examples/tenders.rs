//! Chapter 10 · a split payment: GCash for part, cash for the rest.
use b1_ch10::{Card, Cash, GCash, Pesos, Tender, receipt_line, settle};

fn main() {
    // ANCHOR: one
    let card = Card {
        last4: 4242,
        amount: Pesos(38_500),
    };
    println!("{}", receipt_line(&card));
    // ANCHOR_END: one

    // ANCHOR: split
    let due = Pesos(38_500);
    let tenders: Vec<Box<dyn Tender>> = vec![
        Box::new(GCash {
            reference: 1_000_234_871,
            amount: Pesos(20_000),
        }),
        Box::new(Cash {
            tendered: Pesos(50_000),
        }),
    ];
    for tender in &tenders {
        println!("{}", receipt_line(tender.as_ref()));
    }
    match settle(due, &tenders) {
        Ok(change) => println!("{:<22}{:>10}", "Change", change),
        Err(owed) => println!("still owed {owed}"),
    }
    // ANCHOR_END: split
}
