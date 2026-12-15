enum Payment {
    Cash { tendered: i64 },
    Card { last4: u16 },
    EWallet { reference: u64 },
}

fn describe(payment: Payment) -> String {
    match payment {
        Payment::Cash { tendered } => format!("cash {tendered}"),
        Payment::Card { last4 } => format!("card ending {last4:04}"),
    }
}

fn main() {
    println!("{}", describe(Payment::EWallet { reference: 1 }));
}
