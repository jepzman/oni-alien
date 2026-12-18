//! Double-entry bookkeeping: every sale becomes a journal entry whose debits equal its credits, posted to a
//! ledger that can only grow. Mistakes are corrected by reversing entries, never by editing.
//!
//! The chart of accounts is a small, simplified one for a shop's sales; the account names and how the
//! senior citizen / PWD discount is booked are to be confirmed with an accountant (docs/pos-reference.md).

use std::collections::BTreeMap;
use std::fmt;

use crate::Money;
use crate::invoice::{DateTime, Invoice};

// ANCHOR: accounts
/// The accounts a sale touches. Assets go up with a debit; income and liabilities go up with a credit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Account {
    /// Asset: money in the till's drawer.
    Cash,
    /// Asset: card and e-wallet payments the bank has yet to pay out.
    PaymentsReceivable,
    /// Income: VATable sales, net of VAT.
    SalesVatable,
    /// Income: VAT-exempt sales, including discounted senior citizen and PWD items.
    SalesVatExempt,
    /// Income: zero-rated sales.
    SalesZeroRated,
    /// Contra-income: senior citizen and PWD discounts given.
    SalesDiscounts,
    /// Liability: VAT collected from customers, owed to the BIR.
    OutputVat,
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Account::Cash => "Cash on hand",
            Account::PaymentsReceivable => "Card and e-wallet receivable",
            Account::SalesVatable => "Sales, VATable",
            Account::SalesVatExempt => "Sales, VAT-exempt",
            Account::SalesZeroRated => "Sales, zero-rated",
            Account::SalesDiscounts => "Sales discounts (SC/PWD)",
            Account::OutputVat => "Output VAT payable",
        };
        f.pad(name)
    }
}
// ANCHOR_END: accounts

// ANCHOR: entry
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

/// One line of a journal entry: an amount on one side of one account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryLine {
    pub account: Account,
    pub side: Side,
    pub amount: Money,
}

/// A journal entry. Its fields are private and `new` is the only way to make one, so every
/// `JournalEntry` that exists balances.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    at: DateTime,
    memo: String,
    lines: Vec<EntryLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    /// Debits and credits differ by this much (debits minus credits).
    Unbalanced(Money),
    /// An entry needs at least one debit and one credit.
    TooFewLines,
    /// Amounts on entry lines must be positive; the side says which way they go.
    NotPositive(Account),
    /// There is no entry with this number.
    NoSuchEntry(usize),
}

impl JournalEntry {
    pub fn new(
        at: DateTime,
        memo: &str,
        lines: Vec<EntryLine>,
    ) -> Result<JournalEntry, LedgerError> {
        let has = |side| lines.iter().any(|l: &EntryLine| l.side == side);
        if !has(Side::Debit) || !has(Side::Credit) {
            return Err(LedgerError::TooFewLines);
        }
        if let Some(bad) = lines.iter().find(|l| l.amount <= Money::ZERO) {
            return Err(LedgerError::NotPositive(bad.account));
        }
        let total = |side| {
            lines
                .iter()
                .filter(|l| l.side == side)
                .map(|l| l.amount)
                .sum::<Money>()
        };
        let difference = total(Side::Debit) - total(Side::Credit);
        if !difference.is_zero() {
            return Err(LedgerError::Unbalanced(difference));
        }
        Ok(JournalEntry {
            at,
            memo: memo.to_string(),
            lines,
        })
    }

    pub fn at(&self) -> DateTime {
        self.at
    }

    pub fn memo(&self) -> &str {
        &self.memo
    }

    pub fn lines(&self) -> &[EntryLine] {
        &self.lines
    }
}
// ANCHOR_END: entry

