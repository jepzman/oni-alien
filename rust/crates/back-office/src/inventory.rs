//! Inventory and cost of goods sold (chapter 16): stock received from suppliers, issued to the tills' sales at
//! weighted average cost, returned with refunds, and corrected by counts. Every movement of cost has its journal
//! entry, written in the same transaction, so the inventory account always equals the stock's value.
use pos_core::{Date, Money, TaxRules};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};

use crate::catalogue::{FieldError, Refused, api_amount};
use crate::db::Failure;
use crate::ledger::{self, ValidEntry, date_text, parse_date};
use crate::posting::{RefundLine, SaleLine};

// ANCHOR: average
/// A product's stock: how many, what they cost in total, and the unit cost of the last receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stock {
    pub quantity: i64,
    pub value: Money,
    pub last_unit_cost: Money,
}

impl Stock {
    /// The cost of taking `quantity` out, at weighted average cost: value × quantity ÷ on hand. Because the
    /// value is kept whole, the last unit out takes exactly what's left, and rounding never piles up.
    /// Units beyond what's on hand (sold before they were received) are costed at the last receipt's unit cost.
    pub fn cost_out(&self, quantity: i64) -> Money {
        if quantity <= self.quantity {
            return self.value.mul_ratio(quantity, self.quantity);
        }
        let on_hand = self.quantity.max(0);
        let from_stock = if on_hand > 0 { self.value } else { Money::ZERO };
        from_stock + self.last_unit_cost.mul_ratio(quantity - on_hand, 1)
    }

    /// The average cost of one unit now, for reports and for counting stock in.
    pub fn unit_cost(&self) -> Money {
        if self.quantity > 0 {
            self.value.mul_ratio(1, self.quantity)
        } else {
            self.last_unit_cost
        }
    }

    pub fn take(&mut self, quantity: i64, cost: Money) {
        self.quantity -= quantity;
        self.value -= cost;
    }

    pub fn add(&mut self, quantity: i64, cost: Money) {
        self.quantity += quantity;
        self.value += cost;
    }
}
// ANCHOR_END: average

// ANCHOR: types
/// A delivery from a supplier, as a manager enters it from the supplier's invoice.
#[derive(Debug, Deserialize)]
pub struct Receipt {
    pub date: String,
    pub supplier: String,
    /// The supplier's invoice number.
    pub reference: String,
    /// "credit" (to pay later) or "bank" (paid already).
    pub paid: String,
    pub lines: Vec<ReceiptLine>,
}

#[derive(Debug, Deserialize)]
pub struct ReceiptLine {
    pub barcode: String,
    pub quantity: i64,
    /// The line's total on the supplier's invoice, VAT included if the supplier charged VAT.
    pub cost: String,
    /// "V" if the supplier charged VAT on it (input VAT the shop can claim), "E" if not.
    pub vat: String,
}

/// A stock count of one product.
#[derive(Debug, Deserialize)]
pub struct Count {
    pub date: String,
    pub barcode: String,
    pub counted: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Level {
    pub barcode: String,
    pub name: String,
    pub quantity: i64,
    pub unit_cost: String,
    pub value: String,
}
// ANCHOR_END: types

fn invalid(field: &'static str, message: String) -> Failure {
    Refused::Invalid(vec![FieldError { field, message }]).into()
}

async fn stock_for_update(
    tx: &mut Transaction<'_, Postgres>,
    barcode: &str,
) -> Result<Option<Stock>, Failure> {
    let row = sqlx::query!(
        "SELECT quantity, value_centavos, last_unit_cost_centavos FROM stock WHERE barcode = $1 FOR UPDATE",
        barcode
    )
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(|r| Stock {
        quantity: r.quantity,
        value: Money::centavos(r.value_centavos),
        last_unit_cost: Money::centavos(r.last_unit_cost_centavos),
    }))
}

