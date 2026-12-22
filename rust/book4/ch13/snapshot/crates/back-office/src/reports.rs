//! Closing a period (chapter 17): the trial balance, the income statement and the balance sheet, read from the
//! ledger, and closing a month so that its figures are final. The statement types are compiled in both builds,
//! so the web app's reports page (src/web/reports.rs) shows exactly what the API sends.
use serde::{Deserialize, Serialize};

// ANCHOR: types
/// One line of a statement: an account and its amount, with the sign the statement reads it with (a contra
/// account such as sales discounts shows as a negative sale).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub code: String,
    pub name: String,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialBalanceRow {
    pub code: String,
    pub name: String,
    pub debit: Option<String>,
    pub credit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialBalance {
    pub as_of: String,
    pub rows: Vec<TrialBalanceRow>,
    pub total_debits: String,
    pub total_credits: String,
}

/// Income less expenses over a period: what the shop earned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncomeStatement {
    pub from: String,
    pub to: String,
    pub sales: Vec<Row>,
    pub net_sales: String,
    pub cost_of_sales: Vec<Row>,
    pub gross_profit: String,
    pub expenses: Vec<Row>,
    pub net_income: String,
}

/// What the shop has and owes on a date. The earnings not yet closed into retained earnings are part of equity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BalanceSheet {
    pub as_of: String,
    pub assets: Vec<Row>,
    pub total_assets: String,
    pub liabilities: Vec<Row>,
    pub equity: Vec<Row>,
    pub total_liabilities_and_equity: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClosedPeriod {
    pub month: String,
    pub closed_by: String,
    pub closing_entry: Option<i64>,
}
// ANCHOR_END: types

#[cfg(feature = "ssr")]
pub use server::*;

#[cfg(feature = "ssr")]
mod server {
    use super::*;
    use pos_core::{Date, Money};
    use sqlx::PgPool;

    use crate::catalogue::{FieldError, Refused, api_amount};
    use crate::db::Failure;
    use crate::ledger::{self, ValidEntry, date_text};

    /// An account's debits less credits over some entries.
    struct Net {
        code: String,
        name: String,
        kind: String,
        net_debit: i64,
    }

