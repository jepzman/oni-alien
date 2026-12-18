//! Book 1, Chapter 10 · Traits: an amount that knows how to print itself, and payment methods that share
//! one interface.
use std::fmt;

// ANCHOR: pesos
/// An amount in centavos that prints as pesos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Pesos(pub i64);

impl fmt::Display for Pesos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("₱{}.{:02}", self.0 / 100, self.0 % 100);
        f.pad(&text) // honours widths such as {:>10}
    }
}

impl From<i64> for Pesos {
    fn from(centavos: i64) -> Pesos {
        Pesos(centavos)
    }
}
// ANCHOR_END: pesos

// ANCHOR: trait
/// Anything a customer can pay with.
pub trait Tender {
    /// What the receipt says for this payment.
    fn label(&self) -> String;
    /// How much it pays.
    fn amount(&self) -> Pesos;
    /// Whether the till gives change for it. Only cash does, so that's the default.
    fn gives_change(&self) -> bool {
        false
    }
}
// ANCHOR_END: trait

// ANCHOR: impls
pub struct Cash {
    pub tendered: Pesos,
}

pub struct Card {
    pub last4: u16,
    pub amount: Pesos,
}

pub struct GCash {
    pub reference: u64,
    pub amount: Pesos,
}

impl Tender for Cash {
    fn label(&self) -> String {
        String::from("Cash")
    }
    fn amount(&self) -> Pesos {
        self.tendered
    }
    fn gives_change(&self) -> bool {
        true
    }
}

impl Tender for Card {
    fn label(&self) -> String {
        format!("Card ****{:04}", self.last4)
    }
    fn amount(&self) -> Pesos {
        self.amount
    }
}

impl Tender for GCash {
    fn label(&self) -> String {
        format!("GCash ref {}", self.reference)
    }
    fn amount(&self) -> Pesos {
        self.amount
    }
}
// ANCHOR_END: impls

// ANCHOR: line
/// One receipt line for any tender: works with every type that implements Tender.
pub fn receipt_line(tender: &dyn Tender) -> String {
    format!("{:<22}{:>10}", tender.label(), tender.amount())
}
// ANCHOR_END: line

// ANCHOR: settle
/// Settles a sale paid with several tenders. Ok(change) if they cover it; Err(still owed) if not.
/// Change can only come out of cash.
pub fn settle(due: Pesos, tenders: &[Box<dyn Tender>]) -> Result<Pesos, Pesos> {
    let mut paid = 0;
    let mut cash = 0;
    for tender in tenders {
        paid += tender.amount().0;
        if tender.gives_change() {
            cash += tender.amount().0;
        }
    }
    if paid < due.0 {
        return Err(Pesos(due.0 - paid));
    }
    let change = paid - due.0;
    Ok(Pesos(change.min(cash)))
}
// ANCHOR_END: settle

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn pesos_print_with_widths() {
        assert_eq!(Pesos(38_500).to_string(), "₱385.00");
        assert_eq!(format!("[{:>9}]", Pesos(5)), "[    ₱0.05]");
        assert_eq!(Pesos::from(100), Pesos(100));
    }

    #[test]
    fn split_payment() {
        let tenders: Vec<Box<dyn Tender>> = vec![
            Box::new(GCash {
                reference: 1_000_234_871,
                amount: Pesos(20_000),
            }),
            Box::new(Cash {
                tendered: Pesos(50_000),
            }),
        ];
        assert_eq!(settle(Pesos(38_500), &tenders), Ok(Pesos(31_500)));
        assert_eq!(settle(Pesos(80_000), &tenders), Err(Pesos(10_000)));
    }
    // ANCHOR_END: tests
}
