//! Tax returns data (chapter 18): the figures the shop's accountant needs for its BIR returns, worked out from the
//! tills' own documents with `pos-core`, the code that printed the invoices, and checked against the ledger.
//! Nothing here is filed: the rates, forms and fields are as this series understands them on the date of writing,
//! and what isn't confirmed is marked "to verify" in docs/pos-reference.md.
use pos_core::invoice::Breakdown;
use pos_core::{Date, Money};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::catalogue::{FieldError, Refused, api_amount};
use crate::db::Failure;
use crate::ledger::{self, ValidEntry, date_text, parse_date};
use crate::posting::{Refund, Sale, SaleLine, breakdown_of};

// ANCHOR: quarter
/// A calendar quarter, "2026-Q4": the period of the quarterly returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quarter {
    pub year: u16,
    pub number: u8,
}

impl Quarter {
    pub fn parse(text: &str) -> Option<Quarter> {
        let (year, q) = text.trim().split_once("-Q")?;
        let (year, number) = (year.parse().ok()?, q.parse().ok()?);
        (1..=4)
            .contains(&number)
            .then_some(Quarter { year, number })
    }

    pub fn first_day(self) -> Date {
        Date::new(self.year, self.number * 3 - 2, 1).expect("a valid month")
    }

    pub fn last_day(self) -> Date {
        let month = self.number * 3;
        let day = if matches!(month, 6 | 9) { 30 } else { 31 };
        Date::new(self.year, month, day).expect("a valid month end")
    }

    pub fn text(self) -> String {
        format!("{}-Q{}", self.year, self.number)
    }
}
// ANCHOR_END: quarter

// ANCHOR: types
/// The sales side of the quarterly VAT return (BIR Form 2550Q), and the input VAT on purchases.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VatReturn {
    pub quarter: String,
    pub vatable_sales: String,
    pub output_vat: String,
    pub zero_rated_sales: String,
    pub exempt_sales: String,
    pub total_sales: String,
    pub input_vat: String,
    /// Output VAT less input VAT; negative means more input VAT than output VAT, carried over (to verify).
    pub vat_payable: String,
    /// The output VAT in the ledger for the quarter, which must equal `output_vat`.
    pub ledger_output_vat: String,
    pub matches_ledger: bool,
}

/// What a non-VAT shop would declare on the quarterly percentage tax return (BIR Form 2551Q).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PercentageTax {
    pub quarter: String,
    pub gross_sales: String,
    pub rate_percent: i64,
    pub tax: String,
}

/// One line of the summary list of sales: a business buyer by TIN, or all sales to consumers together.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SalesListRow {
    pub tin: Option<String>,
    pub name: String,
    pub exempt: String,
    pub zero_rated: String,
    pub taxable: String,
    pub output_vat: String,
}

