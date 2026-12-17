//! The general ledger in Postgres (chapter 14): Book 1's `pos_core::ledger`, with the same rules, kept by a
//! database. Entries are checked here, so a client hears exactly what's wrong; the database checks again with
//! triggers (migrations/0003_ledger.sql), so no program, this one included, can post an unbalanced entry or change
//! a posted one.
use pos_core::{Date, Money};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};

use crate::catalogue::{FieldError, Refused, api_amount};
use crate::db::Failure;

// ANCHOR: types
/// An account of the chart, as the API lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Account {
    pub code: String,
    pub name: String,
    pub kind: String,
    pub contra: bool,
}

/// A journal entry as a client sends it: amounts as text, one side per line.
#[derive(Debug, Deserialize)]
pub struct NewEntry {
    pub date: String,
    pub memo: String,
    pub lines: Vec<NewLine>,
}

#[derive(Debug, Deserialize)]
pub struct NewLine {
    pub account: String,
    pub debit: Option<String>,
    pub credit: Option<String>,
}

/// A posted entry, as the API sends it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entry {
    pub id: i64,
    pub date: String,
    pub memo: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverses: Option<i64>,
    pub posted_by: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub account: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
}
// ANCHOR_END: types

// ANCHOR: valid
/// An entry that passed every check: a real date, amounts as `Money`, debits equal to credits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidEntry {
    pub date: Date,
    pub memo: String,
    /// (account code, debit, credit): exactly one of the two is non-zero.
    pub lines: Vec<(String, Money, Money)>,
}

/// "2026-12-31" → a `pos_core::Date`, which refuses 31 February.
pub fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.trim().splitn(3, '-').map(str::parse::<u32>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    Date::new(
        u16::try_from(y).ok()?,
        u8::try_from(m).ok()?,
        u8::try_from(d).ok()?,
    )
    .ok()
}

/// Checks a new entry and reports every problem at once, as chapter 4's `validate` does for products.
pub fn check(new: NewEntry) -> Result<ValidEntry, Refused> {
    let mut errors = Vec::new();
    let mut problem = |field, message: String| errors.push(FieldError { field, message });
    let date = parse_date(&new.date);
    if date.is_none() {
        problem(
            "date",
            format!("{:?} is not a date like 2026-12-31", new.date),
        );
    }
    if new.memo.trim().is_empty() {
        problem("memo", "must say what the entry is for".into());
    }
    let amount = |text: &Option<String>| {
        text.as_deref()
            .map(|t| Money::parse(t).ok().filter(|m| *m > Money::ZERO))
    };
    let mut lines = Vec::new();
    for (i, line) in new.lines.iter().enumerate() {
        let n = i + 1;
        match (amount(&line.debit), amount(&line.credit)) {
            (Some(Some(debit)), None) => lines.push((line.account.clone(), debit, Money::ZERO)),
            (None, Some(Some(credit))) => lines.push((line.account.clone(), Money::ZERO, credit)),
            (Some(_), Some(_)) | (None, None) => problem(
                "lines",
                format!("line {n} needs a debit or a credit, not both or neither"),
            ),
            _ => problem(
                "lines",
                format!("line {n}'s amount must be a positive amount like 150.00"),
            ),
        }
    }
    let total = |pick: fn(&(String, Money, Money)) -> Money| lines.iter().map(pick).sum::<Money>();
    let (debits, credits) = (total(|l| l.1), total(|l| l.2));
    if debits.is_zero() || credits.is_zero() {
        problem(
            "lines",
            "an entry needs at least one debit and one credit".into(),
        );
    } else if debits != credits {
        problem(
            "lines",
            format!(
                "debits {debits} and credits {credits} differ by {}",
                debits - credits
            ),
        );
    }
    match date {
        Some(date) if errors.is_empty() => Ok(ValidEntry {
            date,
            memo: new.memo.trim().into(),
            lines,
        }),
        _ => Err(Refused::Invalid(errors)),
    }
}
// ANCHOR_END: valid

