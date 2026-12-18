//! The till's database: SQLite through sqlx (Book 1, chapter 19), in the app's data folder.
//! Holds the catalogue, every sale and its receipt, and so the next invoice number.
use pos_core::sample::line;
use pos_core::{Invoice, Line, Money, TaxTreatment};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::{FromRow, Row};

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

    // ANCHOR: save
    /// Saves an issued invoice and its lines, all or nothing.
    pub async fn save_sale(&self, invoice: &Invoice, receipt: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("INSERT INTO sales VALUES (?, ?, ?, ?)")
            .bind(invoice.number as i64)
            .bind(invoice.draft.at.to_string())
            .bind(invoice.amounts.amount_due.as_centavos())
            .bind(receipt)
            .execute(&mut *tx)
            .await?;
        for l in &invoice.draft.lines {
            sqlx::query("INSERT INTO sale_lines VALUES (?, ?, ?, ?)")
                .bind(invoice.number as i64)
                .bind(&l.description)
                .bind(l.quantity)
                .bind(l.amount().as_centavos())
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// The number the next invoice gets: one more than the last saved, or the series' first number.
    pub async fn next_invoice_number(&self, first: u64) -> Result<u64, sqlx::Error> {
        let last: Option<i64> = sqlx::query_scalar("SELECT MAX(invoice_number) FROM sales")
            .fetch_one(&self.pool)
            .await?;
        Ok(last.map_or(first, |n| n as u64 + 1))
    }

    /// How many sales on `day` (YYYY-MM-DD), and their total.
    pub async fn day_summary(&self, day: &str) -> Result<(i64, Money), sqlx::Error> {
        let row = sqlx::query("SELECT COUNT(*), COALESCE(SUM(total_centavos), 0) FROM sales WHERE substr(sold_at, 1, 10) = ?")
            .bind(day)
            .fetch_one(&self.pool)
            .await?;
        Ok((row.get(0), Money::centavos(row.get(1))))
    }
    // ANCHOR_END: save
}
