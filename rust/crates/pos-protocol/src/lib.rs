//! The messages the till and the back office exchange (Book 4, chapter 3): a sale or a refund as a till sends it,
//! and what the back office answers. Book 3 defined them in the back office alone (chapter 15); both programs now
//! depend on this crate, so the two ends can't drift apart. Their JSON is pinned by the files in tests/golden.
//!
//! Amounts travel as text with two decimals ("150.00"): never JSON numbers, which many clients read as floating
//! point. Times are Philippine time, as the invoice prints them ("2026-12-15 09:42"). Numbers that are counts or
//! identifiers (invoice numbers, entry numbers) are JSON numbers, and TypeScript `number`s: JavaScript reads every
//! JSON number as a double, exact up to 2^53, which a ten-digit invoice number is far below.
use pos_core::{Buyer, DiscountKind, Invoice, Money, TaxTreatment};
use serde::{Deserialize, Serialize};
use thiserror::Error;

// ANCHOR: messages
/// A sale as a till sends it, after printing the invoice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct Sale {
    #[cfg_attr(test, ts(type = "number"))]
    pub invoice: u64,
    /// When it was rung up, in Philippine time: "2026-12-15 09:42".
    pub at: String,
    pub lines: Vec<SaleLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub discount: Option<SaleDiscount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub buyer: Option<SaleBuyer>,
    /// "cash", "card" or "e-wallet".
    pub paid_with: String,
    /// What the till charged, to be checked against the back office's own sum.
    pub amount_due: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct SaleLine {
    pub barcode: String,
    pub quantity: u32,
    pub unit_price: String,
    /// "V", "E" or "Z", as printed on the invoice.
    pub vat: String,
    pub discountable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct SaleDiscount {
    /// "senior" or "pwd".
    pub kind: String,
    pub holder_name: String,
    pub id_no: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct SaleBuyer {
    pub name: String,
    pub address: String,
    pub tin: String,
}

/// A refund: a credit memo for some of the lines of one sale, by barcode and quantity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct Refund {
    #[cfg_attr(test, ts(type = "number"))]
    pub memo: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub invoice: u64,
    pub at: String,
    pub lines: Vec<RefundLine>,
    pub paid_with: String,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct RefundLine {
    pub barcode: String,
    pub quantity: u32,
}

/// What the back office answers to a sale or a refund: the document, its journal entry, and the amount it posted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct Posted {
    pub till: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub number: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub entry: i64,
    pub amount: String,
    /// The cost of sales (or of returns) entry, when tracked stock moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, type = "number"))]
    pub cost_entry: Option<i64>,
}
// ANCHOR_END: messages

// ANCHOR: catalogue
/// One product as it is from `from` onwards: added, renamed or repriced (Book 4, chapter 5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct CatalogueChange {
    /// The change's place in the feed: a till asks for the changes after the last one it has.
    #[cfg_attr(test, ts(type = "number"))]
    pub seq: i64,
    pub barcode: String,
    pub name: String,
    pub price: String,
    /// "V", "E" or "Z".
    pub vat: String,
    /// Whether a senior citizen or PWD discount may apply.
    pub discountable: bool,
    /// When it takes effect, in Philippine time: "2026-12-20 06:00". Often already past.
    pub from: String,
}

/// A page of the feed, oldest first. An empty page means the till is up to date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct CatalogueChanges {
    pub changes: Vec<CatalogueChange>,
}
// ANCHOR_END: catalogue

// ANCHOR: heartbeat
/// What a till says about itself, about once a minute (Book 4, chapter 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct Heartbeat {
    /// The till's version: "0.1.0".
    pub version: String,
    /// The till's clock, the one that dates invoices: "2026-12-18 14:05".
    pub clock: String,
    /// Messages in the outbox waiting to be sent, and held for a person.
    pub waiting: u32,
    pub held: u32,
    /// The highest catalogue change the till has.
    #[cfg_attr(test, ts(type = "number"))]
    pub catalogue_cursor: i64,
    /// The till's last Z reading, with the electronic journal's hash at that moment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub last_z: Option<ZSummary>,
}