/// The date as Postgres and the API write it: 2026-12-31.
pub fn date_text(d: Date) -> String {
    d.to_string()
}

// ANCHOR: post
/// Posts a checked entry inside the caller's transaction and returns its number. The other postings of later
/// chapters (a sale, a cash count) call this with their own transaction, so their records and their entry are
/// written together or not at all.
pub async fn post_in(
    tx: &mut Transaction<'_, Postgres>,
    entry: &ValidEntry,
    source: &str,
    reverses: Option<i64>,
    posted_by: &str,
) -> Result<i64, Failure> {
    let codes: Vec<String> = entry.lines.iter().map(|l| l.0.clone()).collect();
    let known = sqlx::query_scalar!("SELECT code FROM accounts WHERE code = ANY($1)", &codes)
        .fetch_all(&mut **tx)
        .await?;
    let unknown: Vec<FieldError> = codes
        .iter()
        .filter(|c| !known.contains(c))
        .map(|c| FieldError {
            field: "lines",
            message: format!("there is no account {c}"),
        })
        .collect();
    if !unknown.is_empty() {
        return Err(Refused::Invalid(unknown).into());
    }
    crate::audit::act_as(tx, posted_by).await?; // chapter 19: the audit trail names who posted
    // Chapter 17: a closed month takes no entries. The database refuses too; this says so in words.
    if let Some(month) = sqlx::query_scalar!(
        r#"SELECT to_char(month, 'YYYY-MM') AS "month!" FROM closed_periods
           WHERE month = date_trunc('month', $1::text::date)::date"#,
        date_text(entry.date),
    )
    .fetch_optional(&mut **tx)
    .await?
    {
        return Err(Refused::Conflict(format!(
            "{month} is closed: date the entry in an open period"
        ))
        .into());
    }
    let id = sqlx::query_scalar!(
        "INSERT INTO journal_entries (entry_date, memo, source, reverses, posted_by)
         VALUES ($1::text::date, $2, $3, $4, $5) RETURNING id",
        date_text(entry.date),
        entry.memo,
        source,
        reverses,
        posted_by,
    )
    .fetch_one(&mut **tx)
    .await?;
    for (n, (account, debit, credit)) in entry.lines.iter().enumerate() {
        sqlx::query!(
            "INSERT INTO journal_lines (entry_id, line_no, account_code, debit_centavos, credit_centavos)
             VALUES ($1, $2, $3, $4, $5)",
            id,
            n as i32 + 1,
            account,
            debit.as_centavos(),
            credit.as_centavos(),
        )
        .execute(&mut **tx)
        .await?;
    }
    Ok(id) // the database checks the balance when the caller commits
}

/// Posts a manual entry in a transaction of its own.
pub async fn post(pool: &PgPool, entry: &ValidEntry, posted_by: &str) -> Result<Entry, Failure> {
    let mut tx = pool.begin().await?;
    let id = post_in(&mut tx, entry, "manual", None, posted_by).await?;
    tx.commit().await?;
    Ok(get(pool, id).await?.expect("just posted"))
}
// ANCHOR_END: post

