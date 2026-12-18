//! The back office's database layer (chapter 3): Postgres through sqlx, with every query checked against the real
//! schema when the crate compiles (the `query!` macros), or against the saved checks in `.sqlx/` offline.
use pos_core::Money;
use sqlx::PgPool;

use crate::catalogue::{
    FieldError, Product, Refused, SAMPLE, SAMPLE_NOT_DISCOUNTABLE, ValidProduct, api_amount,
    parse_price,
};
use pos_protocol::CatalogueChange;

/// A database call either refuses (the request was wrong) or fails (the database was).
#[derive(Debug)]
pub enum Failure {
    Refused(Refused),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Failure {
        Failure::Database(error)
    }
}

impl From<Refused> for Failure {
    fn from(refused: Refused) -> Failure {
        Failure::Refused(refused)
    }
}

fn product(barcode: String, name: String, price_centavos: i64, vat: String) -> Product {
    let vat = vat.chars().next().unwrap_or('?');
    Product {
        barcode,
        name,
        price: api_amount(Money::centavos(price_centavos)),
        vat,
    }
}

// ANCHOR: list
/// Escapes `%`, `_` and `\` so a search for "50%" means fifty percent, not "50 followed by anything".
fn like_pattern(search: &str) -> String {
    let escaped = search
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// Products whose name contains `search` (any case), in barcode order, one page at a time.
#[tracing::instrument(skip(pool), err(Debug))]
pub async fn list(
    pool: &PgPool,
    search: Option<&str>,
    page: i64,
    per_page: i64,
) -> Result<Vec<Product>, Failure> {
    let pattern = search.map(like_pattern);
    let rows = sqlx::query!(
        r#"SELECT barcode, name, price_centavos, vat
           FROM products
           WHERE $1::text IS NULL OR name ILIKE $1
           ORDER BY barcode
           LIMIT $2 OFFSET $3"#,
        pattern,
        per_page,
        (page.max(1) - 1) * per_page,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| product(r.barcode, r.name, r.price_centavos, r.vat))
        .collect())
}
// ANCHOR_END: list

#[tracing::instrument(skip(pool), err(Debug))]
pub async fn get(pool: &PgPool, barcode: &str) -> Result<Option<Product>, Failure> {
    let row = sqlx::query!(
        "SELECT barcode, name, price_centavos, vat FROM products WHERE barcode = $1",
        barcode
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| product(r.barcode, r.name, r.price_centavos, r.vat)))
}

// ANCHOR: insert
/// Adds a checked product. Uniqueness is the database's job: two clients adding the same barcode at once can't
/// both succeed, which a "look first, then insert" check in Rust couldn't promise.
#[tracing::instrument(skip(pool), err(Debug))]
pub async fn insert(pool: &PgPool, p: ValidProduct, actor: &str) -> Result<Product, Failure> {
    let mut tx = pool.begin().await?;
    crate::audit::act_as(&mut tx, actor).await?; // for the audit trail (chapter 19)
    let inserted = sqlx::query!(
        r#"INSERT INTO products (barcode, name, price_centavos, vat) VALUES ($1, $2, $3, $4)
           RETURNING barcode, name, price_centavos, vat"#,
        p.barcode,
        p.name,
        p.price.as_centavos(),
        p.vat.to_string(),
    )
    .fetch_one(&mut *tx)
    .await;
    match inserted {
        Ok(r) => {
            tx.commit().await?;
            Ok(product(r.barcode, r.name, r.price_centavos, r.vat))
        }
        Err(e)
            if e.as_database_error()
                .is_some_and(|d| d.is_unique_violation()) =>
        {
            Err(Refused::AlreadyExists(p.barcode).into())
        }
        Err(e) => Err(e.into()),
    }
}
// ANCHOR_END: insert

// ANCHOR: set_price
/// Changes a price and records the change, in one transaction: both happen, or neither does.
#[tracing::instrument(skip(pool), err(Debug))]
pub async fn set_price(
    pool: &PgPool,
    barcode: &str,
    price: &str,
    actor: &str,
) -> Result<Product, Failure> {
    let price = parse_price(price).map_err(|e| Refused::Invalid(vec![e]))?;
    let mut tx = pool.begin().await?;
    crate::audit::act_as(&mut tx, actor).await?; // for the audit trail (chapter 19)
    // FOR UPDATE locks the row until commit, so two changes to one price can't interleave.
    let old = sqlx::query_scalar!(
        "SELECT price_centavos FROM products WHERE barcode = $1 FOR UPDATE",
        barcode
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| Refused::NoSuchProduct(barcode.to_string()))?;
    let r = sqlx::query!(
        r#"UPDATE products SET price_centavos = $2 WHERE barcode = $1
           RETURNING barcode, name, price_centavos, vat"#,
        barcode,
        price.as_centavos(),
    )
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query!(
        "INSERT INTO price_changes (barcode, old_centavos, new_centavos) VALUES ($1, $2, $3)",
        barcode,
        old,
        price.as_centavos(),
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?; // dropped without commit (an error above), the transaction rolls back
    Ok(product(r.barcode, r.name, r.price_centavos, r.vat))
}
// ANCHOR_END: set_price

// ANCHOR: feed
/// The catalogue feed (Book 4, chapter 5): the changes after `after`, oldest first, at most `limit` of them. Times
/// are written in Philippine time, by the zone's name: Postgres reads a bare "+08" as POSIX, which means UTC-8.
pub async fn catalogue_changes(
    pool: &PgPool,
    after: i64,
    limit: i64,
) -> Result<Vec<CatalogueChange>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT seq, barcode, name, price_centavos, vat, discountable,
                  to_char(effective_at AT TIME ZONE 'Asia/Manila', 'YYYY-MM-DD HH24:MI') AS "from!"
           FROM catalogue_changes WHERE seq > $1 ORDER BY seq LIMIT $2"#,
        after,
        limit,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| CatalogueChange {
            seq: r.seq,
            barcode: r.barcode,
            name: r.name,
            price: api_amount(Money::centavos(r.price_centavos)),
            vat: r.vat,
            discountable: r.discountable,
            from: r.from,
        })
        .collect())
}
// ANCHOR_END: feed

