//! The till's database: SQLite through sqlx (Book 1, chapter 19), in the app's data folder.
//! Holds the catalogue, every sale and its receipt, and so the next invoice number.
use pos_core::sample::line;
use pos_core::{Invoice, Line, Money, TaxTreatment};
use sqlx::sqlite::{Sqlite, SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::{FromRow, Row, Transaction};

// ANCHOR: open
pub struct Store {
    pool: SqlitePool,
}

impl Store {
    /// Opens (creating if needed) the database at `url`, brings its tables up to date, and fills an empty
    /// catalogue with the sample shop's products.
    pub async fn open(url: &str) -> Result<Store, sqlx::Error> {
        let options: SqliteConnectOptions = url.parse()?;
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options.create_if_missing(true))
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        let store = Store { pool };
        if store.catalogue().await?.is_empty() {
            store.seed().await?;
        }
        Ok(store)
    }
    // ANCHOR_END: open

    async fn seed(&self) -> Result<(), sqlx::Error> {
        let rows = [
            ("4801000000016", "Cappuccino 12 oz", 15_000, 'V', true),
            ("4801000000023", "Iced coffee 16 oz", 16_500, 'V', true),
            ("4801000000030", "Ensaymada, ube", 8_500, 'V', true),
            ("4801000000047", "Pandesal, 10 pcs", 5_000, 'V', true),
            ("4802000000051", "Lakatan bananas, kg", 12_000, 'E', true),
            ("4801000000061", "Ground coffee 250 g", 39_500, 'V', false),
        ];
        for (position, (barcode, name, price, treatment, discountable)) in
            rows.into_iter().enumerate()
        {
            sqlx::query("INSERT INTO products VALUES (?, ?, ?, ?, ?, ?)")
                .bind(barcode)
                .bind(name)
                .bind(price)
                .bind(treatment.to_string())
                .bind(discountable)
                .bind(position as i64)
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    // ANCHOR: catalogue
    /// The catalogue in button order, as (barcode, a line of one).
    pub async fn catalogue(&self) -> Result<Vec<(String, Line)>, sqlx::Error> {
        #[derive(FromRow)]
        struct Row {
            barcode: String,
            name: String,
            price_centavos: i64,
            treatment: String,
            discountable: bool,
        }
        let rows: Vec<Row> = sqlx::query_as("SELECT * FROM products ORDER BY position")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let treatment = match r.treatment.as_str() {
                    "E" => TaxTreatment::Exempt,
                    "Z" => TaxTreatment::ZeroRated,
                    _ => TaxTreatment::Vatable,
                };
                let mut product = line(&r.name, 1, "0", treatment, r.discountable);
                product.unit_price = Money::centavos(r.price_centavos);
                (r.barcode, product)
            })
            .collect())
    }
    // ANCHOR_END: catalogue

    // ANCHOR: begin
    /// Starts saving a sale: takes SQLite's write lock (BEGIN IMMEDIATE), so no other sale can be saved meanwhile,
    /// and reads the next invoice number inside that lock. Dropping the result without `save` rolls back: the
    /// number was never used.
    pub async fn begin_sale(&self, first: u64) -> Result<NewSale, sqlx::Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let last: Option<i64> = sqlx::query_scalar("SELECT MAX(invoice_number) FROM sales")
            .fetch_one(&mut *tx)
            .await?;
        Ok(NewSale {
            tx,
            number: last.map_or(first, |n| n as u64 + 1),
        })
    }
    // ANCHOR_END: begin

    /// The number the next invoice gets: one more than the last saved, or the series' first number.
    pub async fn next_invoice_number(&self, first: u64) -> Result<u64, sqlx::Error> {
        let last: Option<i64> = sqlx::query_scalar("SELECT MAX(invoice_number) FROM sales")
            .fetch_one(&self.pool)
            .await?;
        Ok(last.map_or(first, |n| n as u64 + 1))
    }

    // ANCHOR: void
    /// Voids an issued invoice. Nothing is deleted or changed: the sale keeps its row and its number, and the void
    /// is recorded beside it, with when and why.
    pub async fn void_sale(&self, number: u64, at: &str, reason: &str) -> Result<(), VoidRefused> {
        if reason.trim().is_empty() {
            return Err(VoidRefused::NoReason);
        }
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let (sold, voided): (i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM sales WHERE invoice_number = ?1),
                    (SELECT COUNT(*) FROM voids WHERE invoice_number = ?1)",
        )
        .bind(number as i64)
        .fetch_one(&mut *tx)
        .await?;
        match (sold, voided) {
            (0, _) => return Err(VoidRefused::NoSuchInvoice(number)),
            (_, 1) => return Err(VoidRefused::AlreadyVoided(number)),
            _ => {}
        }
        sqlx::query("INSERT INTO voids (invoice_number, voided_at, reason) VALUES (?, ?, ?)")
            .bind(number as i64)
            .bind(at)
            .bind(reason.trim())
            .execute(&mut *tx)
            .await?;
        Ok(tx.commit().await?)
    }
    // ANCHOR_END: void

    // ANCHOR: summary
    /// The day's (YYYY-MM-DD) valid sales and voids, each counted and totalled.
    pub async fn day_summary(&self, day: &str) -> Result<DayTotals, sqlx::Error> {
        let row = sqlx::query(
            "SELECT COUNT(*) FILTER (WHERE v.invoice_number IS NULL),
                    COALESCE(SUM(s.total_centavos) FILTER (WHERE v.invoice_number IS NULL), 0),
                    COUNT(v.invoice_number),
                    COALESCE(SUM(s.total_centavos) FILTER (WHERE v.invoice_number IS NOT NULL), 0)
             FROM sales s LEFT JOIN voids v USING (invoice_number)
             WHERE substr(s.sold_at, 1, 10) = ?",
        )
        .bind(day)
        .fetch_one(&self.pool)
        .await?;
        Ok(DayTotals {
            sales: row.get(0),
            total: Money::centavos(row.get(1)),
            voids: row.get(2),
            voided: Money::centavos(row.get(3)),
        })
    }
    // ANCHOR_END: summary
}