    // ANCHOR: sums
    /// Every account's debits less credits for entries dated `from` to `to` (either open-ended). Year-end closing
    /// entries can be left out, so a year's income statement still shows the year's income.
    async fn sums(
        pool: &PgPool,
        from: Option<Date>,
        to: Option<Date>,
        with_closing: bool,
    ) -> Result<Vec<Net>, Failure> {
        let rows = sqlx::query!(
            r#"SELECT a.code, a.name, a.kind,
                      sum(l.debit_centavos - l.credit_centavos)::bigint AS "net_debit!"
               FROM accounts a
               JOIN journal_lines l ON l.account_code = a.code
               JOIN journal_entries e ON e.id = l.entry_id
               WHERE ($1::text IS NULL OR e.entry_date >= $1::text::date)
                 AND ($2::text IS NULL OR e.entry_date <= $2::text::date)
                 AND ($3 OR e.source <> 'closing')
               GROUP BY a.code ORDER BY a.code"#,
            from.map(date_text),
            to.map(date_text),
            with_closing,
        )
        .fetch_all(pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| Net {
                code: r.code,
                name: r.name,
                kind: r.kind,
                net_debit: r.net_debit,
            })
            .collect())
    }

    fn row(n: &Net, amount: i64) -> Row {
        Row {
            code: n.code.clone(),
            name: n.name.clone(),
            amount: api_amount(Money::centavos(amount)),
        }
    }
    // ANCHOR_END: sums

    // ANCHOR: trial_balance
    /// Each account's balance on its normal side. Debits equal credits, always: it's how the ledger is built,
    /// and the report shows it.
    pub async fn trial_balance(pool: &PgPool, as_of: Date) -> Result<TrialBalance, Failure> {
        let mut rows = Vec::new();
        let (mut debits, mut credits) = (0, 0);
        for n in sums(pool, None, Some(as_of), true)
            .await?
            .into_iter()
            .filter(|n| n.net_debit != 0)
        {
            let amount = |c: i64| Some(api_amount(Money::centavos(c)));
            let (debit, credit) = if n.net_debit > 0 {
                debits += n.net_debit;
                (amount(n.net_debit), None)
            } else {
                credits -= n.net_debit;
                (None, amount(-n.net_debit))
            };
            rows.push(TrialBalanceRow {
                code: n.code,
                name: n.name,
                debit,
                credit,
            });
        }
        Ok(TrialBalance {
            as_of: date_text(as_of),
            rows,
            total_debits: api_amount(Money::centavos(debits)),
            total_credits: api_amount(Money::centavos(credits)),
        })
    }
    // ANCHOR_END: trial_balance

    // ANCHOR: statements
    /// Sales (4xxx, contra accounts negative), cost of sales (5xxx) and expenses (6xxx) over a period.
    pub async fn income_statement(
        pool: &PgPool,
        from: Date,
        to: Date,
    ) -> Result<IncomeStatement, Failure> {
        let nets = sums(pool, Some(from), Some(to), false).await?;
        let section = |digit: char, sign: i64| -> (Vec<Row>, i64) {
            let rows: Vec<&Net> = nets
                .iter()
                .filter(|n| n.code.starts_with(digit) && n.net_debit != 0)
                .collect();
            let total = rows.iter().map(|n| sign * n.net_debit).sum();
            (
                rows.into_iter()
                    .map(|n| row(n, sign * n.net_debit))
                    .collect(),
                total,
            )
        };
        let (sales, net_sales) = section('4', -1); // income is credit-normal
        let (cost_of_sales, cost) = section('5', 1);
        let (expenses, other) = section('6', 1);
        let money = |c: i64| api_amount(Money::centavos(c));
        Ok(IncomeStatement {
            from: date_text(from),
            to: date_text(to),
            sales,
            net_sales: money(net_sales),
            cost_of_sales,
            gross_profit: money(net_sales - cost),
            expenses,
            net_income: money(net_sales - cost - other),
        })
    }

    /// Assets against liabilities and equity on a date. Income and expenses not yet closed into retained earnings
    /// appear as one equity line, so the two sides balance on any day of the year.
    pub async fn balance_sheet(pool: &PgPool, as_of: Date) -> Result<BalanceSheet, Failure> {
        let nets = sums(pool, None, Some(as_of), true).await?;
        let pick = |kind: &str, sign: i64| -> Vec<Row> {
            nets.iter()
                .filter(|n| n.kind == kind && n.net_debit != 0)
                .map(|n| row(n, sign * n.net_debit))
                .collect()
        };
        let total = |kinds: &[&str], sign: i64| -> i64 {
            nets.iter()
                .filter(|n| kinds.contains(&n.kind.as_str()))
                .map(|n| sign * n.net_debit)
                .sum()
        };
        let earnings = total(&["income", "expense"], -1);
        let mut equity = pick("equity", -1);
        if earnings != 0 {
            equity.push(Row {
                code: String::new(),
                name: "Earnings not yet closed".into(),
                amount: api_amount(Money::centavos(earnings)),
            });
        }
        let money = |c: i64| api_amount(Money::centavos(c));
        Ok(BalanceSheet {
            as_of: date_text(as_of),
            assets: pick("asset", 1),
            total_assets: money(total(&["asset"], 1)),
            liabilities: pick("liability", -1),
            equity,
            total_liabilities_and_equity: money(total(&["liability", "equity"], -1) + earnings),
        })
    }
    // ANCHOR_END: statements

    /// "2026-12" → the first and last days of that month.
    pub fn month(text: &str) -> Option<(Date, Date)> {
        let first = ledger::parse_date(&format!("{}-01", text.trim()))?;
        let last = (28..=31)
            .rev()
            .find_map(|d| ledger::parse_date(&format!("{}-{d}", text.trim())))?;
        Some((first, last))
    }

    // ANCHOR: close
    /// Closes a month: no entry can be dated in it afterwards. Earlier months with entries must be closed first,
    /// so the books close in order. December also closes the year: every income and expense account is
    /// emptied into retained earnings by a closing entry dated 31 December, and the next year starts from zero.
    pub async fn close(
        pool: &PgPool,
        month_text: &str,
        closed_by: &str,
    ) -> Result<ClosedPeriod, Failure> {
        let invalid = |m: String| {
            Failure::from(Refused::Invalid(vec![FieldError {
                field: "month",
                message: m,
            }]))
        };
        let (first, last) = month(month_text)
            .ok_or_else(|| invalid(format!("{month_text:?} is not a month like 2026-12")))?;
        let mut tx = pool.begin().await?;
        crate::audit::act_as(&mut tx, closed_by).await?;
        sqlx::query!("LOCK TABLE closed_periods IN EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await?;
        let open_before = sqlx::query_scalar!(
            r#"SELECT to_char(date_trunc('month', e.entry_date), 'YYYY-MM') AS "month!"
               FROM journal_entries e
               WHERE e.entry_date < $1::text::date
                 AND NOT EXISTS (SELECT 1 FROM closed_periods c
                                 WHERE c.month = date_trunc('month', e.entry_date)::date)
               ORDER BY 1 LIMIT 1"#,
            date_text(first),
        )
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(earlier) = open_before {
            return Err(Refused::Conflict(format!(
                "close {earlier} first: the books close in order"
            ))
            .into());
        }
        let closing_entry = if month_text.trim().ends_with("-12") {
            let year_start =
                ledger::parse_date(&format!("{}-01-01", &month_text.trim()[..4])).expect("a year");
            let year = sums(pool, Some(year_start), Some(last), true).await?;
            let mut lines: Vec<(String, Money, Money)> = Vec::new();
            let mut earnings = 0;
            for n in year
                .iter()
                .filter(|n| matches!(n.kind.as_str(), "income" | "expense") && n.net_debit != 0)
            {
                earnings -= n.net_debit;
                let amount = Money::centavos(n.net_debit.abs());
                // The opposite side of each balance empties the account.
                lines.push(if n.net_debit > 0 {
                    (n.code.clone(), Money::ZERO, amount)
                } else {
                    (n.code.clone(), amount, Money::ZERO)
                });
            }
            if lines.is_empty() {
                None
            } else {
                let amount = Money::centavos(earnings.abs());
                if earnings > 0 {
                    lines.push(("3100".into(), Money::ZERO, amount));
                } else if earnings < 0 {
                    lines.push(("3100".into(), amount, Money::ZERO));
                }
                let entry = ValidEntry {
                    date: last,
                    memo: format!(
                        "Closing the year {}: income and expenses to retained earnings",
                        &month_text.trim()[..4]
                    ),
                    lines,
                };
                Some(ledger::post_in(&mut tx, &entry, "closing", None, closed_by).await?)
            }
        } else {
            None
        };
        let inserted = sqlx::query!(
            "INSERT INTO closed_periods (month, closed_by, closing_entry) VALUES ($1::text::date, $2, $3)
             ON CONFLICT DO NOTHING",
            date_text(first),
            closed_by,
            closing_entry,
        )
        .execute(&mut *tx)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(
                Refused::Conflict(format!("{} is already closed", month_text.trim())).into(),
            );
        }
        tx.commit().await?;
        Ok(ClosedPeriod {
            month: month_text.trim().into(),
            closed_by: closed_by.into(),
            closing_entry,
        })
    }
    // ANCHOR_END: close

    /// The latest month with entries, for a reports page opened without a month: "2026-12".
    pub async fn latest_month(pool: &PgPool) -> Result<Option<String>, Failure> {
        Ok(
            sqlx::query_scalar!("SELECT to_char(max(entry_date), 'YYYY-MM') FROM journal_entries")
                .fetch_one(pool)
                .await?,
        )
    }

    pub async fn closed(pool: &PgPool) -> Result<Vec<ClosedPeriod>, Failure> {
        let rows = sqlx::query!(
            r#"SELECT to_char(month, 'YYYY-MM') AS "month!", closed_by, closing_entry
               FROM closed_periods ORDER BY month"#
        )
        .fetch_all(pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| ClosedPeriod {
                month: r.month,
                closed_by: r.closed_by,
                closing_entry: r.closing_entry,
            })
            .collect())
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::catalogue::Refused;
    use crate::db::Failure;
    use crate::ledger::{NewEntry, NewLine, check, parse_date, post};
    use sqlx::PgPool;

    async fn entry(pool: &PgPool, date: &str, lines: &[(&str, &str, &str)]) -> Result<(), Failure> {
        let new = NewEntry {
            date: date.into(),
            memo: "test".into(),
            lines: lines
                .iter()
                .map(|(a, d, c)| NewLine {
                    account: a.to_string(),
                    debit: (!d.is_empty()).then(|| d.to_string()),
                    credit: (!c.is_empty()).then(|| c.to_string()),
                })
                .collect(),
        };
        post(pool, &check(new).unwrap(), "olive").await.map(|_| ())
    }

    // ANCHOR: db_tests
    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn closing_the_year_moves_earnings_to_retained_earnings(pool: PgPool) {
        entry(
            &pool,
            "2026-11-30",
            &[("1020", "100000", ""), ("3010", "", "100000")],
        )
        .await
        .unwrap();
        entry(
            &pool,
            "2026-12-15",
            &[
                ("1010", "1120", ""),
                ("4010", "", "1000"),
                ("2100", "", "120"),
            ],
        )
        .await
        .unwrap();
        entry(
            &pool,
            "2026-12-15",
            &[("5010", "600", ""), ("1020", "", "600")],
        )
        .await
        .unwrap();
        let date = |d| parse_date(d).unwrap();

        let statement = income_statement(&pool, date("2026-12-01"), date("2026-12-31"))
            .await
            .unwrap();
        assert_eq!(
            (
                statement.gross_profit.as_str(),
                statement.net_income.as_str()
            ),
            ("400.00", "400.00")
        );
        let sheet = balance_sheet(&pool, date("2026-12-31")).await.unwrap();
        assert_eq!(sheet.total_assets, sheet.total_liabilities_and_equity);

        assert!(matches!(
            close(&pool, "2026-12", "olive").await,
            Err(Failure::Refused(Refused::Conflict(_)))
        ));
        close(&pool, "2026-11", "olive").await.unwrap();
        let december = close(&pool, "2026-12", "olive").await.unwrap();
        assert!(december.closing_entry.is_some());

        // The year's statement still shows the year; the balance sheet shows the earnings retained.
        let statement = income_statement(&pool, date("2026-12-01"), date("2026-12-31"))
            .await
            .unwrap();
        assert_eq!(statement.net_income, "400.00");
        let sheet = balance_sheet(&pool, date("2026-12-31")).await.unwrap();
        let retained = sheet.equity.iter().find(|r| r.code == "3100").unwrap();
        assert_eq!(retained.amount, "400.00");
        let late = entry(&pool, "2026-12-31", &[("1010", "1", ""), ("6010", "", "1")]).await;
        assert!(
            matches!(late, Err(Failure::Refused(Refused::Conflict(m))) if m.starts_with("2026-12 is closed"))
        );
    }
    // ANCHOR_END: db_tests
}
