//! The made-up shop the examples and the book use: Kape't Tinapay Cafe & Pantry in Marikina.
//! Every name, TIN and registration number here is fictional, and the software is not BIR-accredited.

use crate::{
    Date, DateTime, Line, Money, PosRegistration, Seller, SoftwareProvider, TaxRules, TaxTreatment,
    Tin, VatStatus,
};

/// Everything an invoice needs besides the sale itself.
pub struct SampleShop {
    pub rules: TaxRules,
    pub seller: Seller,
    pub pos: PosRegistration,
    pub provider: SoftwareProvider,
}

pub fn shop(vat_status: VatStatus) -> SampleShop {
    SampleShop {
        rules: TaxRules::philippines_2026(),
        seller: Seller {
            registered_name: "Bahay Kalakal Trading Corp.".into(),
            business_name: Some("Kape't Tinapay Cafe & Pantry".into()),
            address: "12 Mabini St., Brgy. San Roque, Marikina City 1801".into(),
            tin: Tin::parse("123-456-789-00000").expect("valid sample TIN"),
            vat_status,
        },
        pos: PosRegistration {
            min: "SAMPLE000001".into(),
            serial_no: "WS-TILL-01".into(),
            certificate_no: "SAMPLE-AC-0001".into(),
            certificate_date: Date::new(2026, 1, 5).expect("valid date"),
        },
        provider: SoftwareProvider {
            name: "The Rust Workshop (sample, not accredited)".into(),
            address: "github.com/jepzman/oni-alien".into(),
            tin: Tin::parse("000-000-000-00000").expect("valid sample TIN"),
            accreditation_no: "NOT ACCREDITED".into(),
            accreditation_date: Date::new(2026, 12, 15).expect("valid date"),
        },
    }
}

/// A sale line from pesos-and-centavos text, as in the catalogue: `line("Cappuccino 12 oz", 2, "150", Vatable, true)`.
pub fn line(
    description: &str,
    quantity: u32,
    price: &str,
    treatment: TaxTreatment,
    discountable: bool,
) -> Line {
    Line {
        description: description.into(),
        quantity,
        unit_price: Money::parse(price).expect("valid sample price"),
        treatment,
        discountable,
    }
}

/// 15 December 2026 at the given time.
pub fn at(hour: u8, minute: u8) -> DateTime {
    DateTime::new(Date::new(2026, 12, 15).expect("valid date"), hour, minute).expect("valid time")
}
