//! Books of accounts for the accountant (chapter 19): the general journal, the general ledger and the sales book,
//! as CSV files any spreadsheet or accounting program opens. They are views of the same journal and documents as
//! everything else, so they agree with the statements and the returns.
use pos_core::{Date, Money};
use sqlx::PgPool;

use crate::catalogue::api_amount;
use crate::db::Failure;
use crate::ledger::{self, date_text};
use crate::posting::{Refund, Sale, SaleLine, breakdown_of};

fn csv_text(rows: Vec<Vec<String>>) -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());
    for row in rows {
        writer.write_record(&row).expect("writing to memory");
    }
    String::from_utf8(writer.into_inner().expect("writing to memory")).expect("UTF-8 in, UTF-8 out")
}

fn amount(centavos: i64) -> String {
    if centavos == 0 {
        String::new()
    } else {
        api_amount(Money::centavos(centavos))
    }
}

// ANCHOR: journal
/// The general journal: every entry of the period in order, one row per line.
pub async fn general_journal(pool: &PgPool, from: Date, to: Date) -> Result<String, Failure> {
    let mut rows = vec![
        [
            "date",
            "entry",
            "memo",
            "source",
            "posted_by",
            "account",
            "account_name",
            "debit",
            "credit",
        ]
        .map(String::from)
        .to_vec(),
    ];
    for e in ledger::entries(pool, None, Some(from), Some(to)).await? {
        for l in e.lines {
            rows.push(vec![
                e.date.clone(),
                e.id.to_string(),
                e.memo.clone(),
                e.source.clone(),
                e.posted_by.clone(),
                l.account,
                l.name,
                l.debit.unwrap_or_default(),
                l.credit.unwrap_or_default(),
            ]);
        }
    }
    Ok(csv_text(rows))
}
// ANCHOR_END: journal

// ANCHOR: ledger
/// The general ledger: for each account with activity, its balance brought forward, every line of the period with
/// a running balance (debits less credits), and the balance carried forward.
pub async fn general_ledger(pool: &PgPool, from: Date, to: Date) -> Result<String, Failure> {
    let lines = sqlx::query!(
        r#"SELECT a.code, a.name, e.entry_date::text AS "date!", e.id, e.memo,
                  l.debit_centavos, l.credit_centavos,
                  (e.entry_date < $1::text::date) AS "before!"
           FROM journal_lines l
           JOIN journal_entries e ON e.id = l.entry_id
           JOIN accounts a ON a.code = l.account_code
           WHERE e.entry_date <= $2::text::date
           ORDER BY a.code, e.entry_date, e.id, l.line_no"#,
        date_text(from),
        date_text(to),
    )
    .fetch_all(pool)
    .await?;
    let mut rows = vec![
        [
            "account",
            "account_name",
            "date",
            "entry",
            "memo",
            "debit",
            "credit",
            "balance",
        ]
        .map(String::from)
        .to_vec(),
    ];
    let mut i = 0;
    while i < lines.len() {
        let (code, name) = (lines[i].code.clone(), lines[i].name.clone());
        let mut balance = 0;
        let mut in_period = Vec::new();
        while i < lines.len() && lines[i].code == code {
            let l = &lines[i];
            if l.before {
                balance += l.debit_centavos - l.credit_centavos;
            } else {
                in_period.push(l);
            }
            i += 1;
        }
        let money = |c: i64| api_amount(Money::centavos(c));
        let row = |date: String,
                   entry: String,
                   memo: &str,
                   debit: String,
                   credit: String,
                   balance: i64| {
            vec![
                code.clone(),
                name.clone(),
                date,
                entry,
                memo.to_string(),
                debit,
                credit,
                money(balance),
            ]
        };
        rows.push(row(
            date_text(from),
            String::new(),
            "Brought forward",
            String::new(),
            String::new(),
            balance,
        ));
        for l in in_period {
            balance += l.debit_centavos - l.credit_centavos;
            let (debit, credit) = (amount(l.debit_centavos), amount(l.credit_centavos));
            rows.push(row(
                l.date.clone(),
                l.id.to_string(),
                &l.memo,
                debit,
                credit,
                balance,
            ));
        }
        rows.push(row(
            date_text(to),
            String::new(),
            "Carried forward",
            String::new(),
            String::new(),
            balance,
        ));
    }
    Ok(csv_text(rows))
}
// ANCHOR_END: ledger

// ANCHOR: sales_book
/// The sales book: every invoice and credit memo of the period, with its breakdown as printed, in date order.
pub async fn sales_book(pool: &PgPool, from: Date, to: Date) -> Result<String, Failure> {
    let docs = sqlx::query!(
        r#"SELECT s.sold_on::text AS "date!", 'invoice' AS "kind!", s.till, s.invoice_no AS "number!",
                  s.document, NULL::text AS sale_document
           FROM till_sales s WHERE s.sold_on BETWEEN $1::text::date AND $2::text::date
           UNION ALL
           SELECT r.refunded_on::text, 'credit memo', r.till, r.memo_no, r.document, s.document
           FROM till_refunds r JOIN till_sales s USING (till, invoice_no)
           WHERE r.refunded_on BETWEEN $1::text::date AND $2::text::date
           ORDER BY 1, 3, 2 DESC, 4"#,
        date_text(from),
        date_text(to),
    )
    .fetch_all(pool)
    .await?;
    let mut rows = vec![
        [
            "date",
            "document",
            "till",
            "number",
            "buyer_tin",
            "buyer",
            "vatable_sales",
            "vat",
            "vat_exempt",
            "zero_rated",
            "discount",
            "amount",
        ]
        .map(String::from)
        .to_vec(),
    ];
    for d in docs {
        let (sale, sign) = match &d.sale_document {
            None => (
                serde_json::from_str::<Sale>(d.document.as_deref().unwrap_or_default())
                    .expect("valid"),
                1,
            ),
            Some(original) => {
                let sale: Sale = serde_json::from_str(original).expect("stored sales are valid");
                let refund: Refund =
                    serde_json::from_str(d.document.as_deref().unwrap_or_default())
                        .expect("stored refunds are valid");
                let lines = refund
                    .lines
                    .iter()
                    .map(|r| {
                        let sold = sale
                            .lines
                            .iter()
                            .find(|l| l.barcode == r.barcode)
                            .expect("checked when posted");
                        SaleLine {
                            quantity: r.quantity,
                            ..sold.clone()
                        }
                    })
                    .collect();
                (Sale { lines, ..sale }, -1)
            }
        };
        let b = breakdown_of(&sale)?;
        let signed = |m: Money| api_amount(Money::centavos(sign * m.as_centavos()));
        rows.push(vec![
            d.date,
            d.kind,
            d.till.unwrap_or_default(),
            format!("{:010}", d.number),
            sale.buyer
                .as_ref()
                .map(|b| b.tin.clone())
                .unwrap_or_default(),
            sale.buyer
                .as_ref()
                .map(|b| b.name.clone())
                .unwrap_or_default(),
            signed(b.vatable_sales),
            signed(b.vat_amount),
            signed(b.vat_exempt_sales),
            signed(b.zero_rated_sales),
            signed(b.less_discount),
            signed(b.amount_due),
        ]);
    }
    Ok(csv_text(rows))
}
// ANCHOR_END: sales_book
