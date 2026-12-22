//! The catalogue's changes, applied (Book 4, chapter 5). The back office's feed gives each product's full state at
//! the time it changed, numbered in order (`seq`); a change takes effect at `from`, which may be in the future. The
//! till keeps the changes it has pulled and, at any moment, applies those whose time has come.
use pos_core::{DateTime, Line, Money, TaxTreatment};
use pos_protocol::CatalogueChange;

// ANCHOR: types
/// A change as the till keeps it, parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub seq: i64,
    pub barcode: String,
    pub line: Line,
    pub from: DateTime,
}

/// A product on the till: its line, and the feed number of the change that last set it (0: never).
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub barcode: String,
    pub line: Line,
    pub seq: i64,
}
// ANCHOR_END: types

impl Change {
    /// A change from the feed, or why it can't be one.
    pub fn from_message(c: &CatalogueChange) -> Result<Change, String> {
        let treatment = match c.vat.as_str() {
            "V" => TaxTreatment::Vatable,
            "E" => TaxTreatment::Exempt,
            "Z" => TaxTreatment::ZeroRated,
            other => return Err(format!("change {}: {other:?} is not V, E or Z", c.seq)),
        };
        let price = Money::parse(&c.price).map_err(|e| format!("change {}: {e}", c.seq))?;
        let from = c
            .from
            .parse()
            .map_err(|_| format!("change {}: {:?} is not a time", c.seq, c.from))?;
        let line = Line {
            description: c.name.clone(),
            quantity: 1,
            unit_price: price,
            treatment,
            discountable: c.discountable,
        };
        Ok(Change {
            seq: c.seq,
            barcode: c.barcode.clone(),
            line,
            from,
        })
    }
}

// ANCHOR: apply
/// Applies every change due at `now` to `items`, in feed order, and returns the numbers of those it applied.
/// A change newer than what set a product replaces the product whole; a new barcode goes at the end. A change
/// *older* than what set the product (a price scheduled before a later rename, say) brings only its price: it
/// can't undo what happened after it was recorded.
pub fn apply_due(items: &mut Vec<Item>, pending: &[Change], now: DateTime) -> Vec<i64> {
    let mut due: Vec<&Change> = pending.iter().filter(|c| c.from <= now).collect();
    due.sort_by_key(|c| c.seq);
    for change in &due {
        match items.iter_mut().find(|i| i.barcode == change.barcode) {
            Some(item) if change.seq > item.seq => {
                (item.line, item.seq) = (change.line.clone(), change.seq);
            }
            Some(item) => item.line.unit_price = change.line.unit_price,
            None => items.push(Item {
                barcode: change.barcode.clone(),
                line: change.line.clone(),
                seq: change.seq,
            }),
        }
    }
    due.iter().map(|c| c.seq).collect()
}
// ANCHOR_END: apply

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime {
        text.parse().unwrap()
    }

    fn change(seq: i64, barcode: &str, name: &str, price: i64, from: &str) -> Change {
        let line = Line {
            description: name.into(),
            quantity: 1,
            unit_price: Money::centavos(price),
            treatment: TaxTreatment::Vatable,
            discountable: true,
        };
        Change {
            seq,
            barcode: barcode.into(),
            line,
            from: at(from),
        }
    }

    fn shown(items: &[Item]) -> Vec<(String, i64)> {
        items
            .iter()
            .map(|i| (i.line.description.clone(), i.line.unit_price.as_centavos()))
            .collect()
    }

    // ANCHOR: tests
    #[test]
    fn changes_wait_for_their_time() {
        let mut items = vec![];
        let pending = [
            change(
                1,
                "4801000000030",
                "Ensaymada, ube",
                8_500,
                "2026-12-15 08:00",
            ),
            change(
                2,
                "4801000000030",
                "Ensaymada, ube",
                9_000,
                "2026-12-20 06:00",
            ),
        ];
        assert_eq!(apply_due(&mut items, &pending, at("2026-12-18 12:00")), [1]);
        assert_eq!(shown(&items), [("Ensaymada, ube".into(), 8_500)]);
        // Offline on the 20th: the price still changes on time, from what the till pulled days ago.
        assert_eq!(
            apply_due(&mut items, &pending[1..], at("2026-12-20 06:00")),
            [2]
        );
        assert_eq!(shown(&items), [("Ensaymada, ube".into(), 9_000)]);
    }

    #[test]
    fn a_late_scheduled_price_doesnt_undo_a_later_rename() {
        let mut items = vec![];
        let pending = [
            change(
                1,
                "4801000000030",
                "Ensaymada, ube",
                8_500,
                "2026-12-15 08:00",
            ),
            change(
                2,
                "4801000000030",
                "Ensaymada, ube",
                9_000,
                "2027-01-01 06:00",
            ), // scheduled on the 18th
            change(
                3,
                "4801000000030",
                "Ensaymada, ube (large)",
                8_500,
                "2026-12-19 10:00",
            ), // renamed on the 19th
        ];
        apply_due(&mut items, &pending, at("2026-12-19 10:00"));
        apply_due(&mut items, &pending[1..2], at("2027-01-01 06:00"));
        assert_eq!(shown(&items), [("Ensaymada, ube (large)".into(), 9_000)]);
    }

    #[test]
    fn new_products_join_at_the_end() {
        let mut items = vec![];
        let pending = [
            change(
                1,
                "4801000000016",
                "Cappuccino 12 oz",
                15_000,
                "2026-12-15 08:00",
            ),
            change(
                2,
                "4801000000078",
                "Calamansi juice",
                9_500,
                "2026-12-15 08:00",
            ),
        ];
        apply_due(&mut items, &pending, at("2026-12-15 09:00"));
        assert_eq!(
            items.iter().map(|i| i.barcode.as_str()).collect::<Vec<_>>(),
            ["4801000000016", "4801000000078"]
        );
    }
    // ANCHOR_END: tests
}