/// Records one movement and the stock it leaves.
#[allow(clippy::too_many_arguments)]
async fn record(
    tx: &mut Transaction<'_, Postgres>,
    barcode: &str,
    date: Date,
    kind: &str,
    quantity: i64,
    value: Money,
    reference: &str,
    entry_id: i64,
    after: Stock,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO stock_movements (barcode, moved_on, kind, quantity, value_centavos, reference, entry_id)
         VALUES ($1, $2::text::date, $3, $4, $5, $6, $7)",
        barcode,
        date_text(date),
        kind,
        quantity,
        value.as_centavos(),
        reference,
        entry_id,
    )
    .execute(&mut **tx)
    .await?;
    sqlx::query!(
        "INSERT INTO stock (barcode, quantity, value_centavos, last_unit_cost_centavos) VALUES ($1, $2, $3, $4)
         ON CONFLICT (barcode) DO UPDATE
         SET quantity = $2, value_centavos = $3, last_unit_cost_centavos = $4",
        barcode,
        after.quantity,
        after.value.as_centavos(),
        after.last_unit_cost.as_centavos(),
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

// ANCHOR: receive
/// Stock in from a supplier: Dr inventory (the cost net of VAT), Dr input VAT, Cr accounts payable or the bank.
pub async fn receive(
    pool: &PgPool,
    receipt: Receipt,
    posted_by: &str,
) -> Result<ledger::Entry, Failure> {
    let date = parse_date(&receipt.date)
        .ok_or_else(|| invalid("date", format!("{:?} is not a date", receipt.date)))?;
    let credit_account = match receipt.paid.as_str() {
        "credit" => "2010",
        "bank" => "1020",
        other => return Err(invalid("paid", format!("{other:?} is not credit or bank"))),
    };
    if receipt.lines.is_empty() {
        return Err(invalid(
            "lines",
            "a delivery needs at least one line".into(),
        ));
    }
    let rules = TaxRules::philippines_2026();
    let mut tx = pool.begin().await?;
    let mut lines = Vec::new(); // (barcode, quantity, cost net of VAT)
    let (mut net_total, mut vat_total) = (Money::ZERO, Money::ZERO);
    for (i, l) in receipt.lines.iter().enumerate() {
        let n = i + 1;
        let cost = Money::parse(&l.cost).ok().filter(|c| *c > Money::ZERO);
        let (Some(cost), true) = (cost, l.quantity > 0) else {
            return Err(invalid(
                "lines",
                format!("line {n} needs a quantity and a cost above zero"),
            ));
        };
        let input_vat = match l.vat.as_str() {
            "V" => rules.vat_in(cost),
            "E" => Money::ZERO,
            other => {
                return Err(invalid(
                    "lines",
                    format!("line {n}: {other:?} is not V or E"),
                ));
            }
        };
        let known =
            sqlx::query_scalar!("SELECT barcode FROM products WHERE barcode = $1", l.barcode)
                .fetch_optional(&mut *tx)
                .await?;
        if known.is_none() {
            return Err(Refused::NoSuchProduct(l.barcode.clone()).into());
        }
        net_total += cost - input_vat;
        vat_total += input_vat;
        lines.push((l.barcode.clone(), l.quantity, cost - input_vat));
    }
    let mut entry_lines = vec![("1200".to_string(), net_total, Money::ZERO)];
    if !vat_total.is_zero() {
        entry_lines.push(("1300".into(), vat_total, Money::ZERO));
    }
    entry_lines.push((credit_account.into(), Money::ZERO, net_total + vat_total));
    let reference = format!("{} {}", receipt.supplier.trim(), receipt.reference.trim());
    let entry = ValidEntry {
        date,
        memo: format!("Stock received: {reference}"),
        lines: entry_lines,
    };
    let entry_id = ledger::post_in(&mut tx, &entry, "stock receipt", None, posted_by).await?;
    for (barcode, quantity, cost) in lines {
        let mut stock = stock_for_update(&mut tx, &barcode).await?.unwrap_or(Stock {
            quantity: 0,
            value: Money::ZERO,
            last_unit_cost: Money::ZERO,
        });
        stock.add(quantity, cost);
        stock.last_unit_cost = cost.mul_ratio(1, quantity);
        record(
            &mut tx, &barcode, date, "receipt", quantity, cost, &reference, entry_id, stock,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(ledger::get(pool, entry_id).await?.expect("just posted"))
}
// ANCHOR_END: receive

// ANCHOR: issue
/// The cost of a till's sale, inside the sale's own transaction (chapter 15's `post_sale` calls this). Each tracked
/// product leaves stock at its average cost; the total is one entry, Dr cost of goods sold, Cr inventory.
/// Products that aren't tracked (a cappuccino) cost nothing here.
pub async fn issue_for_sale(
    tx: &mut Transaction<'_, Postgres>,
    till: &str,
    invoice: u64,
    date: Date,
    lines: &[SaleLine],
) -> Result<Option<i64>, Failure> {
    let reference = format!("{till} invoice {invoice:010}");
    // One movement per product, even if the sale has it on two lines.
    let mut sold = std::collections::BTreeMap::<&str, i64>::new();
    for line in lines {
        *sold.entry(&line.barcode).or_default() += i64::from(line.quantity);
    }
    let mut moves = Vec::new();
    for (barcode, quantity) in sold {
        let Some(mut stock) = stock_for_update(tx, barcode).await? else {
            continue;
        };
        let cost = stock.cost_out(quantity);
        stock.take(quantity, cost);
        moves.push((barcode.to_string(), quantity, cost, stock));
    }
    let total: Money = moves.iter().map(|m| m.2).sum();
    if total.is_zero() {
        return Ok(None);
    }
    let entry = ValidEntry {
        date,
        memo: format!("Cost of sales: {reference}"),
        lines: vec![
            ("5010".into(), total, Money::ZERO),
            ("1200".into(), Money::ZERO, total),
        ],
    };
    let entry_id =
        ledger::post_in(tx, &entry, "cost of sales", None, &format!("till {till}")).await?;
    for (barcode, quantity, cost, after) in moves {
        record(
            tx, &barcode, date, "sale", -quantity, -cost, &reference, entry_id, after,
        )
        .await?;
    }
    Ok(Some(entry_id))
}

/// Returned goods go back into stock at the cost they went out at on their sale, not today's average: the
/// refund undoes exactly what the sale did to the books.
pub async fn return_for_refund(
    tx: &mut Transaction<'_, Postgres>,
    till: &str,
    invoice: u64,
    memo: u64,
    date: Date,
    lines: &[RefundLine],
) -> Result<Option<i64>, Failure> {
    let sold_ref = format!("{till} invoice {invoice:010}");
    let mut back = std::collections::BTreeMap::<&str, i64>::new();
    for line in lines {
        *back.entry(&line.barcode).or_default() += i64::from(line.quantity);
    }
    let mut moves = Vec::new();
    for (barcode, quantity) in back {
        let Some(mut stock) = stock_for_update(tx, barcode).await? else {
            continue;
        };
        let out = sqlx::query!(
            r#"SELECT -sum(quantity)::bigint AS "quantity!", -sum(value_centavos)::bigint AS "value!"
               FROM stock_movements WHERE barcode = $1 AND reference = $2 AND kind = 'sale'"#,
            barcode,
            sold_ref,
        )
        .fetch_one(&mut **tx)
        .await?;
        if out.quantity <= 0 {
            continue; // not tracked when it was sold
        }
        let cost = Money::centavos(out.value).mul_ratio(quantity, out.quantity);
        stock.add(quantity, cost);
        moves.push((barcode.to_string(), quantity, cost, stock));
    }
    let total: Money = moves.iter().map(|m| m.2).sum();
    if total.is_zero() {
        return Ok(None);
    }
    let reference = format!("{till} credit memo {memo:010}");
    let entry = ValidEntry {
        date,
        memo: format!("Returned to stock: {reference}"),
        lines: vec![
            ("1200".into(), total, Money::ZERO),
            ("5010".into(), Money::ZERO, total),
        ],
    };
    let entry_id =
        ledger::post_in(tx, &entry, "cost of returns", None, &format!("till {till}")).await?;
    for (barcode, quantity, cost, after) in moves {
        record(
            tx, &barcode, date, "return", quantity, cost, &reference, entry_id, after,
        )
        .await?;
    }
    Ok(Some(entry_id))
}
// ANCHOR_END: issue

// ANCHOR: count
/// A count that differs from the books: missing units leave at average cost to inventory shrinkage, found ones
/// come in at average cost from it.
pub async fn count(
    pool: &PgPool,
    c: Count,
    counted_by: &str,
) -> Result<Option<ledger::Entry>, Failure> {
    let date = parse_date(&c.date)
        .ok_or_else(|| invalid("date", format!("{:?} is not a date", c.date)))?;
    if c.counted < 0 {
        return Err(invalid("counted", "a count can't be negative".into()));
    }
    let mut tx = pool.begin().await?;
    let mut stock = stock_for_update(&mut tx, &c.barcode)
        .await?
        .ok_or_else(|| Refused::Missing(format!("{} isn't a tracked product", c.barcode)))?;
    let difference = c.counted - stock.quantity;
    if difference == 0 {
        return Ok(None);
    }
    let (cost, lines) = if difference < 0 {
        let cost = stock.cost_out(-difference);
        stock.take(-difference, cost);
        (
            -cost,
            vec![
                ("5020".to_string(), cost, Money::ZERO),
                ("1200".to_string(), Money::ZERO, cost),
            ],
        )
    } else {
        let cost = stock.unit_cost().mul_ratio(difference, 1);
        stock.add(difference, cost);
        (
            cost,
            vec![
                ("1200".to_string(), cost, Money::ZERO),
                ("5020".to_string(), Money::ZERO, cost),
            ],
        )
    };
    let reference = format!("count by {counted_by}");
    let entry = ValidEntry {
        date,
        memo: format!("Stock count: {}, {difference:+} units", c.barcode),
        lines,
    };
    let entry_id = ledger::post_in(&mut tx, &entry, "stock count", None, counted_by).await?;
    record(
        &mut tx, &c.barcode, date, "count", difference, cost, &reference, entry_id, stock,
    )
    .await?;
    tx.commit().await?;
    ledger::get(pool, entry_id).await
}
// ANCHOR_END: count

/// Every tracked product, with its quantity, average cost and value.
pub async fn levels(pool: &PgPool) -> Result<Vec<Level>, Failure> {
    let rows = sqlx::query!(
        "SELECT s.barcode, p.name, s.quantity, s.value_centavos, s.last_unit_cost_centavos
         FROM stock s JOIN products p USING (barcode) ORDER BY s.barcode"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let stock = Stock {
                quantity: r.quantity,
                value: Money::centavos(r.value_centavos),
                last_unit_cost: Money::centavos(r.last_unit_cost_centavos),
            };
            Level {
                barcode: r.barcode,
                name: r.name,
                quantity: r.quantity,
                unit_cost: api_amount(stock.unit_cost()),
                value: api_amount(stock.value),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    // ANCHOR: tests
    #[test]
    fn the_last_unit_takes_what_is_left() {
        // 12 bags for 3,950.00 net: 329.1666… each, which no amount of centavos can hold.
        let mut s = Stock {
            quantity: 0,
            value: Money::ZERO,
            last_unit_cost: Money::ZERO,
        };
        s.add(12, Money::pesos(3_950));
        let mut costs = Vec::new();
        for _ in 0..12 {
            let c = s.cost_out(1);
            s.take(1, c);
            costs.push(c);
        }
        assert_eq!(costs.iter().copied().sum::<Money>(), Money::pesos(3_950));
        assert_eq!((s.quantity, s.value), (0, Money::ZERO));
    }

    #[test]
    fn receipts_at_a_new_price_move_the_average() {
        let mut s = Stock {
            quantity: 0,
            value: Money::ZERO,
            last_unit_cost: Money::ZERO,
        };
        s.add(10, Money::pesos(3_000)); // 300 each
        s.add(10, Money::pesos(3_400)); // 340 each
        assert_eq!(s.unit_cost(), Money::pesos(320));
        assert_eq!(s.cost_out(5), Money::pesos(1_600));
    }

    #[test]
    fn selling_more_than_is_on_hand_uses_the_last_cost() {
        let s = Stock {
            quantity: 2,
            value: Money::pesos(600),
            last_unit_cost: Money::pesos(340),
        };
        assert_eq!(s.cost_out(3), Money::pesos(940));
    }
    // ANCHOR_END: tests

    // ANCHOR: db_tests
    /// Whatever happens to the stock, the inventory account equals the stock's value.
    #[sqlx::test(fixtures(path = "fixtures", scripts("products")))]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn the_inventory_account_always_equals_the_stock(pool: PgPool) {
        use crate::posting::{Refund, RefundLine, Sale, SaleLine, post_refund, post_sale};
        let receipt = |reference: &str, cost: &str| Receipt {
            date: "2026-12-01".into(),
            supplier: "Benguet Growers".into(),
            reference: reference.into(),
            paid: "credit".into(),
            lines: vec![ReceiptLine {
                barcode: "4801000000061".into(),
                quantity: 12,
                cost: cost.into(),
                vat: "V".into(),
            }],
        };
        receive(&pool, receipt("SI-1001", "3360"), "ana")
            .await
            .unwrap(); // 3,000 net + 360 VAT
        receive(&pool, receipt("SI-1002", "3808"), "ana")
            .await
            .unwrap(); // 3,400 net + 408 VAT
        let sale = Sale {
            invoice: 1,
            at: "2026-12-02 10:00".into(),
            lines: vec![SaleLine {
                barcode: "4801000000061".into(),
                quantity: 3,
                unit_price: "395".into(),
                vat: "V".into(),
                discountable: false,
            }],
            discount: None,
            buyer: None,
            paid_with: "cash".into(),
            amount_due: "1185".into(),
        };
        let posted = post_sale(&pool, "Counter 1", sale).await.unwrap();
        assert!(posted.posted.cost_entry.is_some());
        let refund = Refund {
            memo: 1,
            invoice: 1,
            at: "2026-12-02 11:00".into(),
            lines: vec![RefundLine {
                barcode: "4801000000061".into(),
                quantity: 1,
            }],
            paid_with: "cash".into(),
            amount: "395".into(),
        };
        post_refund(&pool, "Counter 1", refund).await.unwrap();
        let counted = Count {
            date: "2026-12-03".into(),
            barcode: "4801000000061".into(),
            counted: 21,
        };
        count(&pool, counted, "ana").await.unwrap();

        let level = &levels(&pool).await.unwrap()[0];
        assert_eq!(
            (
                level.quantity,
                level.unit_cost.as_str(),
                level.value.as_str()
            ),
            (21, "266.67", "5600.00")
        );
        let inventory = ledger::balances(&pool, None).await.unwrap();
        let account = inventory.iter().find(|b| b.code == "1200").unwrap();
        assert_eq!(account.balance, level.value);
    }
    // ANCHOR_END: db_tests
}