// ANCHOR: reverse
/// Cancels an entry by posting its mirror image, dated `date`: every debit becomes a credit and the other way
/// round. The original stays, so the books show both the mistake and its correction.
pub async fn reverse(
    pool: &PgPool,
    id: i64,
    date: Date,
    posted_by: &str,
) -> Result<Entry, Failure> {
    let mut tx = pool.begin().await?;
    let original = sqlx::query!("SELECT memo FROM journal_entries WHERE id = $1", id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Refused::NoSuchEntry(id))?;
    if let Some(by) = sqlx::query_scalar!("SELECT id FROM journal_entries WHERE reverses = $1", id)
        .fetch_optional(&mut *tx)
        .await?
    {
        return Err(Refused::AlreadyReversed { entry: id, by }.into());
    }
    let lines = sqlx::query!(
        "SELECT account_code, debit_centavos, credit_centavos FROM journal_lines
         WHERE entry_id = $1 ORDER BY line_no",
        id
    )
    .fetch_all(&mut *tx)
    .await?
    .into_iter()
    .map(|l| {
        (
            l.account_code,
            Money::centavos(l.credit_centavos),
            Money::centavos(l.debit_centavos),
        )
    })
    .collect();
    let mirror = ValidEntry {
        date,
        memo: format!("Reversal of entry {id}: {}", original.memo),
        lines,
    };
    let new_id = post_in(&mut tx, &mirror, "reversal", Some(id), posted_by).await?;
    tx.commit().await?;
    Ok(get(pool, new_id).await?.expect("just posted"))
}
// ANCHOR_END: reverse

pub async fn accounts(pool: &PgPool) -> Result<Vec<Account>, Failure> {
    let rows = sqlx::query_as!(
        Account,
        "SELECT code, name, kind, contra FROM accounts ORDER BY code"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// One entry with its lines, or None.
pub async fn get(pool: &PgPool, id: i64) -> Result<Option<Entry>, Failure> {
    Ok(entries(pool, Some(id), None, None).await?.pop())
}

/// Entries in order, all of them or those of one id, between two dates (inclusive).
pub async fn entries(
    pool: &PgPool,
    id: Option<i64>,
    from: Option<Date>,
    to: Option<Date>,
) -> Result<Vec<Entry>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT e.id, e.entry_date::text AS "date!", e.memo, e.source, e.reverses, e.posted_by,
                  l.account_code, a.name, l.debit_centavos, l.credit_centavos
           FROM journal_entries e
           JOIN journal_lines l ON l.entry_id = e.id
           JOIN accounts a ON a.code = l.account_code
           WHERE ($1::bigint IS NULL OR e.id = $1)
             AND ($2::text IS NULL OR e.entry_date >= $2::text::date)
             AND ($3::text IS NULL OR e.entry_date <= $3::text::date)
           ORDER BY e.entry_date, e.id, l.line_no"#,
        id,
        from.map(date_text),
        to.map(date_text),
    )
    .fetch_all(pool)
    .await?;
    let mut out: Vec<Entry> = Vec::new();
    for r in rows {
        if out.last().is_none_or(|e| e.id != r.id) {
            out.push(Entry {
                id: r.id,
                date: r.date,
                memo: r.memo,
                source: r.source,
                reverses: r.reverses,
                posted_by: r.posted_by,
                lines: Vec::new(),
            });
        }
        let amount = |c: i64| (c > 0).then(|| api_amount(Money::centavos(c)));
        out.last_mut().expect("pushed above").lines.push(Line {
            account: r.account_code,
            name: r.name,
            debit: amount(r.debit_centavos),
            credit: amount(r.credit_centavos),
        });
    }
    Ok(out)
}

// ANCHOR: balances
/// An account's balance on a date, the way it's normally read: debits minus credits for assets and expenses,
/// credits minus debits for liabilities, equity and income; a contra account the other way round.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Balance {
    pub code: String,
    pub name: String,
    pub kind: String,
    pub balance: String,
}