/// A certificate of creditable tax withheld at source (BIR Form 2307), as received from a business buyer.
#[derive(Debug, Deserialize)]
pub struct Certificate {
    pub till: String,
    pub invoice: u64,
    pub received_on: String,
    pub payor_tin: String,
    pub payor_name: String,
    pub atc: String,
    pub income: String,
    pub withheld: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CertificateRow {
    pub till: String,
    pub invoice: i64,
    pub received_on: String,
    pub payor_tin: String,
    pub payor_name: String,
    pub atc: String,
    pub income: String,
    pub withheld: String,
}
// ANCHOR_END: types

fn invalid(field: &'static str, message: String) -> Failure {
    Refused::Invalid(vec![FieldError { field, message }]).into()
}

// ANCHOR: documents
/// Every sale and refund of the quarter, worked out again: (buyer, breakdown), refunds with their sale's buyer
/// and their amounts negative, so that summing gives the quarter's net figures.
async fn documents(
    pool: &PgPool,
    q: Quarter,
) -> Result<Vec<(Option<(String, String)>, Breakdown)>, Failure> {
    let (from, to) = (date_text(q.first_day()), date_text(q.last_day()));
    let mut out = Vec::new();
    let sales = sqlx::query_scalar!(
        "SELECT document FROM till_sales WHERE sold_on BETWEEN $1::text::date AND $2::text::date",
        from,
        to
    )
    .fetch_all(pool)
    .await?;
    for document in sales {
        let sale: Sale = serde_json::from_str(&document).expect("stored sales are valid");
        let buyer = sale.buyer.as_ref().map(|b| (b.tin.clone(), b.name.clone()));
        out.push((buyer, breakdown_of(&sale)?));
    }
    let refunds = sqlx::query!(
        r#"SELECT r.document AS refund, s.document AS sale
           FROM till_refunds r JOIN till_sales s USING (till, invoice_no)
           WHERE r.refunded_on BETWEEN $1::text::date AND $2::text::date"#,
        from,
        to
    )
    .fetch_all(pool)
    .await?;
    for row in refunds {
        let sale: Sale = serde_json::from_str(&row.sale).expect("stored sales are valid");
        let refund: Refund = serde_json::from_str(&row.refund).expect("stored refunds are valid");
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
        let b = breakdown_of(&Sale {
            lines,
            ..sale.clone()
        })?;
        let buyer = sale.buyer.as_ref().map(|b| (b.tin.clone(), b.name.clone()));
        out.push((buyer, negate(b)));
    }
    Ok(out)
}

fn negate(b: Breakdown) -> Breakdown {
    Breakdown {
        gross: -b.gross,
        vatable_sales: -b.vatable_sales,
        vat_amount: -b.vat_amount,
        vat_exempt_sales: -b.vat_exempt_sales,
        zero_rated_sales: -b.zero_rated_sales,
        less_vat: -b.less_vat,
        less_discount: -b.less_discount,
        amount_due: -b.amount_due,
    }
}

/// An account's credits less debits (or debits less credits) over the quarter, from the ledger.
async fn ledger_net(
    pool: &PgPool,
    account: &str,
    q: Quarter,
    credit_normal: bool,
) -> Result<Money, Failure> {
    let net = sqlx::query_scalar!(
        r#"SELECT coalesce(sum(l.credit_centavos - l.debit_centavos), 0)::bigint AS "net!"
           FROM journal_lines l JOIN journal_entries e ON e.id = l.entry_id
           WHERE l.account_code = $1 AND e.entry_date BETWEEN $2::text::date AND $3::text::date
             AND e.source <> 'closing'"#,
        account,
        date_text(q.first_day()),
        date_text(q.last_day()),
    )
    .fetch_one(pool)
    .await?;
    Ok(Money::centavos(if credit_normal { net } else { -net }))
}
// ANCHOR_END: documents

// ANCHOR: vat_return
/// The quarter's VAT figures. Sales are summed from the documents, with the discounted senior citizen and PWD
/// items in exempt sales at their price net of VAT (Book 1, chapter 23); the output VAT must equal the ledger's.
pub async fn vat_return(pool: &PgPool, q: Quarter) -> Result<VatReturn, Failure> {
    let docs = documents(pool, q).await?;
    let sum = |f: fn(&Breakdown) -> Money| docs.iter().map(|(_, b)| f(b)).sum::<Money>();
    let vatable = sum(|b| b.vatable_sales);
    let output_vat = sum(|b| b.vat_amount);
    let zero_rated = sum(|b| b.zero_rated_sales);
    let exempt = sum(|b| b.vat_exempt_sales);
    let input_vat = ledger_net(pool, "1300", q, false).await?;
    let ledger_vat = ledger_net(pool, "2100", q, true).await?;
    Ok(VatReturn {
        quarter: q.text(),
        vatable_sales: api_amount(vatable),
        output_vat: api_amount(output_vat),
        zero_rated_sales: api_amount(zero_rated),
        exempt_sales: api_amount(exempt),
        total_sales: api_amount(vatable + zero_rated + exempt),
        input_vat: api_amount(input_vat),
        vat_payable: api_amount(output_vat - input_vat),
        ledger_output_vat: api_amount(ledger_vat),
        matches_ledger: ledger_vat == output_vat,
    })
}
// ANCHOR_END: vat_return

// ANCHOR: percentage_tax
/// The percentage tax rate for non-VAT sellers, as dated data: 3%, lowered to 1% from 1 July 2020 to 30 June 2023
/// by the CREATE Act (to verify, CPA question 15).
pub fn percentage_tax_percent(on: Date) -> i64 {
    let lowered = (
        Date::new(2020, 7, 1).expect("valid"),
        Date::new(2023, 6, 30).expect("valid"),
    );
    if lowered.0 <= on && on <= lowered.1 {
        1
    } else {
        3
    }
}

/// What a non-VAT shop would pay: the rate on its gross sales for the quarter, less refunds. The amounts due
/// already exclude statutory discounts; whether the base is before or after them is part of CPA question 7.
pub async fn percentage_tax(pool: &PgPool, q: Quarter) -> Result<PercentageTax, Failure> {
    let docs = documents(pool, q).await?;
    let gross: Money = docs.iter().map(|(_, b)| b.amount_due).sum();
    let rate = percentage_tax_percent(q.last_day());
    Ok(PercentageTax {
        quarter: q.text(),
        gross_sales: api_amount(gross),
        rate_percent: rate,
        tax: api_amount(gross.mul_ratio(rate, 100)),
    })
}
// ANCHOR_END: percentage_tax

// ANCHOR: sales_list
/// The summary list of sales: one row per business buyer's TIN, and one for all sales without a buyer's TIN.
pub async fn summary_list_of_sales(
    pool: &PgPool,
    q: Quarter,
) -> Result<Vec<SalesListRow>, Failure> {
    let mut rows: std::collections::BTreeMap<Option<String>, (String, Breakdown)> =
        Default::default();
    for (buyer, b) in documents(pool, q).await? {
        let (tin, name) = match buyer {
            Some((tin, name)) => (Some(tin), name),
            None => (None, "Sales to customers without a TIN".to_string()),
        };
        let row = rows
            .entry(tin)
            .or_insert_with(|| (name, Breakdown::default()));
        row.1.vat_exempt_sales += b.vat_exempt_sales;
        row.1.zero_rated_sales += b.zero_rated_sales;
        row.1.vatable_sales += b.vatable_sales;
        row.1.vat_amount += b.vat_amount;
    }
    Ok(rows
        .into_iter()
        .map(|(tin, (name, b))| SalesListRow {
            tin,
            name,
            exempt: api_amount(b.vat_exempt_sales),
            zero_rated: api_amount(b.zero_rated_sales),
            taxable: api_amount(b.vatable_sales),
            output_vat: api_amount(b.vat_amount),
        })
        .collect())
}
// ANCHOR_END: sales_list

// ANCHOR: certificate
/// Records a 2307 against the invoice it was withheld from. The buyer handed it over at the till instead of
/// part of the cash, so the entry is Dr creditable withholding tax, Cr cash on hand, and the day's cash count
/// expects that much less in the drawer.
pub async fn record_certificate(
    pool: &PgPool,
    c: Certificate,
    posted_by: &str,
) -> Result<ledger::Entry, Failure> {
    let date = parse_date(&c.received_on)
        .ok_or_else(|| invalid("received_on", format!("{:?} is not a date", c.received_on)))?;
    let amount = |field, text: &str| {
        Money::parse(text)
            .ok()
            .filter(|m| *m > Money::ZERO)
            .ok_or_else(|| invalid(field, format!("{text:?} is not an amount")))
    };
    let (income, withheld) = (
        amount("income", &c.income)?,
        amount("withheld", &c.withheld)?,
    );
    let invoice_no = c.invoice as i64;
    let mut tx = pool.begin().await?;
    let sale = sqlx::query!(
        "SELECT document, buyer_tin, paid_with FROM till_sales WHERE till = $1 AND invoice_no = $2",
        c.till,
        invoice_no
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| Refused::Missing(format!("{} has no invoice {invoice_no:010}", c.till)))?;
    if sale.buyer_tin.as_deref() != Some(c.payor_tin.as_str()) {
        return Err(invalid(
            "payor_tin",
            format!(
                "invoice {invoice_no:010} wasn't issued to TIN {}",
                c.payor_tin
            ),
        ));
    }
    let doc: Sale = serde_json::from_str(&sale.document).expect("stored sales are valid");
    let b = breakdown_of(&doc)?;
    // The tax is withheld on the sale's amount net of VAT (to verify, CPA question 16).
    let net = b.amount_due - b.vat_amount;
    if income != net {
        return Err(invalid(
            "income",
            format!("invoice {invoice_no:010} came to {net} net of VAT, not {income}"),
        ));
    }
    if sale.paid_with != "cash" {
        return Err(invalid(
            "invoice",
            "only cash sales are paid partly by certificate here".into(),
        ));
    }
    let entry = ValidEntry {
        date,
        memo: format!(
            "BIR 2307 from {} ({}), {} invoice {invoice_no:010}",
            c.payor_name.trim(),
            c.atc,
            c.till
        ),
        lines: vec![
            ("1400".into(), withheld, Money::ZERO),
            ("1010".into(), Money::ZERO, withheld),
        ],
    };
    let entry_id =
        ledger::post_in(&mut tx, &entry, "withholding certificate", None, posted_by).await?;
    let inserted = sqlx::query!(
        "INSERT INTO withholding_certificates (till, invoice_no, received_on, payor_tin, payor_name, atc,
                                               income_centavos, withheld_centavos, entry_id)
         VALUES ($1, $2, $3::text::date, $4, $5, $6, $7, $8, $9) ON CONFLICT DO NOTHING",
        c.till,
        invoice_no,
        date_text(date),
        c.payor_tin,
        c.payor_name.trim(),
        c.atc,
        income.as_centavos(),
        withheld.as_centavos(),
        entry_id,
    )
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(Refused::Conflict(format!(
            "invoice {invoice_no:010} already has a certificate"
        ))
        .into());
    }
    tx.commit().await?;
    Ok(ledger::get(pool, entry_id).await?.expect("just posted"))
}
// ANCHOR_END: certificate

