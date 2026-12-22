//! The messages' JSON, pinned (Book 4, chapter 3). Each test writes a message as JSON and compares it with the file
//! in tests/golden/: a change to a field's name, type or presence shows up as a failing test and a diff in review,
//! not as a till whose sales the server refuses. After a deliberate change: UPDATE_GOLDEN=1 cargo test.
use std::fmt::Debug;

use pos_core::sample::{at, line, shop};
use pos_core::{
    Buyer, BuyerDetails, Discount, DiscountKind, InvoiceDraft, InvoiceSeries, TaxTreatment, Tin,
    VatStatus,
};
use pos_protocol::{
    CatalogueChange, CatalogueChanges, EInvoice, Heartbeat, Posted, Refund, RefundLine, Sale,
    ZSummary,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

// ANCHOR: golden
fn golden<T: Serialize + DeserializeOwned + PartialEq + Debug>(name: &str, message: &T) {
    let path = format!("{}/tests/golden/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let json = serde_json::to_string_pretty(message).unwrap() + "\n";
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &json).unwrap();
    }
    let saved = std::fs::read_to_string(&path).expect("no golden file: run with UPDATE_GOLDEN=1");
    assert_eq!(
        json, saved,
        "{name}.json no longer matches: is the change compatible?"
    );
    assert_eq!(
        &serde_json::from_str::<T>(&saved).unwrap(),
        message,
        "{name}.json doesn't read back"
    );
}
// ANCHOR_END: golden

/// A sale issued by pos-core, as the till issues it, and its message.
fn sale(buyer: Buyer, discount: Option<Discount>, paid_with: &str) -> Sale {
    let s = shop(VatStatus::VatRegistered);
    let draft = InvoiceDraft {
        at: at(9, 42),
        lines: vec![
            line("Cappuccino 12 oz", 2, "150", TaxTreatment::Vatable, true),
            line("Lakatan bananas, kg", 1, "120", TaxTreatment::Exempt, true),
        ],
        buyer,
        discount,
    };
    let invoice = draft
        .issue(
            &mut InvoiceSeries::starting_at(1_031),
            &s.rules,
            &s.seller,
            &s.pos,
            &s.provider,
        )
        .unwrap();
    let barcodes = ["4801000000016".to_string(), "4802000000051".to_string()];
    Sale::from_invoice(&invoice, &barcodes, paid_with).unwrap()
}

/// Everything a sale's message can carry: a PWD discount and a business buyer.
fn full_sale() -> Sale {
    let buyer = Buyer::Business(Some(BuyerDetails {
        name: "Kusina ni Lola, Inc.".into(),
        address: "12 Mabini St., Quezon City".into(),
        tin: Tin::parse("123-456-789-00000").unwrap(),
    }));
    let discount = Discount {
        kind: DiscountKind::Pwd,
        holder_name: "Ana Reyes".into(),
        id_no: "PWD-0042".into(),
        holder_tin: None,
    };
    sale(buyer, Some(discount), "card")
}

// ANCHOR: tests
#[test]
fn a_full_sale() {
    golden("sale", &full_sale());
}

#[test]
fn a_cash_sale_leaves_out_what_it_doesnt_have() {
    golden("sale-minimal", &sale(Buyer::Consumer, None, "cash"));
}

#[test]
fn a_refund_and_an_answer() {
    let refund = Refund {
        memo: 7,
        invoice: 1_031,
        at: "2026-12-16 10:05".into(),
        lines: vec![RefundLine {
            barcode: "4801000000016".into(),
            quantity: 1,
        }],
        paid_with: "card".into(),
        amount: "120.00".into(),
    };
    golden("refund", &refund);
    let posted = Posted {
        till: "till-1".into(),
        number: 1_031,
        entry: 58,
        amount: "396.00".into(),
        cost_entry: None,
    };
    golden("posted", &posted);
}

#[test]
fn a_page_of_the_catalogue_feed() {
    let change = |seq, barcode: &str, name: &str, price: &str, from: &str| CatalogueChange {
        seq,
        barcode: barcode.into(),
        name: name.into(),
        price: price.into(),
        vat: "V".into(),
        discountable: true,
        from: from.into(),
    };
    let page = CatalogueChanges {
        changes: vec![
            change(
                7,
                "4801000000016",
                "Cappuccino 12 oz",
                "160.00",
                "2026-12-18 10:15",
            ),
            change(
                8,
                "4801000000030",
                "Ensaymada, ube",
                "90.00",
                "2026-12-20 06:00",
            ),
        ],
    };
    golden("catalogue-changes", &page);
}

#[test]
fn a_heartbeat() {
    let z = ZSummary {
        counter: 3,
        taken_at: "2026-12-15 21:00".into(),
        last_invoice: Some(1_025),
        grand_total: "555.00".into(),
        journal_hash: "9f2c".repeat(16),
    };
    let beat = Heartbeat {
        version: "0.1.0".into(),
        clock: "2026-12-15 21:05".into(),
        waiting: 0,
        held: 1,
        catalogue_cursor: 9,
        last_z: Some(z),
    };
    golden("heartbeat", &beat);
}

#[test]
fn an_e_invoice() {
    let sale = sale(Buyer::Consumer, None, "cash");
    let e = EInvoice {
        seller_tin: "123-456-789-00000".into(),
        till: "Counter 1".into(),
        invoice: sale.invoice,
        issued_at: sale.at.clone(),
        buyer: None,
        lines: sale.lines.clone(),
        vatable_sales: "267.86".into(),
        vat: "32.14".into(),
        vat_exempt_sales: "120.00".into(),
        zero_rated_sales: "0.00".into(),
        discount: "0.00".into(),
        amount_due: sale.amount_due.clone(),
    };
    golden("einvoice", &e);
}

/// A message from before a field existed still reads, with the field's default: how optional fields are added.
#[test]
fn an_older_sale_without_the_optional_fields_still_reads() {
    let older = r#"{"invoice": 1024, "at": "2026-12-15 09:42", "paid_with": "cash", "amount_due": "150.00",
                    "lines": [{"barcode": "4801000000016", "quantity": 1, "unit_price": "150.00", "vat": "V",
                               "discountable": true}]}"#;
    let sale: Sale = serde_json::from_str(older).unwrap();
    assert_eq!((sale.discount, sale.buyer), (None, None));
}
// ANCHOR_END: tests
