//! Posting the till (chapter 15): the tills' documents become journal entries. A sale is worked out again with
//! `pos-core`, exactly as the till worked it out, and refused if the two disagree; then it's posted with Book 1's
//! accounts. Each document and its entry are written in one transaction, and each document is received once.
use pos_core::invoice::Breakdown;
use pos_core::{
    DateTime, Discount, DiscountKind, InvoiceDraft, Line, Money, TaxRules, TaxTreatment, VatStatus,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::catalogue::{FieldError, Refused, api_amount};
use crate::db::Failure;
use crate::ledger::{self, ValidEntry, date_text, parse_date};

// ANCHOR: documents
/// A sale as a till sends it, after printing the invoice. Amounts are text, as everywhere in the API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sale {
    pub invoice: u64,
    /// When it was rung up, in Philippine time: "2026-12-15 09:42".
    pub at: String,
    pub lines: Vec<SaleLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<SaleDiscount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyer: Option<SaleBuyer>,
    /// "cash", "card" or "e-wallet".
    pub paid_with: String,
    /// What the till charged, to be checked against the back office's own sum.
    pub amount_due: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaleLine {
    pub barcode: String,
    pub quantity: u32,
    pub unit_price: String,
    /// "V", "E" or "Z", as printed on the invoice.
    pub vat: String,
    pub discountable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaleDiscount {
    /// "senior" or "pwd".
    pub kind: String,
    pub holder_name: String,
    pub id_no: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaleBuyer {
    pub name: String,
    pub address: String,
    pub tin: String,
}

/// A refund: a credit memo for some of the lines of one sale, by barcode and quantity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refund {
    pub memo: u64,
    pub invoice: u64,
    pub at: String,
    pub lines: Vec<RefundLine>,
    pub paid_with: String,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefundLine {
    pub barcode: String,
    pub quantity: u32,
}
// ANCHOR_END: documents

/// What a posting answers: the document, its entry, and whether this request posted it or found it posted.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Posted {
    pub till: String,
    pub number: u64,
    pub entry: i64,
    pub amount: String,
    /// The cost of sales (or of returns) entry, when tracked stock moved (chapter 16).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_entry: Option<i64>,
    #[serde(skip)]
    pub new: bool,
}

/// The shop is VAT-registered; chapter 18 looks at the non-VAT case.
const VAT_STATUS: VatStatus = VatStatus::VatRegistered;

fn invalid(field: &'static str, message: String) -> Refused {
    Refused::Invalid(vec![FieldError { field, message }])
}

/// "2026-12-15 09:42" → a `DateTime`.
fn parse_at(text: &str) -> Result<DateTime, Refused> {
    let bad = || {
        invalid(
            "at",
            format!("{text:?} is not a time like 2026-12-15 09:42"),
        )
    };
    let (date, time) = text.trim().split_once(' ').ok_or_else(bad)?;
    let (h, m) = time.split_once(':').ok_or_else(bad)?;
    let date = parse_date(date).ok_or_else(bad)?;
    let (h, m) = (h.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?);
    DateTime::new(date, h, m).map_err(|_| bad())
}

fn parse_amount(field: &'static str, text: &str) -> Result<Money, Refused> {
    Money::parse(text)
        .ok()
        .filter(|m| *m >= Money::ZERO)
        .ok_or_else(|| invalid(field, format!("{text:?} is not an amount like 150.00")))
}

/// The account a payment lands in: the drawer, or the card acquirer's receivable.
fn paid_to(paid_with: &str) -> Result<&'static str, Refused> {
    match paid_with {
        "cash" => Ok("1010"),
        "card" | "e-wallet" => Ok("1100"),
        other => Err(invalid(
            "paid_with",
            format!("{other:?} is not cash, card or e-wallet"),
        )),
    }
}

// ANCHOR: recompute
/// The sale as `pos-core` sees it: the same draft the till built, so the same breakdown, to the centavo.
fn draft(sale: &Sale) -> Result<InvoiceDraft, Refused> {
    let mut lines = Vec::new();
    for (i, l) in sale.lines.iter().enumerate() {
        let treatment = match l.vat.as_str() {
            "V" => TaxTreatment::Vatable,
            "E" => TaxTreatment::Exempt,
            "Z" => TaxTreatment::ZeroRated,
            other => {
                return Err(invalid(
                    "lines",
                    format!("line {}: {other:?} is not V, E or Z", i + 1),
                ));
            }
        };
        if l.quantity == 0 {
            return Err(invalid(
                "lines",
                format!("line {}: the quantity must be at least 1", i + 1),
            ));
        }
        lines.push(Line {
            description: l.barcode.clone(),
            quantity: l.quantity,
            unit_price: parse_amount("lines", &l.unit_price)?,
            treatment,
            discountable: l.discountable,
        });
    }
    if lines.is_empty() {
        return Err(invalid("lines", "a sale needs at least one line".into()));
    }
    let discount = match &sale.discount {
        None => None,
        Some(d) => Some(Discount {
            kind: match d.kind.as_str() {
                "senior" => DiscountKind::SeniorCitizen,
                "pwd" => DiscountKind::Pwd,
                other => {
                    return Err(invalid(
                        "discount",
                        format!("{other:?} is not senior or pwd"),
                    ));
                }
            },
            holder_name: d.holder_name.clone(),
            id_no: d.id_no.clone(),
            holder_tin: None,
        }),
    };
    let buyer = pos_core::Buyer::Consumer; // the buyer's details don't change the amounts
    Ok(InvoiceDraft {
        at: parse_at(&sale.at)?,
        lines,
        buyer,
        discount,
    })
}

/// Works the sale out again and refuses it if the till charged a different amount: the two must never disagree.
pub fn breakdown(sale: &Sale) -> Result<Breakdown, Refused> {
    let rules = TaxRules::philippines_2026();
    let b = draft(sale)?.breakdown(&rules, VAT_STATUS);
    let charged = parse_amount("amount_due", &sale.amount_due)?;
    if charged != b.amount_due {
        return Err(invalid(
            "amount_due",
            format!(
                "the till charged {charged}, but the lines come to {}",
                b.amount_due
            ),
        ));
    }
    Ok(b)
}
// ANCHOR_END: recompute

/// A stored sale's breakdown, for reports (chapter 18): the same computation, without checking the amount again.
pub fn breakdown_of(sale: &Sale) -> Result<Breakdown, Refused> {
    Ok(draft(sale)?.breakdown(&TaxRules::philippines_2026(), VAT_STATUS))
}

// ANCHOR: sale_lines
/// The entry for a sale: Book 1's `sale_entry`, with the back office's account codes. Debit what was received
/// and the discount given; credit the sales by VAT category, net of VAT, and the VAT owed.
pub fn sale_lines(b: &Breakdown, paid_to: &str) -> Vec<(String, Money, Money)> {
    let candidates = [
        (paid_to, b.amount_due, Money::ZERO),
        ("4090", b.less_discount, Money::ZERO),
        ("4010", Money::ZERO, b.vatable_sales),
        ("4020", Money::ZERO, b.vat_exempt_sales),
        ("4030", Money::ZERO, b.zero_rated_sales),
        ("2100", Money::ZERO, b.vat_amount),
    ];
    candidates
        .into_iter()
        .filter(|(_, d, c)| !(d.is_zero() && c.is_zero()))
        .map(|(a, d, c)| (a.to_string(), d, c))
        .collect()
}

/// The entry for a refund: the sale's entry turned round, through the sales returns account, so the sales
/// themselves stay as they were and the returns show on their own.
pub fn refund_lines(b: &Breakdown, paid_to: &str) -> Vec<(String, Money, Money)> {
    let returned = b.vatable_sales + b.vat_exempt_sales + b.zero_rated_sales;
    let candidates = [
        ("4100", returned, Money::ZERO),
        ("2100", b.vat_amount, Money::ZERO),
        ("4090", Money::ZERO, b.less_discount),
        (paid_to, Money::ZERO, b.amount_due),
    ];
    candidates
        .into_iter()
        .filter(|(_, d, c)| !(d.is_zero() && c.is_zero()))
        .map(|(a, d, c)| (a.to_string(), d, c))
        .collect()
}
// ANCHOR_END: sale_lines

// ANCHOR: post_sale
/// Posts a till's sale, once. The same sale sent again gets the first posting back; a different sale under a used
/// invoice number is refused, because invoice numbers are never reused (Book 2, chapter 13).
pub async fn post_sale(pool: &PgPool, till: &str, sale: Sale) -> Result<Posted, Failure> {
    let b = breakdown(&sale)?;
    let account = paid_to(&sale.paid_with)?;
    let document = serde_json::to_string(&sale).expect("a Sale always serializes");
    let invoice_no =
        i64::try_from(sale.invoice).map_err(|_| invalid("invoice", "too large".into()))?;
    let mut tx = pool.begin().await?;
    let earlier = sqlx::query!(
        "SELECT document, entry_id FROM till_sales WHERE till = $1 AND invoice_no = $2",
        till,
        invoice_no
    )
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(earlier) = earlier {
        if earlier.document != document {
            return Err(Refused::Conflict(format!(
                "{till} already sent a different invoice {:010}",
                sale.invoice
            ))
            .into());
        }
        let amount = api_amount(b.amount_due);
        return Ok(Posted {
            till: till.into(),
            number: sale.invoice,
            entry: earlier.entry_id,
            amount,
            cost_entry: None,
            new: false,
        });
    }
    let at = parse_at(&sale.at)?;
    let entry = ValidEntry {
        date: at.date,
        memo: format!("Sale: {till}, invoice {:010}", sale.invoice),
        lines: sale_lines(&b, account),
    };
    let entry_id = ledger::post_in(&mut tx, &entry, "sale", None, &format!("till {till}")).await?;
    sqlx::query!(
        "INSERT INTO till_sales (till, invoice_no, sold_on, paid_with, amount_due_centavos, buyer_tin, buyer_name,
                                 document, entry_id)
         VALUES ($1, $2, $3::text::date, $4, $5, $6, $7, $8, $9)",
        till,
        invoice_no,
        date_text(at.date),
        sale.paid_with,
        b.amount_due.as_centavos(),
        sale.buyer.as_ref().map(|b| b.tin.clone()),
        sale.buyer.as_ref().map(|b| b.name.clone()),
        document,
        entry_id,
    )
    .execute(&mut *tx)
    .await?;
    // Chapter 16: the cost of what was sold leaves inventory, in the same transaction.
    let cost_entry =
        crate::inventory::issue_for_sale(&mut tx, till, sale.invoice, at.date, &sale.lines).await?;
    tx.commit().await?;
    Ok(Posted {
        till: till.into(),
        number: sale.invoice,
        entry: entry_id,
        amount: api_amount(b.amount_due),
        cost_entry,
        new: true,
    })
}
// ANCHOR_END: post_sale

