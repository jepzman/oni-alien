//! Chapter 24 · a morning's sales, posted to the ledger, one voided, and the trial balance.
use pos_core::sample::{at, line, shop};
use pos_core::{
    Account, Buyer, Discount, DiscountKind, InvoiceDraft, InvoiceSeries, Ledger, Money, Side,
    TaxTreatment::*, VatStatus, sale_entry,
};

fn main() {
    // ANCHOR: post
    let s = shop(VatStatus::VatRegistered);
    let mut series = InvoiceSeries::starting_at(1_024);
    let mut ledger = Ledger::new();
    let senior = Discount {
        kind: DiscountKind::SeniorCitizen,
        holder_name: "Lourdes M. Reyes".into(),
        id_no: "MKN-2019-004512".into(),
        holder_tin: None,
    };

    let sales = [
        (
            at(9, 42),
            vec![line("Cappuccino 12 oz", 2, "150", Vatable, true)],
            None,
            Account::Cash,
        ),
        (
            at(9, 55),
            vec![
                line("Ensaymada, ube", 2, "85", Vatable, true),
                line("Lakatan bananas, kg", 1, "120", Exempt, true),
            ],
            Some(senior),
            Account::Cash,
        ),
        (
            at(10, 5),
            vec![line("Ground coffee 250 g", 3, "395", Vatable, false)],
            None,
            Account::PaymentsReceivable,
        ),
    ];
    for (when, lines, discount, paid_to) in sales {
        let draft = InvoiceDraft {
            at: when,
            lines,
            buyer: Buyer::Consumer,
            discount,
        };
        let invoice = draft
            .issue(&mut series, &s.rules, &s.seller, &s.pos, &s.provider)
            .expect("valid sale");
        ledger.post(sale_entry(&invoice, paid_to));
    }
    let voided = ledger.reverse(0, at(10, 15)).expect("entry 0 exists"); // the first sale was rung up by mistake
    // ANCHOR_END: post

    // ANCHOR: print
    for (number, entry) in ledger.entries().iter().enumerate() {
        println!("#{number} {} {}", entry.at(), entry.memo());
        for l in entry.lines() {
            let (dr, cr) = match l.side {
                Side::Debit => (l.amount.to_string(), String::new()),
                Side::Credit => (String::new(), l.amount.to_string()),
            };
            println!(
                "{}",
                format!("    {:<30} {dr:>9} {cr:>9}", l.account).trim_end()
            );
        }
    }
    println!("\nTrial balance (debit +, credit −), after voiding #0 as #{voided}:");
    let balances = ledger.trial_balance();
    for (account, balance) in &balances {
        println!("    {account:<30} {balance:>9}");
    }
    println!(
        "    {:<30} {:>9}",
        "total",
        balances.values().copied().sum::<Money>()
    );
    // ANCHOR_END: print
}
