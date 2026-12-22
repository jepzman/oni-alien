//! The till's state and logic, without any user interface: what the screen shows is computed here, from pos-core,
//! so it can be tested like any other Rust code, and shared by the Tauri, egui and Slint tills (Book 2, Part III).
//! (Chapters 3–8 kept this file as src/till.rs inside pos-till; chapter 9 moved it into a crate of its own.)
pub mod clock;
pub mod readings;

use pos_core::invoice::{BuyerDetails, DateTime, Tin};
use pos_core::render::render;
use pos_core::sample::{SampleShop, at, line, shop};
use pos_core::{Buyer, Invoice, InvoiceDraft, InvoiceSeries, Line, TaxTreatment, VatStatus};
use pos_protocol::Sale;
use serde::{Deserialize, Serialize};
use thiserror::Error;

// ANCHOR: views
/// A product button on the till's screen. Sent to the web page as JSON.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../../pos-till/ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct ProductView {
    pub id: usize,
    pub name: String,
    pub price: String,
    pub vat_marker: char,
    pub barcode: String,
}

/// The cart and its totals, ready to display: every amount is already formatted by pos-core.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../../pos-till/ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct CartView {
    pub lines: Vec<CartLineView>,
    pub vatable_sales: String,
    pub vat_amount: String,
    pub vat_exempt_sales: String,
    pub total: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../../pos-till/ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct CartLineView {
    pub name: String,
    pub quantity: u32,
    pub amount: String,
}
// ANCHOR_END: views

// ANCHOR: checkout_view
/// What the page gets back from a checkout: the invoice number, the total and the receipt to show.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../../pos-till/ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutView {
    pub invoice_number: String,
    pub total: String,
    pub receipt: String,
}
// ANCHOR_END: checkout_view

// ANCHOR: buyer
/// Who the sale is for, as the cashier entered it. Comes from the page as JSON.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../../pos-till/ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct BuyerInput {
    /// A business buying for its business (it may claim the VAT), not a consumer.
    pub business: bool,
    pub name: String,
    pub address: String,
    pub tin: String,
}

impl BuyerInput {
    /// The buyer for pos-core: a consumer, a business without details yet, or a business with all three.
    fn to_buyer(&self) -> Result<Buyer, TillError> {
        if !self.business {
            return Ok(Buyer::Consumer);
        }
        let (name, address, tin) = (self.name.trim(), self.address.trim(), self.tin.trim());
        if name.is_empty() && address.is_empty() && tin.is_empty() {
            return Ok(Buyer::Business(None)); // pos-core decides whether that's enough
        }
        if name.is_empty() || address.is_empty() {
            return Err(TillError::IncompleteBuyer);
        }
        let tin = Tin::parse(tin).map_err(|_| TillError::BadTin(tin.to_string()))?;
        Ok(Buyer::Business(Some(BuyerDetails {
            name: name.to_string(),
            address: address.to_string(),
            tin,
        })))
    }
}
// ANCHOR_END: buyer

// ANCHOR: errors
/// Everything a cashier can get wrong at the till, each with a message for the screen.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TillError {
    #[error("there is no product {0}")]
    UnknownProduct(usize),
    #[error("{0:?} is not a barcode: a barcode is 13 digits")]
    NotABarcode(String),
    #[error("barcode {0} was misread (wrong check digit): scan it again")]
    MisreadBarcode(String),
    #[error("barcode {0} is not in the catalogue")]
    UnknownBarcode(String),
    #[error("there is no line {0} on this sale")]
    NoSuchLine(usize),
    #[error("a quantity must be from 1 to 99, not {0}")]
    BadQuantity(u32),
    #[error("the sale is empty: scan or tap a product first")]
    EmptySale,
    #[error("the invoice was refused: {0}")]
    InvoiceRefused(String),
    #[error("a business buyer needs a name and an address as well as a TIN")]
    IncompleteBuyer,
    #[error("{0:?} is not a TIN: 9 digits and a branch code of 3 to 5 digits")]
    BadTin(String),
}
// ANCHOR_END: errors

/// Why an invoice can't be turned into the back office's message.
#[derive(Debug, Error, PartialEq)]
pub enum MessageError {
    #[error("{0:?} is on the invoice but not in the till's catalogue")]
    NotInCatalogue(String),
    #[error(transparent)]
    Protocol(#[from] pos_protocol::MessageError),
}

struct Product {
    barcode: String,
    line: Line,
}

/// Whether a 13-digit text is a valid EAN-13 barcode (Book 1, chapter 4).
fn check_digit_ok(code: &str) -> bool {
    let digits: Vec<u32> = code.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = digits[..12]
        .iter()
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { *d } else { d * 3 })
        .sum();
    (10 - sum % 10) % 10 == digits[12]
}

