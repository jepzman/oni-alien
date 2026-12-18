#![allow(dead_code)] // keep the output to the one error this file is about

mod ledger {
    pub struct EntryLine {
        pub account: &'static str,
        pub debit: i64,
        pub credit: i64,
    }

    pub struct JournalEntry {
        lines: Vec<EntryLine>,
    }

    impl JournalEntry {
        pub fn new(lines: Vec<EntryLine>) -> Option<JournalEntry> {
            let debits: i64 = lines.iter().map(|l| l.debit).sum();
            let credits: i64 = lines.iter().map(|l| l.credit).sum();
            (debits == credits).then_some(JournalEntry { lines })
        }

        pub fn len(&self) -> usize {
            self.lines.len()
        }
    }
}

fn main() {
    use ledger::{EntryLine, JournalEntry};
    let lopsided = JournalEntry {
        lines: vec![
            EntryLine { account: "Cash", debit: 38_500, credit: 0 },
            EntryLine { account: "Sales", debit: 0, credit: 30_000 },
        ],
    };
    println!("{}", lopsided.len());
}
