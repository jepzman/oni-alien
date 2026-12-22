//! X and Z readings (Book 2, chapter 14): the till's own reports of what it sold since the last Z reading.
//! An X reading can be taken at any time and changes nothing. A Z reading closes the period: it's saved with the
//! next reset counter, and carries the accumulated grand total forward.
//! Book 4, chapter 2 moved this file here from pos-till, and the rules out of the SQL that computed them: the till's
//! store reads rows and saves the result, and `reading` decides what they add up to, without a database.
use pos_core::Money;

// ANCHOR: reading
/// One reading's figures. Voided sales are counted apart and left out of the sales figures.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub kind: ReadingKind,
    pub taken_at: String,
    /// The reset counter: the number this Z reading has, or the one the next Z reading will have.
    pub z_counter: u64,
    /// First and last invoice numbers in the period, voided ones included; None if there were no sales.
    pub invoices: Option<(u64, u64)>,
    pub sales: i64,
    pub gross: Money,
    pub vatable: Money,
    pub vat: Money,
    pub exempt: Money,
    pub zero_rated: Money,
    pub discounts: Money,
    pub net: Money,
    pub voids: i64,
    pub voided: Money,
    /// The accumulated grand total before and after this period: it only ever grows.
    pub old_grand_total: Money,
    pub new_grand_total: Money,
    /// The electronic journal's latest hash when the reading was taken (chapter 15), shortened for printing.
    pub journal_hash: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingKind {
    X,
    Z,
}
// ANCHOR_END: reading

// ANCHOR: render
/// The reading as text, `width` columns wide, for the screen and the printer.
pub fn render(r: &Reading, width: usize) -> String {
    let rule = "-".repeat(width);
    let row = |label: &str, value: String| {
        let gap = width
            .saturating_sub(label.len() + value.chars().count())
            .max(1);
        format!("{label}{}{value}\n", " ".repeat(gap))
    };
    let title = match r.kind {
        ReadingKind::X => "X READING",
        ReadingKind::Z => "Z READING",
    };
    let mut out = format!("{title:^width$}\n{:^width$}\n{rule}\n", r.taken_at);
    out += &row("Z counter", r.z_counter.to_string());
    match r.invoices {
        Some((first, last)) => {
            out += &row("First invoice", format!("{first:010}"));
            out += &row("Last invoice", format!("{last:010}"));
        }
        None => out += &row("Invoices", "none".into()),
    }
    out += &format!("{rule}\n");
    out += &row("Sales", r.sales.to_string());
    out += &row("Gross sales", r.gross.to_string());
    out += &row("Less discounts", r.discounts.to_string());
    out += &row("Net sales", r.net.to_string());
    out += &row("VATable sales", r.vatable.to_string());
    out += &row("VAT amount", r.vat.to_string());
    out += &row("VAT-exempt sales", r.exempt.to_string());
    out += &row("Zero-rated sales", r.zero_rated.to_string());
    out += &format!("{rule}\n");
    out += &row("Voids", r.voids.to_string());
    out += &row("Voided amount", r.voided.to_string());
    out += &format!("{rule}\n");
    out += &row("Old grand total", r.old_grand_total.to_string());
    out += &row("New grand total", r.new_grand_total.to_string());
    if let Some(hash) = &r.journal_hash {
        out += &format!("{rule}\n");
        out += &row("Journal", hash.clone());
    }
    out
}
// ANCHOR_END: render

// ANCHOR: core
/// What the last Z reading left behind: where the next period starts. The store reads it from the database.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Closed {
    /// The last Z reading's reset counter; 0 before the first.
    pub z_counter: u64,
    /// The highest invoice number a Z reading has covered; 0 before the first. A period is every invoice after it.
    pub covered_up_to: u64,
    /// The accumulated grand total after the last Z reading.
    pub grand_total: Money,
}

/// One invoice of the period, with the amounts it was saved with, and whether it was voided since.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sold {
    pub number: u64,
    pub voided: bool,
    pub gross: Money,
    pub vatable: Money,
    pub vat: Money,
    pub exempt: Money,
    pub zero_rated: Money,
    pub discount: Money,
    pub total: Money,
}