// ANCHOR: till
pub struct Till {
    catalogue: Vec<Product>,
    cart: Vec<Line>,
    shop: SampleShop,
    series: InvoiceSeries,
}

impl Till {
    /// A till with the given catalogue (barcode and a line of one, in button order), numbering invoices from `next_invoice`.
    pub fn from_parts(catalogue: Vec<(String, Line)>, next_invoice: u64) -> Till {
        Till {
            catalogue: catalogue
                .into_iter()
                .map(|(barcode, line)| Product { barcode, line })
                .collect(),
            cart: Vec::new(),
            shop: shop(VatStatus::VatRegistered),
            series: InvoiceSeries::starting_at(next_invoice),
        }
    }

    /// The sample catalogue, for tests and for a till without a database.
    pub fn new() -> Till {
        use TaxTreatment::*;
        let product = |barcode: &str, name, price, treatment, discountable| {
            (
                barcode.to_string(),
                line(name, 1, price, treatment, discountable),
            )
        };
        Till::from_parts(
            vec![
                product("4801000000016", "Cappuccino 12 oz", "150", Vatable, true),
                product("4801000000023", "Iced coffee 16 oz", "165", Vatable, true),
                product("4801000000030", "Ensaymada, ube", "85", Vatable, true),
                product("4801000000047", "Pandesal, 10 pcs", "50", Vatable, true),
                product("4802000000051", "Lakatan bananas, kg", "120", Exempt, true),
                product(
                    "4801000000061",
                    "Ground coffee 250 g",
                    "395",
                    Vatable,
                    false,
                ),
            ],
            1_024,
        )
    }

    pub fn catalogue(&self) -> Vec<ProductView> {
        self.catalogue
            .iter()
            .enumerate()
            .map(|(id, p)| ProductView {
                id,
                name: p.line.description.clone(),
                price: p.line.unit_price.to_string(),
                vat_marker: p.line.treatment.marker(),
                barcode: p.barcode.clone(),
            })
            .collect()
    }

    /// Adds one of product `id`; a second tap of the same product raises its quantity.
    pub fn add(&mut self, id: usize) -> Result<CartView, TillError> {
        let product = self
            .catalogue
            .get(id)
            .ok_or(TillError::UnknownProduct(id))?;
        // The same product at the same price adds to its line. A product whose price changed since it was rung up
        // starts a new line at the new price (Book 4, chapter 5): the earlier line keeps the price it was rung up at.
        match self.cart.iter_mut().find(|l| {
            l.description == product.line.description && l.unit_price == product.line.unit_price
        }) {
            Some(existing) => existing.quantity += 1,
            None => self.cart.push(product.line.clone()),
        }
        Ok(self.cart_view())
    }

    /// Adds the product with this barcode, as typed or scanned. Checks the text before looking it up.
    pub fn scan(&mut self, typed: &str) -> Result<CartView, TillError> {
        let code = typed.trim();
        if code.len() != 13 || !code.chars().all(|c| c.is_ascii_digit()) {
            return Err(TillError::NotABarcode(code.to_string()));
        }
        if !check_digit_ok(code) {
            return Err(TillError::MisreadBarcode(code.to_string()));
        }
        let id = self
            .catalogue
            .iter()
            .position(|p| p.barcode == code)
            .ok_or_else(|| TillError::UnknownBarcode(code.to_string()))?;
        self.add(id)
    }

    pub fn set_quantity(&mut self, index: usize, quantity: u32) -> Result<CartView, TillError> {
        if !(1..=99).contains(&quantity) {
            return Err(TillError::BadQuantity(quantity));
        }
        let line = self
            .cart
            .get_mut(index)
            .ok_or(TillError::NoSuchLine(index))?;
        line.quantity = quantity;
        Ok(self.cart_view())
    }

    pub fn remove_line(&mut self, index: usize) -> Result<CartView, TillError> {
        if index >= self.cart.len() {
            return Err(TillError::NoSuchLine(index));
        }
        self.cart.remove(index);
        Ok(self.cart_view())
    }