/// The quarter's certificates, for the income tax return that claims them.
pub async fn certificates(pool: &PgPool, q: Quarter) -> Result<Vec<CertificateRow>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT till, invoice_no, received_on::text AS "received_on!", payor_tin, payor_name, atc,
                  income_centavos, withheld_centavos
           FROM withholding_certificates
           WHERE received_on BETWEEN $1::text::date AND $2::text::date ORDER BY received_on, id"#,
        date_text(q.first_day()),
        date_text(q.last_day()),
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| CertificateRow {
            till: r.till,
            invoice: r.invoice_no,
            received_on: r.received_on,
            payor_tin: r.payor_tin,
            payor_name: r.payor_name,
            atc: r.atc,
            income: api_amount(Money::centavos(r.income_centavos)),
            withheld: api_amount(Money::centavos(r.withheld_centavos)),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    // ANCHOR: tests
    #[test]
    fn quarters_and_rates_are_data() {
        let q = Quarter::parse("2026-Q4").unwrap();
        assert_eq!(
            (q.first_day().to_string(), q.last_day().to_string()),
            ("2026-10-01".into(), "2026-12-31".into())
        );
        assert!(Quarter::parse("2026-Q5").is_none());
        assert_eq!(percentage_tax_percent(Date::new(2022, 3, 31).unwrap()), 1);
        assert_eq!(percentage_tax_percent(Date::new(2026, 12, 31).unwrap()), 3);
    }
    // ANCHOR_END: tests

    // ANCHOR: db_tests
    #[sqlx::test(fixtures(path = "fixtures", scripts("products")))]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn the_returns_agree_with_the_books(pool: PgPool) {
        use crate::posting::{CashCount, SaleBuyer, post_cash_count, post_sale};
        let sale = Sale {
            invoice: 1028,
            at: "2026-12-15 13:10".into(),
            lines: vec![SaleLine {
                barcode: "4801000000061".into(),
                quantity: 10,
                unit_price: "395".into(),
                vat: "V".into(),
                discountable: false,
            }],
            discount: None,
            buyer: Some(SaleBuyer {
                name: "Cafe Uno Inc.".into(),
                address: "Makati City".into(),
                tin: "987-654-321-00000".into(),
            }),
            paid_with: "cash".into(),
            amount_due: "3950".into(),
        };
        post_sale(&pool, "Counter 1", sale).await.unwrap();
        let certificate = |income: &str| Certificate {
            till: "Counter 1".into(),
            invoice: 1028,
            received_on: "2026-12-15".into(),
            payor_tin: "987-654-321-00000".into(),
            payor_name: "Cafe Uno Inc.".into(),
            atc: "WC158".into(),
            income: income.into(),
            withheld: "35.27".into(),
        };
        assert!(
            record_certificate(&pool, certificate("3950"), "ana")
                .await
                .is_err()
        ); // VAT included: refused
        record_certificate(&pool, certificate("3526.79"), "ana")
            .await
            .unwrap();

        let q = Quarter::parse("2026-Q4").unwrap();
        let vat = vat_return(&pool, q).await.unwrap();
        assert_eq!(
            (vat.vatable_sales.as_str(), vat.output_vat.as_str()),
            ("3526.79", "423.21")
        );
        assert!(vat.matches_ledger);
        let list = summary_list_of_sales(&pool, q).await.unwrap();
        assert_eq!(list[0].tin.as_deref(), Some("987-654-321-00000"));

        let count = CashCount {
            till: "Counter 1".into(),
            date: "2026-12-15".into(),
            float: "0".into(),
            counted: "3914.73".into(),
        };
        let counted = post_cash_count(&pool, count, "ana").await.unwrap();
        assert_eq!(counted.difference, "0.00"); // 3,950.00 less the 35.27 paid by certificate
    }
    // ANCHOR_END: db_tests
}