pub async fn balances(pool: &PgPool, as_of: Option<Date>) -> Result<Vec<Balance>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT a.code, a.name, a.kind, a.contra,
                  coalesce(sum(l.debit_centavos), 0)::bigint AS "debits!",
                  coalesce(sum(l.credit_centavos), 0)::bigint AS "credits!"
           FROM accounts a
           JOIN journal_lines l ON l.account_code = a.code
           JOIN journal_entries e ON e.id = l.entry_id
           WHERE $1::text IS NULL OR e.entry_date <= $1::text::date
           GROUP BY a.code ORDER BY a.code"#,
        as_of.map(date_text),
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let debit_normal = matches!(r.kind.as_str(), "asset" | "expense") != r.contra;
            let net = if debit_normal {
                r.debits - r.credits
            } else {
                r.credits - r.debits
            };
            Balance {
                code: r.code,
                name: r.name,
                kind: r.kind,
                balance: api_amount(Money::centavos(net)),
            }
        })
        .collect())
}
// ANCHOR_END: balances

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    fn new(lines: &[(&str, Option<&str>, Option<&str>)]) -> NewEntry {
        NewEntry {
            date: "2026-12-01".into(),
            memo: "Opening".into(),
            lines: lines
                .iter()
                .map(|(a, d, c)| NewLine {
                    account: a.to_string(),
                    debit: d.map(String::from),
                    credit: c.map(String::from),
                })
                .collect(),
        }
    }

    // ANCHOR: check_tests
    #[test]
    fn a_balanced_entry_passes() {
        let ok = check(new(&[
            ("1020", Some("500000"), None),
            ("3010", None, Some("500,000.00")),
        ]))
        .unwrap();
        assert_eq!(ok.lines[0].1, Money::pesos(500_000));
    }

    #[test]
    fn every_problem_is_reported() {
        let messages = |n| match check(n) {
            Err(Refused::Invalid(e)) => e.into_iter().map(|e| e.message).collect::<Vec<_>>(),
            other => panic!("expected Invalid, got {other:?}"),
        };
        let mut bad = new(&[
            ("1010", Some("100"), None),
            ("3010", None, Some("90")),
            ("6010", Some("-1"), None),
        ]);
        bad.date = "2026-02-30".into();
        assert_eq!(
            messages(bad),
            [
                "\"2026-02-30\" is not a date like 2026-12-31",
                "line 3's amount must be a positive amount like 150.00",
                "debits 100.00 and credits 90.00 differ by 10.00",
            ]
        );
    }
    // ANCHOR_END: check_tests

    // ANCHOR: db_tests
    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn posted_entries_can_be_reversed_once_and_never_changed(pool: PgPool) {
        let opening = check(new(&[
            ("1020", Some("500000"), None),
            ("3010", None, Some("500000")),
        ]))
        .unwrap();
        let entry = post(&pool, &opening, "olive").await.unwrap();
        let date = parse_date("2026-12-02").unwrap();
        let reversal = reverse(&pool, entry.id, date, "olive").await.unwrap();
        assert_eq!(reversal.reverses, Some(entry.id));
        assert_eq!(reversal.lines[0].credit.as_deref(), Some("500000.00"));
        assert!(matches!(
            reverse(&pool, entry.id, date, "olive").await,
            Err(Failure::Refused(Refused::AlreadyReversed { .. }))
        ));
        // Past this module, straight to the database: the triggers refuse.
        let changed = sqlx::query("UPDATE journal_lines SET debit_centavos = 1")
            .execute(&pool)
            .await;
        assert!(changed.unwrap_err().to_string().contains("append-only"));
        let all = balances(&pool, None).await.unwrap();
        assert!(all.iter().all(|b| b.balance == "0.00"), "{all:?}");
    }

    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn the_database_refuses_an_unbalanced_entry_even_from_sql(pool: PgPool) {
        let mut tx = pool.begin().await.unwrap();
        let unbalanced = ValidEntry {
            date: parse_date("2026-12-01").unwrap(),
            memo: "skips check()".into(),
            lines: vec![
                ("1010".into(), Money::pesos(100), Money::ZERO),
                ("3010".into(), Money::ZERO, Money::pesos(90)),
            ],
        };
        post_in(&mut tx, &unbalanced, "manual", None, "olive")
            .await
            .unwrap();
        let commit = tx.commit().await.unwrap_err().to_string();
        assert!(commit.contains("does not balance"), "{commit}");
    }
    // ANCHOR_END: db_tests
}