// ANCHOR: sale
/// The journal entry for an issued invoice, paid into `paid_to` (Cash, or PaymentsReceivable for cards).
///
/// Debit what was received and the discount given; credit the sales (net of VAT) and the VAT owed.
/// The invoice's own arithmetic guarantees the two sides are equal; `new` checks it anyway.
pub fn sale_entry(invoice: &Invoice, paid_to: Account) -> JournalEntry {
    let a = &invoice.amounts;
    let candidates = [
        (paid_to, Side::Debit, a.amount_due),
        (Account::SalesDiscounts, Side::Debit, a.less_discount),
        (Account::SalesVatable, Side::Credit, a.vatable_sales),
        (Account::SalesVatExempt, Side::Credit, a.vat_exempt_sales),
        (Account::SalesZeroRated, Side::Credit, a.zero_rated_sales),
        (Account::OutputVat, Side::Credit, a.vat_amount),
    ];
    let lines = candidates
        .into_iter()
        .filter(|(_, _, amount)| !amount.is_zero())
        .map(|(account, side, amount)| EntryLine {
            account,
            side,
            amount,
        })
        .collect();
    let memo = format!("Invoice {}", invoice.number_text());
    JournalEntry::new(invoice.draft.at, &memo, lines)
        .expect("an invoice's breakdown always balances")
}
// ANCHOR_END: sale

// ANCHOR: ledger
/// The ledger: entries in the order they were posted. There is no way to change or remove one.
#[derive(Debug, Default)]
pub struct Ledger {
    entries: Vec<JournalEntry>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    /// Posts an entry and returns its number.
    pub fn post(&mut self, entry: JournalEntry) -> usize {
        self.entries.push(entry);
        self.entries.len() - 1
    }

    pub fn entries(&self) -> &[JournalEntry] {
        &self.entries
    }

    /// Cancels entry `number` by posting its mirror image: every debit becomes a credit and the other way round.
    pub fn reverse(&mut self, number: usize, at: DateTime) -> Result<usize, LedgerError> {
        let original = self
            .entries
            .get(number)
            .ok_or(LedgerError::NoSuchEntry(number))?;
        let lines = original
            .lines
            .iter()
            .map(|l| EntryLine {
                side: if l.side == Side::Debit {
                    Side::Credit
                } else {
                    Side::Debit
                },
                ..*l
            })
            .collect();
        let memo = format!("Reversal of entry {number} ({})", original.memo);
        let entry = JournalEntry::new(at, &memo, lines)?;
        Ok(self.post(entry))
    }

    /// Each account's balance, debits minus credits (so income and liabilities come out negative).
    pub fn trial_balance(&self) -> BTreeMap<Account, Money> {
        let mut balances = BTreeMap::new();
        for line in self.entries.iter().flat_map(|e| &e.lines) {
            let signed = if line.side == Side::Debit {
                line.amount
            } else {
                -line.amount
            };
            *balances.entry(line.account).or_insert(Money::ZERO) += signed;
        }
        balances
    }
}
// ANCHOR_END: ledger

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invoice::Date;

    fn at() -> DateTime {
        DateTime::new(Date::new(2026, 12, 15).unwrap(), 9, 42).unwrap()
    }

    fn line(account: Account, side: Side, pesos: i64) -> EntryLine {
        EntryLine {
            account,
            side,
            amount: Money::pesos(pesos),
        }
    }

    #[test]
    fn unbalanced_entries_cannot_be_made() {
        let lines = vec![
            line(Account::Cash, Side::Debit, 100),
            line(Account::SalesVatable, Side::Credit, 90),
        ];
        assert_eq!(
            JournalEntry::new(at(), "short", lines),
            Err(LedgerError::Unbalanced(Money::pesos(10)))
        );
        let one_sided = vec![line(Account::Cash, Side::Debit, 100)];
        assert_eq!(
            JournalEntry::new(at(), "one", one_sided),
            Err(LedgerError::TooFewLines)
        );
    }

    #[test]
    fn reversal_brings_balances_back_to_zero() {
        let mut ledger = Ledger::new();
        let lines = vec![
            line(Account::Cash, Side::Debit, 112),
            line(Account::SalesVatable, Side::Credit, 100),
            line(Account::OutputVat, Side::Credit, 12),
        ];
        let n = ledger.post(JournalEntry::new(at(), "sale", lines).unwrap());
        assert_eq!(ledger.trial_balance()[&Account::Cash], Money::pesos(112));
        ledger.reverse(n, at()).unwrap();
        assert!(ledger.trial_balance().values().all(|m| m.is_zero()));
        assert_eq!(ledger.entries().len(), 2); // nothing was deleted
    }
}