// ANCHOR: new_sale
/// A sale being saved: holds the database's write lock and the number the invoice must carry.
pub struct NewSale {
    tx: Transaction<'static, Sqlite>,
    number: u64,
}

impl NewSale {
    pub fn number(&self) -> u64 {
        self.number
    }

    /// Saves the invoice (which must carry this sale's number) and its lines, and releases the lock.
    pub async fn save(mut self, invoice: &Invoice, receipt: &str) -> Result<(), sqlx::Error> {
        assert_eq!(
            invoice.number, self.number,
            "the invoice must carry the number this sale was given"
        );
        sqlx::query("INSERT INTO sales (invoice_number, sold_at, total_centavos, receipt) VALUES (?, ?, ?, ?)")
            .bind(invoice.number as i64)
            .bind(invoice.draft.at.to_string())
            .bind(invoice.amounts.amount_due.as_centavos())
            .bind(receipt)
            .execute(&mut *self.tx)
            .await?;
        for l in &invoice.draft.lines {
            sqlx::query("INSERT INTO sale_lines VALUES (?, ?, ?, ?)")
                .bind(invoice.number as i64)
                .bind(&l.description)
                .bind(l.quantity)
                .bind(l.amount().as_centavos())
                .execute(&mut *self.tx)
                .await?;
        }
        self.tx.commit().await
    }
}
// ANCHOR_END: new_sale

/// A day's totals. Voided sales are counted apart, never subtracted silently.
#[derive(Debug, Clone, PartialEq)]
pub struct DayTotals {
    pub sales: i64,
    pub total: Money,
    pub voids: i64,
    pub voided: Money,
}

/// Why a void was refused.
#[derive(Debug, thiserror::Error)]
pub enum VoidRefused {
    #[error("a void needs a reason")]
    NoReason,
    #[error("there is no invoice {0:010}")]
    NoSuchInvoice(u64),
    #[error("invoice {0:010} is already void")]
    AlreadyVoided(u64),
    #[error("the till's database failed: {0}")]
    Storage(#[from] sqlx::Error),
}
