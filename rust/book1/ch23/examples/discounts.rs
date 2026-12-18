//! Chapter 23 · senior citizen and PWD discounts on a real invoice draft.
use pos_core::sample::{at, line, shop};
use pos_core::{
    Buyer, Discount, DiscountKind, InvoiceDraft, InvoiceSeries, TaxTreatment::*, VatStatus,
};

fn main() {
    // ANCHOR: main
    let lines = vec![
        line("Cappuccino 12 oz", 2, "150", Vatable, true),
        line("Ensaymada, ube", 1, "85", Vatable, true),
        line("Lakatan bananas, kg", 1, "120", Exempt, true),
        line(
            "Ground coffee 250 g (to take home)",
            1,
            "395",
            Vatable,
            false,
        ),
    ];
    let senior = Discount {
        kind: DiscountKind::SeniorCitizen,
        holder_name: "Lourdes M. Reyes".into(),
        id_no: "MKN-2019-004512".into(),
        holder_tin: None,
    };
    for (label, status, discount) in [
        ("no discount", VatStatus::VatRegistered, None),
        (
            "senior citizen",
            VatStatus::VatRegistered,
            Some(senior.clone()),
        ),
        (
            "senior, non-VAT shop",
            VatStatus::NonVat,
            Some(senior.clone()),
        ),
    ] {
        let draft = InvoiceDraft {
            at: at(9, 42),
            lines: lines.clone(),
            buyer: Buyer::Consumer,
            discount,
        };
        let b = draft.breakdown(&shop(status).rules, status);
        println!(
            "{label:<21} gross {:>7}  less VAT {:>6}  less 20% {:>6}  due {:>7}",
            b.gross, b.less_vat, b.less_discount, b.amount_due
        );
    }
    // ANCHOR_END: main

    // ANCHOR: refused
    let s = shop(VatStatus::VatRegistered);
    let no_id = Discount {
        id_no: "  ".into(),
        ..senior
    };
    let draft = InvoiceDraft {
        at: at(9, 50),
        lines,
        buyer: Buyer::Consumer,
        discount: Some(no_id),
    };
    let mut series = InvoiceSeries::starting_at(1_024);
    match draft.issue(&mut series, &s.rules, &s.seller, &s.pos, &s.provider) {
        Ok(invoice) => println!("issued {}", invoice.number_text()),
        Err(problem) => println!("refused: {problem}; next number is still {}", series.peek()),
    }
    // ANCHOR_END: refused
}