/// The reading of a period: what `sold` adds up to after `closed`. No I/O, so every rule is tested without SQLite.
pub fn reading(
    kind: ReadingKind,
    taken_at: &str,
    closed: Closed,
    sold: &[Sold],
    journal_hash: Option<&str>,
) -> Reading {
    let valid = || sold.iter().filter(|s| !s.voided);
    let sum = |amount: fn(&Sold) -> Money| valid().map(amount).sum::<Money>();
    let numbers = || sold.iter().map(|s| s.number);
    let net = sum(|s| s.total);
    Reading {
        kind,
        taken_at: taken_at.to_string(),
        z_counter: closed.z_counter + 1,
        invoices: numbers().min().zip(numbers().max()),
        sales: valid().count() as i64,
        gross: sum(|s| s.gross),
        vatable: sum(|s| s.vatable),
        vat: sum(|s| s.vat),
        exempt: sum(|s| s.exempt),
        zero_rated: sum(|s| s.zero_rated),
        discounts: sum(|s| s.discount),
        net,
        voids: sold.iter().filter(|s| s.voided).count() as i64,
        voided: sold.iter().filter(|s| s.voided).map(|s| s.total).sum(),
        old_grand_total: closed.grand_total,
        new_grand_total: closed.grand_total + net,
        journal_hash: journal_hash.map(|h| h.chars().take(16).collect()),
    }
}
// ANCHOR_END: core

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ANCHOR: tests
    fn sold(number: u64, total: i64, voided: bool) -> Sold {
        let total = Money::centavos(total);
        Sold {
            number,
            voided,
            gross: total,
            vatable: total,
            total,
            ..Sold::default()
        }
    }

    #[test]
    fn voids_are_counted_apart_and_left_out_of_the_sales() {
        let closed = Closed {
            z_counter: 4,
            covered_up_to: 1_030,
            grand_total: Money::centavos(100_000),
        };
        let sold = [
            sold(1_031, 15_000, false),
            sold(1_032, 8_500, true),
            sold(1_033, 30_000, false),
        ];
        let r = reading(
            ReadingKind::Z,
            "2026-12-15 21:00",
            closed,
            &sold,
            Some("0123456789abcdef0123"),
        );
        assert_eq!((r.z_counter, r.invoices), (5, Some((1_031, 1_033))));
        assert_eq!((r.sales, r.net), (2, Money::centavos(45_000)));
        assert_eq!((r.voids, r.voided), (1, Money::centavos(8_500)));
        assert_eq!(r.new_grand_total, Money::centavos(145_000));
        assert_eq!(r.journal_hash.as_deref(), Some("0123456789abcdef"));
    }

    #[test]
    fn an_empty_period_still_counts_and_carries_the_grand_total() {
        let closed = Closed {
            z_counter: 2,
            covered_up_to: 1_040,
            grand_total: Money::centavos(999),
        };
        let r = reading(ReadingKind::Z, "2026-12-17 21:00", closed, &[], None);
        assert_eq!((r.z_counter, r.invoices, r.sales), (3, None, 0));
        assert_eq!(r.old_grand_total, r.new_grand_total);
    }

    proptest! {
        /// Whatever was sold and voided, the grand total only grows, by exactly the net sales, and every invoice
        /// counts once, as a sale or as a void.
        #[test]
        fn the_grand_total_grows_by_the_net_sales(
            start in 0i64..100_000_000,
            sales in proptest::collection::vec((1i64..10_000_000, any::<bool>()), 0..50),
        ) {
            let sold: Vec<Sold> = sales.iter().enumerate()
                .map(|(i, &(total, voided))| sold(1_000 + i as u64, total, voided))
                .collect();
            let closed = Closed { grand_total: Money::centavos(start), ..Closed::default() };
            let r = reading(ReadingKind::X, "2026-12-15 13:00", closed, &sold, None);
            prop_assert!(r.new_grand_total >= r.old_grand_total);
            prop_assert_eq!(r.new_grand_total, r.old_grand_total + r.net);
            prop_assert_eq!(r.sales + r.voids, sold.len() as i64);
            // every invoice is either a sale or a void, never both and never neither
            let all: Money = sold.iter().map(|s| s.total).sum();
            prop_assert_eq!(r.net + r.voided, all);
        }
    }
    // ANCHOR_END: tests
}