    // ANCHOR: checkout
    /// Turns the cart into a numbered invoice dated `at` and empties the cart, ready for the next customer.
    /// If pos-core refuses the invoice, the cart stays as it was, so the cashier can fix the problem and pay again.
    /// Printing is not done here: it's slow, and happens in the background (lib.rs).
    pub fn checkout(
        &mut self,
        at: DateTime,
        buyer: &BuyerInput,
        width: usize,
    ) -> Result<(Invoice, CheckoutView), TillError> {
        if self.cart.is_empty() {
            return Err(TillError::EmptySale);
        }
        let draft = InvoiceDraft {
            at,
            lines: self.cart.clone(), // a copy: the cart is only emptied once the invoice is issued
            buyer: buyer.to_buyer()?,
            discount: None,
        };
        let s = &self.shop;
        let invoice = draft
            .issue(&mut self.series, &s.rules, &s.seller, &s.pos, &s.provider)
            .map_err(|e| TillError::InvoiceRefused(e.to_string()))?;
        self.cart.clear();
        let view = CheckoutView {
            invoice_number: invoice.number_text(),
            total: invoice.amounts.amount_due.to_string(),
            receipt: render(&invoice, width.max(32)),
        };
        Ok((invoice, view))
    }
    // ANCHOR_END: checkout

    // ANCHOR: numbered
    /// Like `checkout`, but with the number the database gave this sale (chapter 13): the database, not the till's
    /// memory, is the authority on which number is next.
    pub fn checkout_numbered(
        &mut self,
        number: u64,
        at: DateTime,
        buyer: &BuyerInput,
        width: usize,
    ) -> Result<(Invoice, CheckoutView), TillError> {
        self.series = InvoiceSeries::starting_at(number);
        self.checkout(at, buyer, width)
    }

    /// Puts an issued invoice's lines back in the cart: for when it couldn't be saved, so the cashier can retry.
    pub fn restore(&mut self, invoice: &Invoice) -> CartView {
        self.cart = invoice.draft.lines.clone();
        self.cart_view()
    }
    // ANCHOR_END: numbered

    // ANCHOR: set_catalogue
    /// A new catalogue from the back office (Book 4, chapter 5). The cart keeps its lines as they are: a product
    /// already rung up keeps the price it was rung up at, which is the price the customer was told.
    pub fn set_catalogue(&mut self, catalogue: Vec<(String, Line)>) {
        self.catalogue = catalogue
            .into_iter()
            .map(|(barcode, line)| Product { barcode, line })
            .collect();
    }
    // ANCHOR_END: set_catalogue