/// A Z reading as the back office keeps it, and the e-journal's head hash when it was taken: once the back office
/// has the hash, rewriting the till's journal up to that reading can't go unnoticed (Book 2, chapter 15).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct ZSummary {
    #[cfg_attr(test, ts(type = "number"))]
    pub counter: u64,
    pub taken_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, type = "number"))]
    pub last_invoice: Option<u64>,
    pub grand_total: String,
    pub journal_hash: String,
}

/// A crash report, sent only if the shop has agreed to send them (Book 2, chapter 20; Book 4, chapter 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct CrashReport {
    pub version: String,
    pub report: String,
}
// ANCHOR_END: heartbeat

// ANCHOR: einvoice
/// One invoice as the back office reports it for electronic invoicing (Book 4, chapter 8). This is this book's
/// shape, built from what the BIR's e-invoicing guidance describes (seller, buyer, lines, the VAT breakdown and the
/// total): **not** the BIR's schema, which a certified system must follow exactly and which is still to verify.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "../bindings/"))]
pub struct EInvoice {
    pub seller_tin: String,
    pub till: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub invoice: u64,
    pub issued_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub buyer: Option<SaleBuyer>,
    pub lines: Vec<SaleLine>,
    pub vatable_sales: String,
    pub vat: String,
    pub vat_exempt_sales: String,
    pub zero_rated_sales: String,
    pub discount: String,
    pub amount_due: String,
}
// ANCHOR_END: einvoice

// ANCHOR: amount
/// An amount as the messages write it: "1234.50", with no thousands separator and no peso sign.
pub fn amount_text(m: Money) -> String {
    let c = m.as_centavos();
    let sign = if c < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", c.abs() / 100, c.abs() % 100)
}
// ANCHOR_END: amount

/// Why an invoice can't become a message.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MessageError {
    #[error("the invoice has {lines} lines but {barcodes} barcodes were given")]
    Barcodes { lines: usize, barcodes: usize },
}

// ANCHOR: from_invoice
impl Sale {
    /// The message for an invoice a till issued. The invoice's lines carry descriptions, not product codes, so
    /// `barcodes` gives each line's barcode, in the invoice's order.
    pub fn from_invoice(
        invoice: &Invoice,
        barcodes: &[String],
        paid_with: &str,
    ) -> Result<Sale, MessageError> {
        let draft = &invoice.draft;
        if barcodes.len() != draft.lines.len() {
            return Err(MessageError::Barcodes {
                lines: draft.lines.len(),
                barcodes: barcodes.len(),
            });
        }
        let lines = draft
            .lines
            .iter()
            .zip(barcodes)
            .map(|(line, barcode)| SaleLine {
                barcode: barcode.clone(),
                quantity: line.quantity,
                unit_price: amount_text(line.unit_price),
                vat: match line.treatment {
                    TaxTreatment::Vatable => "V",
                    TaxTreatment::Exempt => "E",
                    TaxTreatment::ZeroRated => "Z",
                }
                .into(),
                discountable: line.discountable,
            })
            .collect();
        let discount = draft.discount.as_ref().map(|d| SaleDiscount {
            kind: match d.kind {
                DiscountKind::SeniorCitizen => "senior",
                DiscountKind::Pwd => "pwd",
            }
            .into(),
            holder_name: d.holder_name.clone(),
            id_no: d.id_no.clone(),
        });
        let buyer = match &draft.buyer {
            Buyer::Business(Some(b)) => Some(SaleBuyer {
                name: b.name.clone(),
                address: b.address.clone(),
                tin: b.tin.to_string(),
            }),
            Buyer::Business(None) | Buyer::Consumer => None,
        };
        Ok(Sale {
            invoice: invoice.number,
            at: draft.at.to_string(),
            lines,
            discount,
            buyer,
            paid_with: paid_with.into(),
            amount_due: amount_text(invoice.amounts.amount_due),
        })
    }
}
// ANCHOR_END: from_invoice

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_have_two_decimals_and_no_separators() {
        assert_eq!(amount_text(Money::centavos(123_450)), "1234.50");
        assert_eq!(amount_text(Money::centavos(5)), "0.05");
        assert_eq!(amount_text(Money::centavos(-2_500)), "-25.00");
    }
}