// ANCHOR: post_refund
/// Posts a credit memo for lines of an earlier sale. Each line must have been on that sale, in at least the
/// quantity returned, counting earlier refunds; the amount is worked out from the sale's own prices and discount.
pub async fn post_refund(pool: &PgPool, till: &str, refund: Refund) -> Result<Posted, Failure> {
    let account = paid_to(&refund.paid_with)?;
    let at = parse_at(&refund.at)?;
    let document = serde_json::to_string(&refund).expect("a Refund always serializes");
    let (memo_no, invoice_no) = (refund.memo as i64, refund.invoice as i64);
    let mut tx = pool.begin().await?;
    if let Some(earlier) = sqlx::query!(
        "SELECT document, entry_id, amount_centavos FROM till_refunds WHERE till = $1 AND memo_no = $2",
        till,
        memo_no
    )
    .fetch_optional(&mut *tx)
    .await?
    {
        if earlier.document != document {
            return Err(Refused::Conflict(format!("{till} already sent a different credit memo {memo_no:010}")).into());
        }
        let amount = api_amount(Money::centavos(earlier.amount_centavos));
        let (number, entry) = (refund.memo, earlier.entry_id);
        return Ok(Posted { till: till.into(), number, entry, amount, cost_entry: None, new: false });
    }
    let sold = sqlx::query_scalar!(
        "SELECT document FROM till_sales WHERE till = $1 AND invoice_no = $2",
        till,
        invoice_no
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| Refused::Missing(format!("{till} has no invoice {invoice_no:010}")))?;
    let sale: Sale = serde_json::from_str(&sold).expect("stored sales are valid");
    let earlier: Vec<Refund> = sqlx::query_scalar!(
        "SELECT document FROM till_refunds WHERE till = $1 AND invoice_no = $2",
        till,
        invoice_no
    )
    .fetch_all(&mut *tx)
    .await?
    .iter()
    .map(|d| serde_json::from_str(d).expect("stored refunds are valid"))
    .collect();
    // The returned lines, priced as they were sold, under the sale's discount.
    let mut returned = Vec::new();
    for line in &refund.lines {
        let sold_line = sale
            .lines
            .iter()
            .find(|l| l.barcode == line.barcode)
            .ok_or_else(|| {
                invalid(
                    "lines",
                    format!("{} wasn't sold on invoice {invoice_no:010}", line.barcode),
                )
            })?;
        let sold_qty: u32 = sale
            .lines
            .iter()
            .filter(|l| l.barcode == line.barcode)
            .map(|l| l.quantity)
            .sum();
        let back_already: u32 = earlier
            .iter()
            .flat_map(|r| &r.lines)
            .filter(|l| l.barcode == line.barcode)
            .map(|l| l.quantity)
            .sum();
        if line.quantity == 0 || line.quantity > sold_qty - back_already {
            return Err(invalid(
                "lines",
                format!(
                    "{}: {} sold, {} returned already, so at most {} can come back",
                    line.barcode,
                    sold_qty,
                    back_already,
                    sold_qty - back_already
                ),
            )
            .into());
        }
        returned.push(SaleLine {
            quantity: line.quantity,
            ..sold_line.clone()
        });
    }
    let as_sale = Sale {
        lines: returned,
        amount_due: refund.amount.clone(),
        ..sale.clone()
    };
    let b = breakdown(&as_sale).map_err(|e| match e {
        Refused::Invalid(mut errors) => {
            for e in &mut errors {
                e.message = e.message.replace("the till charged", "the till refunded");
                e.field = if e.field == "amount_due" {
                    "amount"
                } else {
                    e.field
                };
            }
            Refused::Invalid(errors)
        }
        other => other,
    })?;
    let entry = ValidEntry {
        date: at.date,
        memo: format!(
            "Refund: {till}, credit memo {:010} for invoice {:010}",
            refund.memo, refund.invoice
        ),
        lines: refund_lines(&b, account),
    };
    let entry_id =
        ledger::post_in(&mut tx, &entry, "refund", None, &format!("till {till}")).await?;
    sqlx::query!(
        "INSERT INTO till_refunds (till, memo_no, invoice_no, refunded_on, paid_with, amount_centavos, document, entry_id)
         VALUES ($1, $2, $3, $4::text::date, $5, $6, $7, $8)",
        till,
        memo_no,
        invoice_no,
        date_text(at.date),
        refund.paid_with,
        b.amount_due.as_centavos(),
        document,
        entry_id,
    )
    .execute(&mut *tx)
    .await?;
    // Chapter 16: returned goods go back into stock at the cost they left at.
    let cost_entry = crate::inventory::return_for_refund(
        &mut tx,
        till,
        refund.invoice,
        refund.memo,
        at.date,
        &refund.lines,
    )
    .await?;
    tx.commit().await?;
    Ok(Posted {
        till: till.into(),
        number: refund.memo,
        entry: entry_id,
        amount: api_amount(b.amount_due),
        cost_entry,
        new: true,
    })
}
// ANCHOR_END: post_refund