    // ANCHOR: message
    /// The message the back office receives for an invoice this till issued (Book 4, chapter 3). The invoice's
    /// lines carry the products' names, so the till looks their barcodes up in its own catalogue.
    pub fn sale_message(&self, invoice: &Invoice, paid_with: &str) -> Result<Sale, MessageError> {
        let barcodes = invoice
            .draft
            .lines
            .iter()
            .map(|line| {
                self.catalogue
                    .iter()
                    .find(|p| p.line.description == line.description)
                    .map(|p| p.barcode.clone())
                    .ok_or_else(|| MessageError::NotInCatalogue(line.description.clone()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Sale::from_invoice(invoice, &barcodes, paid_with)?)
    }
    // ANCHOR_END: message

    pub fn clear(&mut self) -> CartView {
        self.cart.clear();
        self.cart_view()
    }

    pub fn cart_view(&self) -> CartView {
        let draft = InvoiceDraft {
            at: at(9, 0), // any time will do: the breakdown doesn't depend on it
            lines: self.cart.clone(),
            buyer: Buyer::Consumer,
            discount: None,
        };
        let b = draft.breakdown(&self.shop.rules, VatStatus::VatRegistered);
        CartView {
            lines: self
                .cart
                .iter()
                .map(|l| CartLineView {
                    name: l.description.clone(),
                    quantity: l.quantity,
                    amount: l.amount().to_string(),
                })
                .collect(),
            vatable_sales: b.vatable_sales.to_string(),
            vat_amount: b.vat_amount.to_string(),
            vat_exempt_sales: b.vat_exempt_sales.to_string(),
            total: b.amount_due.to_string(),
        }
    }
}

impl Default for Till {
    fn default() -> Till {
        Till::new()
    }
}
// ANCHOR_END: till

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_price_doesnt_change_a_line_already_rung_up() {
        let mut till = Till::new();
        till.add(0).unwrap(); // a cappuccino at 150
        let mut catalogue: Vec<(String, Line)> = till
            .catalogue
            .iter()
            .map(|p| (p.barcode.clone(), p.line.clone()))
            .collect();
        catalogue[0].1.unit_price = pos_core::Money::centavos(16_000);
        till.set_catalogue(catalogue);
        till.add(0).unwrap(); // a second one, after the change
        let prices: Vec<_> = till
            .cart_view()
            .lines
            .iter()
            .map(|l| l.amount.clone())
            .collect();
        assert_eq!(prices, ["150.00", "160.00"]);
    }

    #[test]
    fn a_sale_message_names_the_products_by_barcode() {
        let mut till = Till::new();
        till.add(0).unwrap();
        till.add(4).unwrap(); // a cappuccino and bananas
        let (invoice, _) = till
            .checkout(at(9, 42), &BuyerInput::default(), 32)
            .unwrap();
        let sale = till.sale_message(&invoice, "cash").unwrap();
        let codes: Vec<_> = sale
            .lines
            .iter()
            .map(|l| (l.barcode.as_str(), l.vat.as_str()))
            .collect();
        assert_eq!(codes, [("4801000000016", "V"), ("4802000000051", "E")]);
        assert_eq!(sale.amount_due, "270.00");
        assert_eq!(
            (sale.invoice, sale.at.as_str()),
            (1_024, "2026-12-15 09:42")
        );
    }

    #[test]
    fn a_second_scan_raises_the_quantity() {
        let mut till = Till::new();
        till.add(0).unwrap();
        let cart = till.add(0).unwrap();
        assert_eq!(cart.lines.len(), 1);
        assert_eq!(cart.lines[0].quantity, 2);
        assert_eq!(cart.total, "300.00");
        assert_eq!(cart.vat_amount, "32.14");
    }

    // ANCHOR: tests
    #[test]
    fn scans_are_checked_before_they_are_looked_up() {
        let mut till = Till::new();
        assert_eq!(till.scan(" 4801000000030 ").unwrap().total, "85.00");
        assert_eq!(
            till.scan("48010000"),
            Err(TillError::NotABarcode("48010000".into()))
        );
        assert_eq!(
            till.scan("4801000000031"),
            Err(TillError::MisreadBarcode("4801000000031".into()))
        );
        assert_eq!(
            till.scan("4809876543217"),
            Err(TillError::UnknownBarcode("4809876543217".into()))
        );
    }

    #[test]
    fn quantities_and_lines() {
        let mut till = Till::new();
        till.add(0).unwrap();
        till.add(4).unwrap();
        assert_eq!(till.set_quantity(0, 3).unwrap().total, "570.00");
        assert_eq!(till.set_quantity(0, 0), Err(TillError::BadQuantity(0)));
        assert_eq!(till.remove_line(1).unwrap().total, "450.00");
        assert_eq!(till.remove_line(5), Err(TillError::NoSuchLine(5)));
        assert_eq!(till.clear().total, "0.00");
    }

    #[test]
    fn checkout_numbers_the_invoice_and_empties_the_cart() {
        let mut till = Till::new();
        let consumer = BuyerInput::default();
        assert_eq!(
            till.checkout(at(9, 42), &consumer, 32).unwrap_err(),
            TillError::EmptySale
        );
        till.add(0).unwrap();
        let (_, first) = till.checkout(at(9, 42), &consumer, 32).unwrap();
        assert_eq!(
            (first.invoice_number.as_str(), first.total.as_str()),
            ("0000001024", "150.00")
        );
        assert!(first.receipt.contains("INVOICE"));
        assert!(till.cart_view().lines.is_empty());
        till.add(1).unwrap();
        assert_eq!(
            till.checkout(at(9, 50), &consumer, 32)
                .unwrap()
                .1
                .invoice_number,
            "0000001025"
        );
    }
    // ANCHOR_END: tests

    // ANCHOR: buyer_test
    #[test]
    fn a_business_sale_from_1000_pesos_needs_the_buyers_details() {
        let mut till = Till::new();
        for _ in 0..3 {
            till.add(5).unwrap(); // ground coffee, ₱395: ₱1,185 in all
        }
        let mut buyer = BuyerInput {
            business: true,
            ..BuyerInput::default()
        };
        let refused = till.checkout(at(10, 5), &buyer, 32).unwrap_err();
        assert!(
            refused
                .to_string()
                .contains("needs the buyer's name, address and TIN")
        );
        assert_eq!(till.cart_view().total, "1,185.00"); // refused: the cart is still there

        buyer.name = "Cafe Uno Inc.".into();
        buyer.address = "88 Ayala Ave., Makati City".into();
        buyer.tin = "987-654-321".into();
        assert_eq!(
            till.checkout(at(10, 5), &buyer, 32).unwrap_err(),
            TillError::BadTin("987-654-321".into())
        );
        buyer.tin = "987-654-321-00000".into();
        let (invoice, view) = till.checkout(at(10, 6), &buyer, 32).unwrap();
        assert_eq!(invoice.number_text(), "0000001024"); // the refusals used no number
        assert!(view.receipt.contains("Cafe Uno Inc."));
        assert!(till.cart_view().lines.is_empty());
    }
    // ANCHOR_END: buyer_test
}
