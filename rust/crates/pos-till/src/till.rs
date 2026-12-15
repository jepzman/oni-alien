//! The till's state and logic, without Tauri: what the screen shows is computed here, from pos-core,
//! so it can be tested like any other Rust code.
use pos_core::sample::{at, line, shop};
use pos_core::{Buyer, InvoiceDraft, Line, TaxTreatment, VatStatus};
use serde::Serialize;

// ANCHOR: views
/// A product button on the till's screen. Sent to the web page as JSON.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProductView {
    pub id: usize,
    pub name: String,
    pub price: String,
    pub vat_marker: char,
}

/// The cart and its totals, ready to display: every amount is already formatted by pos-core.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CartView {
    pub lines: Vec<CartLineView>,
    pub vatable_sales: String,
    pub vat_amount: String,
    pub vat_exempt_sales: String,
    pub total: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CartLineView {
    pub name: String,
    pub quantity: u32,
    pub amount: String,
}
// ANCHOR_END: views

// ANCHOR: till
pub struct Till {
    catalogue: Vec<Line>, // one of each product, quantity 1
    cart: Vec<Line>,
}

impl Till {
    pub fn new() -> Till {
        use TaxTreatment::*;
        let catalogue = vec![
            line("Cappuccino 12 oz", 1, "150", Vatable, true),
            line("Iced coffee 16 oz", 1, "165", Vatable, true),
            line("Ensaymada, ube", 1, "85", Vatable, true),
            line("Pandesal, 10 pcs", 1, "50", Vatable, true),
            line("Lakatan bananas, kg", 1, "120", Exempt, true),
            line("Ground coffee 250 g", 1, "395", Vatable, false),
        ];
        Till {
            catalogue,
            cart: Vec::new(),
        }
    }

    pub fn catalogue(&self) -> Vec<ProductView> {
        self.catalogue
            .iter()
            .enumerate()
            .map(|(id, l)| ProductView {
                id,
                name: l.description.clone(),
                price: l.unit_price.to_string(),
                vat_marker: l.treatment.marker(),
            })
            .collect()
    }

    /// Adds one of product `id`; a second scan of the same product raises its quantity.
    pub fn add(&mut self, id: usize) -> Result<CartView, String> {
        let product = self.catalogue.get(id).ok_or(format!("no product {id}"))?;
        match self
            .cart
            .iter_mut()
            .find(|l| l.description == product.description)
        {
            Some(existing) => existing.quantity += 1,
            None => self.cart.push(product.clone()),
        }
        Ok(self.cart_view())
    }

    pub fn clear(&mut self) -> CartView {
        self.cart.clear();
        self.cart_view()
    }

    pub fn cart_view(&self) -> CartView {
        let draft = InvoiceDraft {
            at: at(9, 0),
            lines: self.cart.clone(),
            buyer: Buyer::Consumer,
            discount: None,
        };
        let rules = shop(VatStatus::VatRegistered).rules;
        let b = draft.breakdown(&rules, VatStatus::VatRegistered);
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

    // ANCHOR: tests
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

    #[test]
    fn unknown_products_are_refused_and_clear_empties_the_cart() {
        let mut till = Till::new();
        assert!(till.add(99).is_err());
        till.add(4).unwrap();
        assert_eq!(till.clear().total, "0.00");
    }
    // ANCHOR_END: tests
}