// ANCHOR: cash_count
/// A drawer counted at the end of the day, by a member of staff.
#[derive(Debug, Deserialize)]
pub struct CashCount {
    pub till: String,
    pub date: String,
    /// The change float the drawer started with, which stays in it.
    pub float: String,
    pub counted: String,
}

#[derive(Debug, Serialize)]
pub struct Counted {
    pub till: String,
    pub date: String,
    pub expected: String,
    pub counted: String,
    /// Counted minus expected: negative is short, positive is over.
    pub difference: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<i64>,
}

/// What the drawer should hold: the float, plus the day's cash sales, less its cash refunds, and less the tax
/// business buyers withheld and paid with a certificate instead of cash (chapter 18). A difference goes to
/// cash short and over, an expense account: short is a debit, over a credit.
pub async fn post_cash_count(
    pool: &PgPool,
    count: CashCount,
    counted_by: &str,
) -> Result<Counted, Failure> {
    let date = parse_date(&count.date)
        .ok_or_else(|| invalid("date", format!("{:?} is not a date", count.date)))?;
    let float = parse_amount("float", &count.float)?;
    let counted = parse_amount("counted", &count.counted)?;
    let mut tx = pool.begin().await?;
    crate::audit::act_as(&mut tx, counted_by).await?; // an exact count posts no entry, but is still audited
    let net_cash = sqlx::query_scalar!(
        r#"SELECT (coalesce((SELECT sum(amount_due_centavos) FROM till_sales
                             WHERE till = $1 AND sold_on = $2::text::date AND paid_with = 'cash'), 0)
                 - coalesce((SELECT sum(amount_centavos) FROM till_refunds
                             WHERE till = $1 AND refunded_on = $2::text::date AND paid_with = 'cash'), 0)
                 - coalesce((SELECT sum(c.withheld_centavos) FROM withholding_certificates c
                             JOIN till_sales s USING (till, invoice_no)
                             WHERE c.till = $1 AND s.sold_on = $2::text::date), 0)
                )::bigint AS "net!""#,
        count.till,
        date_text(date),
    )
    .fetch_one(&mut *tx)
    .await?;
    let expected = float + Money::centavos(net_cash);
    let difference = counted - expected;
    let entry = if difference.is_zero() {
        None
    } else {
        let (debit, credit) = if difference < Money::ZERO {
            ("6010", "1010")
        } else {
            ("1010", "6010")
        };
        let amount = if difference < Money::ZERO {
            -difference
        } else {
            difference
        };
        let what = if difference < Money::ZERO {
            "short"
        } else {
            "over"
        };
        let entry = ValidEntry {
            date,
            memo: format!("Cash {what}: {}, counted by {counted_by}", count.till),
            lines: vec![
                (debit.into(), amount, Money::ZERO),
                (credit.into(), Money::ZERO, amount),
            ],
        };
        Some(ledger::post_in(&mut tx, &entry, "cash count", None, counted_by).await?)
    };
    let inserted = sqlx::query!(
        "INSERT INTO cash_counts (till, count_date, float_centavos, expected_centavos, counted_centavos, counted_by,
                                  entry_id)
         VALUES ($1, $2::text::date, $3, $4, $5, $6, $7) ON CONFLICT DO NOTHING",
        count.till,
        date_text(date),
        float.as_centavos(),
        expected.as_centavos(),
        counted.as_centavos(),
        counted_by,
        entry,
    )
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(Refused::Conflict(format!(
            "{}'s drawer was already counted for {}",
            count.till, count.date
        ))
        .into());
    }
    tx.commit().await?;
    Ok(Counted {
        till: count.till,
        date: date_text(date),
        expected: api_amount(expected),
        counted: api_amount(counted),
        difference: api_amount(difference),
        entry,
    })
}
// ANCHOR_END: cash_count

