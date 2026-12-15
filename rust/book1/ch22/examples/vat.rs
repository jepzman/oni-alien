//! Chapter 22 · VAT inside prices, rounding per line or per invoice, and rules chosen by date.
use pos_core::sample::{at, line, shop};
use pos_core::{Date, InvoiceDraft, Money, RuleBook, TaxRules, TaxTreatment, VatStatus};

fn main() {
    let rules = TaxRules::philippines_2026();
    // ANCHOR: inside
    for price in ["112", "150", "85", "1"] {
        let gross = Money::parse(price).unwrap();
        println!(
            "₱{gross:>7} = ₱{:>7} net + ₱{:>5} VAT",
            rules.net_of_vat(gross),
            rules.vat_in(gross)
        );
    }
    // ANCHOR_END: inside

    // ANCHOR: rounding
    let one_peso = Money::pesos(1);
    let per_line: Money = (0..10).map(|_| rules.vat_in(one_peso)).sum();
    let per_invoice = rules.vat_in(one_peso.times(10));
    println!(
        "ten ₱1.00 items: VAT per line adds up to {per_line}, VAT on the total is {per_invoice}"
    );
    // ANCHOR_END: rounding

    // ANCHOR: breakdown
    let cart = InvoiceDraft {
        at: at(9, 42),
        lines: vec![
            line("Cappuccino 12 oz", 2, "150", TaxTreatment::Vatable, true),
            line("Lakatan bananas, kg", 1, "120", TaxTreatment::Exempt, true),
            line(
                "Coffee beans for export",
                1,
                "1150",
                TaxTreatment::ZeroRated,
                false,
            ),
        ],
        buyer: pos_core::Buyer::Consumer,
        discount: None,
    };
    let s = shop(VatStatus::VatRegistered);
    let b = cart.breakdown(&s.rules, VatStatus::VatRegistered);
    println!(
        "VAT-registered shop: VATable {} + VAT {} + exempt {} + zero-rated {}",
        b.vatable_sales, b.vat_amount, b.vat_exempt_sales, b.zero_rated_sales
    );
    println!("                     = amount due {}", b.amount_due);
    let n = cart.breakdown(&shop(VatStatus::NonVat).rules, VatStatus::NonVat);
    println!(
        "non-VAT shop: no VAT lines at all; amount due {}",
        n.amount_due
    );
    // ANCHOR_END: breakdown

    // ANCHOR: rulebook
    let hypothetical = TaxRules {
        effective_from: Date::new(2030, 1, 1).unwrap(),
        vat_percent: 10,
        ..rules.clone()
    };
    let book = RuleBook::new(vec![hypothetical, rules]);
    for day in [
        Date::new(2024, 1, 1).unwrap(),
        Date::new(2026, 12, 15).unwrap(),
        Date::new(2030, 6, 1).unwrap(),
    ] {
        match book.in_force(day) {
            Some(r) => println!(
                "{day}: VAT {}% (rules from {})",
                r.vat_percent, r.effective_from
            ),
            None => println!("{day}: no rules in force"),
        }
    }
    // ANCHOR_END: rulebook
}
