//! Philippine tax rules the invoice depends on, kept as data with the date they took effect.
//!
//! Rules change (the EOPT Act rewrote invoicing in 2024; RR 9-2025 changed a VAT label for a year), so nothing
//! here is a bare constant in the arithmetic: the invoice reads a [`TaxRules`] value. Every figure is listed with its
//! source and verification status in `docs/pos-reference.md`.

use crate::Money;
use crate::invoice::Date;

/// How a product is treated for VAT. Set per product in the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaxTreatment {
    /// Subject to 12% VAT; the shelf price includes the VAT.
    Vatable,
    /// Exempt from VAT (for example, fresh produce sold in its original state).
    Exempt,
    /// VAT at 0% (for example, export sales). Rare at a shop counter.
    ZeroRated,
}

impl TaxTreatment {
    /// The one-letter marker printed after each line amount.
    pub fn marker(self) -> char {
        match self {
            TaxTreatment::Vatable => 'V',
            TaxTreatment::Exempt => 'E',
            TaxTreatment::ZeroRated => 'Z',
        }
    }
}

/// Whether the seller is registered for VAT. Decides the TIN label, the VAT breakdown and the footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatStatus {
    /// Charges 12% VAT and shows the VAT breakdown on every invoice.
    VatRegistered,
    /// Under the VAT threshold; pays percentage tax instead and shows no VAT on its invoices.
    NonVat,
}

/// The rule set in force from `effective_from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxRules {
    pub effective_from: Date,
    /// VAT rate in percent (NIRC §106, §108).
    pub vat_percent: i64,
    /// Senior citizen and PWD discount in percent (RA 9994, RA 10754).
    pub sc_pwd_discount_percent: i64,
    /// From this amount due, a sale to a business buyer must show the buyer's name, address and TIN (RR 7-2024).
    pub buyer_details_threshold: Money,
    /// From this amount, every sale needs its own invoice; smaller ones may go on a daily summary (NIRC §237, EOPT).
    pub invoice_each_sale_threshold: Money,
}

impl TaxRules {
    /// The rules this workshop uses, as understood on 15 December 2026. See `docs/pos-reference.md`.
    pub fn philippines_2026() -> TaxRules {
        TaxRules {
            effective_from: Date::new(2024, 4, 27).expect("valid date"),
            vat_percent: 12,
            sc_pwd_discount_percent: 20,
            buyer_details_threshold: Money::pesos(1_000),
            invoice_each_sale_threshold: Money::pesos(500),
        }
    }

    /// The VAT contained in a VAT-inclusive amount: `gross × 12 / 112`.
    pub fn vat_in(&self, gross: Money) -> Money {
        gross.mul_ratio(self.vat_percent, 100 + self.vat_percent)
    }

    /// A VAT-inclusive amount with the VAT taken out: `gross × 100 / 112`.
    pub fn net_of_vat(&self, gross: Money) -> Money {
        gross - self.vat_in(gross)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_inside_an_inclusive_price() {
        let rules = TaxRules::philippines_2026();
        assert_eq!(rules.vat_in(Money::pesos(112)), Money::pesos(12));
        assert_eq!(rules.net_of_vat(Money::pesos(112)), Money::pesos(100));
        // ₱150.00 × 12/112 = 16.0714… → ₱16.07, and the two halves still add up to the price.
        assert_eq!(rules.vat_in(Money::pesos(150)), Money::centavos(1_607));
        assert_eq!(
            rules.net_of_vat(Money::pesos(150)) + rules.vat_in(Money::pesos(150)),
            Money::pesos(150)
        );
    }
}