// ANCHOR: settlement
/// A payout from the card acquirer.
#[derive(Debug, Deserialize)]
pub struct CardSettlement {
    pub reference: String,
    pub date: String,
    pub gross: String,
    pub fees: String,
}

/// The bank received `gross - fees`; the fees are an expense; the receivable goes down by `gross`, which can't be
/// more than the card and e-wallet sales not yet paid out.
pub async fn post_settlement(
    pool: &PgPool,
    s: CardSettlement,
    posted_by: &str,
) -> Result<ledger::Entry, Failure> {
    let date = parse_date(&s.date)
        .ok_or_else(|| invalid("date", format!("{:?} is not a date", s.date)))?;
    let gross = parse_amount("gross", &s.gross)?;
    let fees = parse_amount("fees", &s.fees)?;
    if gross.is_zero() || fees >= gross {
        return Err(invalid("fees", "the fees must be less than the gross amount".into()).into());
    }
    let mut tx = pool.begin().await?;
    let receivable = sqlx::query_scalar!(
        r#"SELECT coalesce(sum(l.debit_centavos - l.credit_centavos), 0)::bigint AS "balance!"
           FROM journal_lines l JOIN journal_entries e ON e.id = l.entry_id
           WHERE l.account_code = '1100' AND e.entry_date <= $1::text::date"#,
        date_text(date),
    )
    .fetch_one(&mut *tx)
    .await?;
    if gross.as_centavos() > receivable {
        return Err(invalid(
            "gross",
            format!(
                "only {} is receivable from card and e-wallet sales on {}",
                Money::centavos(receivable),
                s.date
            ),
        )
        .into());
    }
    let mut lines = vec![("1020".to_string(), gross - fees, Money::ZERO)];
    if !fees.is_zero() {
        lines.push(("6020".into(), fees, Money::ZERO));
    }
    lines.push(("1100".into(), Money::ZERO, gross));
    let entry = ValidEntry {
        date,
        memo: format!("Card settlement {}", s.reference.trim()),
        lines,
    };
    let entry_id = ledger::post_in(&mut tx, &entry, "card settlement", None, posted_by).await?;
    let inserted = sqlx::query!(
        "INSERT INTO card_settlements (reference, settled_on, gross_centavos, fees_centavos, entry_id)
         VALUES ($1, $2::text::date, $3, $4, $5) ON CONFLICT DO NOTHING",
        s.reference.trim(),
        date_text(date),
        gross.as_centavos(),
        fees.as_centavos(),
        entry_id,
    )
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(Refused::Conflict(format!(
            "settlement {} is already posted",
            s.reference.trim()
        ))
        .into());
    }
    tx.commit().await?;
    Ok(ledger::get(pool, entry_id).await?.expect("just posted"))
}
// ANCHOR_END: settlement

