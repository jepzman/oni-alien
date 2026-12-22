//! Chapter 4 · enums with data, and methods on them.
use b1_ch04::{Payment, Wallet};

fn main() {
    // ANCHOR: main
    let due = 38_500;
    let payments = [
        Payment::Cash { tendered: 100_000 },
        Payment::Cash { tendered: 20_000 },
        Payment::Card { last4: 42 },
        Payment::EWallet {
            wallet: Wallet::GCash,
            reference: 1_000_234_871,
        },
    ];
    for payment in payments {
        match payment.change_for(due) {
            Some(0) => println!("{}: paid", payment.describe()),
            Some(change) => println!(
                "{}: change {}.{:02}",
                payment.describe(),
                change / 100,
                change % 100
            ),
            None => println!("{}: not enough", payment.describe()),
        }
    }
    // ANCHOR_END: main
}
