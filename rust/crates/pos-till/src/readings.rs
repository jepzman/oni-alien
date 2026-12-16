//! X and Z readings (Book 2, chapter 14): the till's own reports of what it sold since the last Z reading.
//! An X reading can be taken at any time and changes nothing. A Z reading closes the period: it's saved with the
//! next reset counter, and carries the accumulated grand total forward.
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