#[cfg(test)]
mod tests {
    use super::*;

    fn sale(amount_due: &str, discount: bool) -> Sale {
        let line = |barcode: &str, quantity, price: &str, vat: &str| SaleLine {
            barcode: barcode.into(),
            quantity,
            unit_price: price.into(),
            vat: vat.into(),
            discountable: true,
        };
        Sale {
            invoice: 1025,
            at: "2026-12-15 09:42".into(),
            lines: vec![
                line("4801000000016", 2, "150", "V"),
                line("4801000000030", 1, "85", "V"),
                line("4802000000051", 1, "120", "E"),
            ],
            discount: discount.then(|| SaleDiscount {
                kind: "senior".into(),
                holder_name: "Lola Remedios".into(),
                id_no: "OSCA-0001".into(),
            }),
            buyer: None,
            paid_with: "cash".into(),
            amount_due: amount_due.into(),
        }
    }

    // ANCHOR: tests
    #[test]
    fn the_back_office_agrees_with_the_till_or_refuses() {
        assert_eq!(
            breakdown(&sale("505", false)).unwrap().amount_due,
            Money::pesos(505)
        );
        let Err(Refused::Invalid(e)) = breakdown(&sale("500", false)) else {
            panic!("should refuse")
        };
        assert_eq!(
            e[0].message,
            "the till charged 500.00, but the lines come to 505.00"
        );
    }

