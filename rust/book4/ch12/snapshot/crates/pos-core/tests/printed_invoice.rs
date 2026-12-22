//! The printed invoice: required labels present, nothing wider than the paper.

use pos_core::render::render;
use pos_core::*;

fn issue(vat_status: VatStatus, discount: bool) -> Invoice {
    let date = Date::new(2026, 12, 15).unwrap();
    let seller = Seller {
        registered_name: "A Very Long Registered Corporate Name Incorporated".into(),
        business_name: Some("Shop".into()),
        address: "1 Street, Barangay, City".into(),
        tin: Tin::parse("123456789000").unwrap(),
        vat_status,
    };
    let pos = PosRegistration {
        min: "M1".into(),
        serial_no: "S1".into(),
        certificate_no: "AC1".into(),
        certificate_date: date,
    };
    let provider = SoftwareProvider {
        name: "Provider".into(),
        address: "Address".into(),
        tin: Tin::parse("987654321000").unwrap(),
        accreditation_no: "A1".into(),
        accreditation_date: date,
    };
    let draft = InvoiceDraft {
        at: DateTime::new(date, 10, 0).unwrap(),
        lines: vec![Line {
            description:
                "An item with a description far too long for a fifty-eight millimetre roll".into(),
            quantity: 3,
            unit_price: Money::centavos(12_345_678),
            treatment: TaxTreatment::Vatable,
            discountable: true,
        }],
        buyer: Buyer::Consumer,
        discount: discount.then(|| Discount {
            kind: DiscountKind::Pwd,
            holder_name: "Juan dela Cruz".into(),
            id_no: "PWD-1".into(),
            holder_tin: None,
        }),
    };
    draft
        .issue(
            &mut InvoiceSeries::starting_at(7),
            &TaxRules::philippines_2026(),
            &seller,
            &pos,
            &provider,
        )
        .unwrap()
}

#[test]
fn fits_every_paper_width() {
    for (status, discount) in [
        (VatStatus::VatRegistered, false),
        (VatStatus::VatRegistered, true),
        (VatStatus::NonVat, true),
    ] {
        let invoice = issue(status, discount);
        for width in [32, 42, 48] {
            for line in render(&invoice, width).lines() {
                assert!(line.chars().count() <= width, "{width}: {line:?}");
            }
        }
    }
}

#[test]
fn vat_invoice_carries_the_required_labels() {
    let text = render(&issue(VatStatus::VatRegistered, true), 42);
    for label in [
        "VAT REG TIN: 123-456-789-000",
        "MIN: M1",
        "SN: S1",
        "INVOICE",
        "Invoice No.",
        "0000000007",
        "Date",
        "VATable sales",
        "VAT amount (12%)",
        "VAT-exempt sales",
        "Zero-rated sales",
        "Sold to:",
        "Address:",
        "Person with disability: Juan dela Cruz",
        "PWD ID No.: PWD-1",
        "Signature:",
        "Accred. No.: A1",
        "Ack. Cert. No.: AC1",
    ] {
        assert!(text.contains(label), "missing {label:?} in\n{text}");
    }
    assert!(!text.contains("NOT VALID FOR CLAIM"));
}

#[test]
fn non_vat_invoice_shows_no_vat_and_says_so() {
    let text = render(&issue(VatStatus::NonVat, false), 42);
    assert!(text.contains("NON-VAT REG TIN"));
    assert!(text.contains("FOR CLAIM OF INPUT TAX"));
    assert!(!text.contains("VATable sales"));
}
