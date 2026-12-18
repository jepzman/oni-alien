//! The invoice as plain text, for a thermal receipt printer (32 columns on 58 mm paper, 42 or 48 on 80 mm).
//!
//! Layout, top to bottom: seller block, machine block, the word INVOICE with its number and date, the lines,
//! the totals, the VAT breakdown, "sold to", the discount holder, the software provider and the footer.

use crate::Money;
use crate::invoice::{Buyer, DiscountKind, Invoice};
use crate::tax::VatStatus;

/// The narrowest layout supported (58 mm paper).
pub const MIN_WIDTH: usize = 32;

/// Renders the invoice `width` characters wide (at least [`MIN_WIDTH`]).
pub fn render(inv: &Invoice, width: usize) -> String {
    assert!(
        width >= MIN_WIDTH,
        "receipt width must be at least {MIN_WIDTH}"
    );
    let mut r = Receipt {
        width,
        out: String::new(),
    };
    let s = &inv.seller;
    let a = &inv.amounts;
    let vat = s.vat_status == VatStatus::VatRegistered;

    // Seller
    match &s.business_name {
        Some(business) => {
            r.center(business);
            r.center(&format!("Operated by {}", s.registered_name));
        }
        None => r.center(&s.registered_name),
    }
    r.center(&s.address);
    let label = if vat {
        "VAT REG TIN"
    } else {
        "NON-VAT REG TIN"
    };
    r.center(&format!("{label}: {}", s.tin));
    r.center(&format!("MIN: {}", inv.pos.min));
    r.center(&format!("SN: {}", inv.pos.serial_no));
    r.blank();
    r.center("INVOICE");
    r.pair("Invoice No.", &inv.number_text());
    r.pair("Date", &inv.draft.at.to_string());
    r.rule();

    // Lines
    for line in &inv.draft.lines {
        r.wrap(&line.description);
        let detail = format!("  {} x {}", line.quantity, line.unit_price);
        let marker = if vat { line.treatment.marker() } else { ' ' };
        r.pair(&detail, &format!("{} {marker}", line.amount()));
    }
    r.rule();

    // Totals
    let items: u32 = inv.draft.lines.iter().map(|l| l.quantity).sum();
    r.pair(&format!("{items} item(s)"), "");
    if a.less_vat.is_zero() && a.less_discount.is_zero() {
        r.money("TOTAL", a.amount_due);
    } else {
        r.money("Total sales", a.gross);
        if vat {
            r.money(&format!("Less: VAT {}%", inv.vat_percent), -a.less_vat);
        }
        let who = match inv.draft.discount.as_ref().map(|d| d.kind) {
            Some(DiscountKind::Pwd) => "PWD",
            _ => "SC",
        };
        r.money(
            &format!("Less: {who} disc. {}%", inv.discount_percent),
            -a.less_discount,
        );
        r.money("AMOUNT DUE", a.amount_due);
    }
    r.rule();

    // VAT breakdown
    if vat {
        r.money("VATable sales", a.vatable_sales);
        r.money(&format!("VAT amount ({}%)", inv.vat_percent), a.vat_amount);
        r.money("VAT-exempt sales", a.vat_exempt_sales);
        r.money("Zero-rated sales", a.zero_rated_sales);
        r.rule();
    }

    // Sold to
    match &inv.draft.buyer {
        Buyer::Business(Some(b)) => {
            r.wrap(&format!("Sold to: {}", b.name));
            r.wrap(&format!("Address: {}", b.address));
            r.wrap(&format!("TIN: {}", b.tin));
        }
        _ => {
            r.field("Sold to");
            r.field("Address");
            r.field("TIN");
        }
    }

    // Discount holder
    if let Some(d) = &inv.draft.discount {
        r.rule();
        let (title, id) = match d.kind {
            DiscountKind::SeniorCitizen => ("Senior citizen", "OSCA ID No."),
            DiscountKind::Pwd => ("Person with disability", "PWD ID No."),
        };
        r.wrap(&format!("{title}: {}", d.holder_name));
        r.wrap(&format!("{id}: {}", d.id_no));
        match &d.holder_tin {
            Some(tin) => r.wrap(&format!("TIN: {tin}")),
            None => r.field("TIN"),
        }
        r.field("Signature");
    }
    r.rule();

    // Software provider and machine registration
    let p = &inv.provider;
    r.wrap(&format!("POS provider: {}", p.name));
    r.wrap(&p.address);
    r.wrap(&format!("TIN: {}", p.tin));
    r.wrap(&format!("Accred. No.: {}", p.accreditation_no));
    r.wrap(&format!("Date issued: {}", p.accreditation_date));
    r.wrap(&format!("Ack. Cert. No.: {}", inv.pos.certificate_no));
    r.wrap(&format!("Date issued: {}", inv.pos.certificate_date));
    r.blank();

    // Footer
    if !vat {
        r.center("THIS DOCUMENT IS NOT VALID");
        r.center("FOR CLAIM OF INPUT TAX");
    }
    r.center("Thank you!");
    r.out
}

struct Receipt {
    width: usize,
    out: String,
}

impl Receipt {
    fn push(&mut self, line: &str) {
        self.out.push_str(line.trim_end());
        self.out.push('\n');
    }

    fn blank(&mut self) {
        self.out.push('\n');
    }

    fn rule(&mut self) {
        let line = "-".repeat(self.width);
        self.push(&line);
    }

    fn center(&mut self, text: &str) {
        for piece in wrap(text, self.width) {
            let line = format!("{piece:^w$}", w = self.width);
            self.push(&line);
        }
    }

    fn wrap(&mut self, text: &str) {
        for piece in wrap(text, self.width) {
            self.push(&piece);
        }
    }

    /// `left ......... right`, right-aligned. Wraps the left part if both don't fit.
    fn pair(&mut self, left: &str, right: &str) {
        let room = self.width.saturating_sub(right.chars().count() + 1);
        let mut pieces = wrap(left, room.max(1));
        let last = pieces.pop().unwrap_or_default();
        for piece in pieces {
            self.push(&piece);
        }
        let gap = self.width - last.chars().count() - right.chars().count();
        let line = format!("{last}{}{right}", " ".repeat(gap));
        self.push(&line);
    }

    fn money(&mut self, label: &str, amount: Money) {
        // Leave two columns on the right so totals line up with the V/E/Z markers above.
        self.pair(label, &format!("{amount}  "));
    }

    /// A label with a line to write on, for details filled in by hand.
    fn field(&mut self, label: &str) {
        let line = format!(
            "{label}: {}",
            "_".repeat(self.width.saturating_sub(label.chars().count() + 2))
        );
        self.push(&line);
    }
}

/// Word-wraps `text` to `width` columns; words longer than a line are cut.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let mut word: String = word.to_string();
        while word.chars().count() > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let head: String = word.chars().take(width).collect();
            word = word.chars().skip(width).collect();
            lines.push(head);
        }
        let needed = if current.is_empty() {
            word.chars().count()
        } else {
            current.chars().count() + 1 + word.chars().count()
        };
        if needed > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(&word);
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn wraps_words_and_cuts_long_ones() {
        assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
        assert_eq!(wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(wrap("", 4), vec![""]);
    }
}
