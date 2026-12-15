//! The core of the workshop POS (docs/PLAN-rust.md): money, Philippine VAT, statutory discounts, the BIR
//! invoice and the double-entry ledger. Pure logic, no I/O: the till, the CLI and the web app all call into this crate.

pub mod invoice;
pub mod ledger;
pub mod money;
pub mod render;
pub mod sample;
pub mod tax;

pub use invoice::{
    Buyer, BuyerDetails, Date, DateTime, Discount, DiscountKind, Invoice, InvoiceDraft,
    InvoiceError, InvoiceSeries, Line, PosRegistration, Seller, SoftwareProvider, Tin,
};
pub use ledger::{Account, EntryLine, JournalEntry, Ledger, LedgerError, Side, sale_entry};
pub use money::{Money, MoneyParseError};
pub use tax::{RuleBook, TaxRules, TaxTreatment, VatStatus};
