//! Book 1, Chapter 4 · Structs, enums and methods: the POS's first types.

// ANCHOR: treatment
/// How a product is treated for VAT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxTreatment {
    Vatable,
    Exempt,
    ZeroRated,
}

impl TaxTreatment {
    /// The letter printed after the amount on each invoice line.
    pub fn marker(self) -> char {
        match self {
            TaxTreatment::Vatable => 'V',
            TaxTreatment::Exempt => 'E',
            TaxTreatment::ZeroRated => 'Z',
        }
    }
}
// ANCHOR_END: treatment

// ANCHOR: barcode
/// An EAN-13 barcode, as printed under the stripes: 13 digits, the last a check digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Barcode(pub u64);

impl Barcode {
    /// Whether the 13th digit is the right check digit for the first 12 (a misread scan usually isn't).
    pub fn is_valid(self) -> bool {
        if self.0 > 9_999_999_999_999 {
            return false;
        }
        let check = self.0 % 10;
        let mut rest = self.0 / 10; // the first 12 digits
        let mut sum = 0;
        for position in 0..12 {
            let digit = rest % 10; // from the right: positions 12, 11, … 1
            rest /= 10;
            sum += if position % 2 == 0 { digit * 3 } else { digit };
        }
        (10 - sum % 10) % 10 == check
    }
}
// ANCHOR_END: barcode

// ANCHOR: product
/// Something the shop sells.
#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub name: String,
    pub price_centavos: i64,
    pub treatment: TaxTreatment,
    pub barcode: Option<Barcode>,
}

impl Product {
    /// A product with no barcode yet (made in the shop, like an ensaymada).
    pub fn new(name: String, price_centavos: i64, treatment: TaxTreatment) -> Product {
        Product {
            name,
            price_centavos,
            treatment,
            barcode: None,
        }
    }

    /// The shelf label: name, price and the VAT marker.
    pub fn label(&self) -> String {
        let p = self.price_centavos;
        format!(
            "{} ₱{}.{:02} {}",
            self.name,
            p / 100,
            p % 100,
            self.treatment.marker()
        )
    }
}
// ANCHOR_END: product

// ANCHOR: payment
/// An e-wallet the shop accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wallet {
    GCash,
    Maya,
}

/// How the customer paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payment {
    Cash { tendered: i64 },
    Card { last4: u16 },
    EWallet { wallet: Wallet, reference: u64 },
}

impl Payment {
    /// The change to give for an amount due, or None if the payment doesn't cover it.
    pub fn change_for(self, due: i64) -> Option<i64> {
        match self {
            Payment::Cash { tendered } if tendered >= due => Some(tendered - due),
            Payment::Cash { .. } => None,
            Payment::Card { .. } | Payment::EWallet { .. } => Some(0),
        }
    }

    /// One line for the receipt.
    pub fn describe(self) -> String {
        match self {
            Payment::Cash { tendered } => {
                format!("cash, {}.{:02} tendered", tendered / 100, tendered % 100)
            }
            Payment::Card { last4 } => format!("card ending {last4:04}"),
            Payment::EWallet { wallet, reference } => format!("{wallet:?}, ref. {reference}"),
        }
    }
}
// ANCHOR_END: payment

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn check_digits() {
        assert!(Barcode(4_801_234_567_897).is_valid());
        assert!(!Barcode(4_801_234_567_898).is_valid()); // last digit misread
        assert!(!Barcode(48_012_345_678_970).is_valid()); // 14 digits
    }

    #[test]
    fn change_only_for_enough_cash() {
        assert_eq!(
            Payment::Cash { tendered: 100_000 }.change_for(38_500),
            Some(61_500)
        );
        assert_eq!(Payment::Cash { tendered: 20_000 }.change_for(38_500), None);
        assert_eq!(Payment::Card { last4: 4242 }.change_for(38_500), Some(0));
    }

    #[test]
    fn shelf_label() {
        let bread = Product::new(String::from("Ensaymada, ube"), 8_500, TaxTreatment::Vatable);
        assert_eq!(bread.label(), "Ensaymada, ube ₱85.00 V");
    }
    // ANCHOR_END: tests
}