    #[test]
    fn sale_and_refund_entries_balance_with_a_discount() {
        let b = breakdown(&sale("371", true)).unwrap();
        for lines in [sale_lines(&b, "1010"), refund_lines(&b, "1010")] {
            let debits: Money = lines.iter().map(|l| l.1).sum();
            let credits: Money = lines.iter().map(|l| l.2).sum();
            assert_eq!(debits, credits, "{lines:?}");
        }
    }
    // ANCHOR_END: tests

    // ANCHOR: db_tests
    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn the_tills_documents_post_once_and_check_each_other(pool: sqlx::PgPool) {
        let first = post_sale(&pool, "Counter 1", sale("505", false))
            .await
            .unwrap();
        let again = post_sale(&pool, "Counter 1", sale("505", false))
            .await
            .unwrap();
        assert_eq!(
            (first.new, again.new, again.entry),
            (true, false, first.entry)
        );
        // The same invoice number with different contents: refused, numbers are never reused.
        let other = Sale {
            paid_with: "card".into(),
            ..sale("505", false)
        };
        assert!(matches!(
            post_sale(&pool, "Counter 1", other).await,
            Err(Failure::Refused(Refused::Conflict(_)))
        ));

        let refund = |memo, quantity, amount: &str| Refund {
            memo,
            invoice: 1025,
            at: "2026-12-15 10:05".into(),
            lines: vec![RefundLine {
                barcode: "4801000000016".into(),
                quantity,
            }],
            paid_with: "cash".into(),
            amount: amount.into(),
        };
        let back = post_refund(&pool, "Counter 1", refund(1, 1, "150"))
            .await
            .unwrap();
        assert_eq!(back.amount, "150.00");
        let Err(Failure::Refused(Refused::Invalid(e))) =
            post_refund(&pool, "Counter 1", refund(2, 2, "300")).await
        else {
            panic!("two more cappuccinos can't come back");
        };
        assert_eq!(
            e[0].message,
            "4801000000016: 2 sold, 1 returned already, so at most 1 can come back"
        );

        // 505 cash sold, 150 cash refunded, 2,000 float: the drawer should hold 2,355.00.
        let count = CashCount {
            till: "Counter 1".into(),
            date: "2026-12-15".into(),
            float: "2000".into(),
            counted: "2350".into(),
        };
        let counted = post_cash_count(&pool, count, "ana").await.unwrap();
        assert_eq!(
            (counted.expected.as_str(), counted.difference.as_str()),
            ("2355.00", "-5.00")
        );
    }
    // ANCHOR_END: db_tests
}
