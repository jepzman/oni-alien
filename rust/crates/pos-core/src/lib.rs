//! The core of the workshop POS (docs/PLAN-rust.md): money, Philippine VAT, statutory discounts and the BIR
//! invoice. Pure logic, no I/O: the till, the CLI and the web app all call into this crate.

pub mod invoice;
pub mod money;
pub mod render;
pub mod tax;

pub use invoice::{
    Buyer, BuyerDetails, Date, DateTime, Discount, DiscountKind, Invoice, InvoiceDraft,
    InvoiceError, InvoiceSeries, Line, PosRegistration, Seller, SoftwareProvider, Tin,
};
pub use money::Money;
pub use tax::{TaxRules, TaxTreatment, VatStatus};