// ANCHOR: schedule
/// A price that takes effect at `from` (Philippine time, "2026-12-20 06:00"). It goes into the feed now, with that
/// time, so every till has it in advance and applies it on time even if it's offline then; the back office's own
/// price changes when `apply_scheduled_prices` finds it due.
pub async fn schedule_price(
    pool: &PgPool,
    barcode: &str,
    price: &str,
    from: &str,
    actor: &str,
) -> Result<CatalogueChange, Failure> {
    let price = parse_price(price).map_err(|e| Refused::Invalid(vec![e]))?;
    let from: pos_core::DateTime = from.parse().map_err(|_| {
        Refused::Invalid(vec![FieldError {
            field: "from",
            message: format!("{from:?} is not a time like 2026-12-20 06:00"),
        }])
    })?;
    let mut tx = pool.begin().await?;
    crate::audit::act_as(&mut tx, actor).await?;
    // the feed's writers take turns, as in the trigger (migration 0011)
    sqlx::query("SELECT pg_advisory_xact_lock(19021)")
        .execute(&mut *tx)
        .await?;
    let seq = sqlx::query_scalar!(
        "INSERT INTO catalogue_changes (barcode, name, price_centavos, vat, discountable, effective_at, applied)
         SELECT barcode, name, $2, vat, discountable, ($3 || ' Asia/Manila')::timestamptz, false
         FROM products WHERE barcode = $1
         RETURNING seq",
        barcode,
        price.as_centavos(),
        from.to_string(),
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| Refused::NoSuchProduct(barcode.to_string()))?;
    tx.commit().await?;
    let change = catalogue_changes(pool, seq - 1, 1).await?;
    Ok(change.into_iter().next().expect("the change just recorded"))
}

/// Brings the back office's own prices up to date with scheduled prices that are now due; run every minute. The
/// update fires the feed's trigger, so the feed gets the price a second time: tills apply it again, and nothing
/// changes.
pub async fn apply_scheduled_prices(pool: &PgPool) -> Result<u64, Failure> {
    let mut tx = pool.begin().await?;
    crate::audit::act_as(&mut tx, "scheduled price").await?;
    let applied = sqlx::query!(
        "WITH due AS (
             UPDATE catalogue_changes SET applied = true
             WHERE NOT applied AND effective_at <= now()
             RETURNING seq, barcode, price_centavos
         ), latest AS (
             SELECT DISTINCT ON (barcode) barcode, price_centavos FROM due ORDER BY barcode, seq DESC
         )
         UPDATE products p SET price_centavos = latest.price_centavos
         FROM latest WHERE p.barcode = latest.barcode",
    )
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(applied)
}
// ANCHOR_END: schedule

// ANCHOR: open
/// Connects, runs the migrations that haven't run yet, and fills an empty catalogue with the sample products.
pub async fn open(url: &str, pool_size: u32) -> Result<PgPool, sqlx::Error> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(pool_size)
        .connect(url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    let mut tx = pool.begin().await?;
    let count = sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM products"#)
        .fetch_one(&mut *tx)
        .await?;
    if count == 0 {
        for (barcode, name, price, vat) in SAMPLE {
            let price = Money::parse(price).expect("sample prices are valid");
            sqlx::query!(
                "INSERT INTO products (barcode, name, price_centavos, vat, discountable) VALUES ($1, $2, $3, $4, $5)",
                barcode,
                name,
                price.as_centavos(),
                vat.to_string(),
                barcode != SAMPLE_NOT_DISCOUNTABLE, // as on the till (Book 4, chapter 5)
            )
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(pool)
}
// ANCHOR_END: open

// ANCHOR: check
/// For a server that connects with a role that can't change the schema (chapter 21): connects without
/// migrating, and refuses to start if the database is behind this binary's migrations, so a deploy that forgot
/// `back-office migrate` fails at once instead of at the first query that needs a new table.
pub async fn connect_migrated(
    url: &str,
    pool_size: u32,
) -> Result<PgPool, Box<dyn std::error::Error>> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(pool_size)
        .connect(url)
        .await?;
    let expected = sqlx::migrate!("./migrations")
        .iter()
        .map(|m| m.version)
        .max()
        .unwrap_or(0);
    let applied: Option<i64> =
        sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations WHERE success")
            .fetch_one(&pool)
            .await
            .map_err(|e| {
                format!("can't read the migrations table ({e}): run `back-office migrate` first")
            })?;
    if applied.unwrap_or(0) < expected {
        return Err(format!(
            "the database is at migration {}, this server needs {expected}: run `back-office migrate` first",
            applied.unwrap_or(0)
        )
        .into());
    }
    Ok(pool)
}
// ANCHOR_END: check
