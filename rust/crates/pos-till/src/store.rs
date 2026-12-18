//! The till's database: SQLite through sqlx (Book 1, chapter 19), in the app's data folder.
//! Holds the catalogue, every sale and its receipt, and so the next invoice number.
use pos_core::sample::line;
use pos_core::{DateTime, Invoice, Line, Money, TaxTreatment};
use pos_protocol::{CatalogueChange, ZSummary};
use pos_sync::catalogue::{Change, Item, apply_due};

use crate::journal::{self, Check};
use crate::readings::{self, Closed, Reading, ReadingKind, Sold};
use sqlx::sqlite::{
    Sqlite, SqliteConnectOptions, SqliteConnection, SqlitePool, SqlitePoolOptions, SqliteRow,
};
use sqlx::{FromRow, Row, Transaction};

// ANCHOR: open
#[derive(Clone)]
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
            sqlx::query(
                "INSERT INTO products (barcode, name, price_centavos, treatment, discountable, position)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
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
                let product = product_line(r.name, r.price_centavos, r.treatment, r.discountable);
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
        let slip = format!("VOID\nInvoice No. {number:010}\nReason: {}", reason.trim());
        journal::append(&mut tx, at, "void", &slip).await?;
        Ok(tx.commit().await?)
    }
    // ANCHOR_END: void

    // ANCHOR: readings
    /// What the till sold since the last Z reading, without changing anything.
    pub async fn x_reading(&self, at: &str) -> Result<Reading, sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        period(&mut conn, ReadingKind::X, at).await
    }

    /// Closes the period: the same figures, saved under the next reset counter, with the report's text.
    /// The write lock makes sure no sale is saved between reading the figures and saving the reading.
    pub async fn z_reading(
        &self,
        at: &str,
        width: usize,
    ) -> Result<(Reading, String), sqlx::Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let reading = period(&mut tx, ReadingKind::Z, at).await?;
        let text = readings::render(&reading, width);
        sqlx::query("INSERT INTO z_readings VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(reading.z_counter as i64)
            .bind(at)
            .bind(reading.invoices.map(|(first, _)| first as i64))
            .bind(reading.invoices.map(|(_, last)| last as i64))
            .bind(reading.old_grand_total.as_centavos())
            .bind(reading.new_grand_total.as_centavos())
            .bind(&text)
            .execute(&mut *tx)
            .await?;
        journal::append(&mut tx, at, "z-reading", &text).await?;
        tx.commit().await?;
        Ok((reading, text))
    }
    // ANCHOR_END: readings

    /// The outbox, for the task that sends it (Book 4, chapter 4).
    pub fn outbox(&self) -> crate::sync::SqliteOutbox {
        crate::sync::SqliteOutbox {
            pool: self.pool.clone(),
        }
    }

    // ANCHOR: facts
    /// What a heartbeat reports about the till's data (Book 4, chapter 7): the outbox's waiting and held messages,
    /// the catalogue cursor, and the last Z reading with the hash of its entry in the e-journal.
    pub async fn heartbeat_facts(&self) -> Result<(u32, u32, i64, Option<ZSummary>), sqlx::Error> {
        let (waiting, held): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE held_at IS NULL), COUNT(*) FILTER (WHERE held_at IS NOT NULL AND resolved_at IS NULL)
             FROM outbox WHERE delivered_at IS NULL",
        )
        .fetch_one(&self.pool)
        .await?;
        #[derive(FromRow)]
        struct LastZ {
            z_counter: i64,
            taken_at: String,
            last_invoice: Option<i64>,
            new_grand_total_centavos: i64,
            hash: Option<String>,
        }
        let last_z: Option<LastZ> = sqlx::query_as(
            "SELECT z.z_counter, z.taken_at, z.last_invoice, z.new_grand_total_centavos,
                    (SELECT hash FROM journal j WHERE j.kind = 'z-reading' AND j.at = z.taken_at
                     ORDER BY seq DESC LIMIT 1) AS hash
             FROM z_readings z ORDER BY z.z_counter DESC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;
        let last_z = last_z.and_then(|z| {
            Some(ZSummary {
                counter: z.z_counter as u64,
                taken_at: z.taken_at,
                last_invoice: z.last_invoice.map(|n| n as u64),
                grand_total: pos_protocol::amount_text(Money::centavos(z.new_grand_total_centavos)),
                journal_hash: z.hash?,
            })
        });
        Ok((
            waiting as u32,
            held as u32,
            self.catalogue_cursor().await?,
            last_z,
        ))
    }
    // ANCHOR_END: facts

    // ANCHOR: resolve
    /// A person has dealt with a held message (Book 4, chapter 6): it's kept, with their note, and stops waiting
    /// for someone. Refuses a message that isn't held: delivered and waiting ones aren't anyone's to resolve.
    pub async fn resolve_held(&self, number: u64, note: &str) -> Result<bool, sqlx::Error> {
        let updated = sqlx::query(
            "UPDATE outbox SET resolved_at = datetime('now'), resolution = ?
             WHERE number = ? AND held_at IS NOT NULL AND resolved_at IS NULL",
        )
        .bind(note)
        .bind(number as i64)
        .execute(&self.pool)
        .await?;
        Ok(updated.rows_affected() == 1)
    }
    // ANCHOR_END: resolve

    // ANCHOR: feed
    /// The till's place in the back office's catalogue feed: the highest change it has (Book 4, chapter 5).
    pub async fn catalogue_cursor(&self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM catalogue_feed")
            .fetch_one(&self.pool)
            .await
    }

    /// Keeps changes pulled from the feed; one already kept is ignored, so a page fetched twice is harmless.
    pub async fn record_changes(&self, changes: &[CatalogueChange]) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        for change in changes {
            sqlx::query("INSERT OR IGNORE INTO catalogue_feed (seq, body) VALUES (?, ?)")
                .bind(change.seq)
                .bind(serde_json::to_string(change).expect("a change serializes"))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// Applies the kept changes that are due at `now` to the products, in one transaction, and returns their
    /// numbers. The rules are pos-sync's; this reads the rows and writes the result.
    pub async fn apply_due_changes(&self, now: DateTime) -> Result<Vec<i64>, sqlx::Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let rows = sqlx::query("SELECT barcode, name, price_centavos, treatment, discountable, seq FROM products ORDER BY position")
            .fetch_all(&mut *tx)
            .await?;
        let mut items: Vec<Item> = rows
            .iter()
            .map(|r| Item {
                barcode: r.get(0),
                line: product_line(r.get(1), r.get(2), r.get(3), r.get(4)),
                seq: r.get(5),
            })
            .collect();
        let bodies: Vec<String> =
            sqlx::query_scalar("SELECT body FROM catalogue_feed WHERE applied = 0 ORDER BY seq")
                .fetch_all(&mut *tx)
                .await?;
        let pending: Vec<Change> = bodies
            .iter()
            .filter_map(|body| serde_json::from_str::<CatalogueChange>(body).ok())
            .filter_map(|c| {
                Change::from_message(&c)
                    .map_err(|e| log::warn!("catalogue: {e}"))
                    .ok()
            })
            .collect();
        let applied = apply_due(&mut items, &pending, now);
        for (position, item) in items.iter().enumerate() {
            let l = &item.line;
            sqlx::query(
                "INSERT OR REPLACE INTO products (barcode, name, price_centavos, treatment, discountable, position, seq)
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&item.barcode)
            .bind(&l.description)
            .bind(l.unit_price.as_centavos())
            .bind(treatment_code(l.treatment))
            .bind(l.discountable)
            .bind(position as i64)
            .bind(item.seq)
            .execute(&mut *tx)
            .await?;
        }
        for seq in &applied {
            sqlx::query("UPDATE catalogue_feed SET applied = 1 WHERE seq = ?")
                .bind(seq)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(applied)
    }
    // ANCHOR_END: feed

    /// For demonstrations (examples/outbox.rs): a delivered sale waits again, as if its answer had been lost.
    pub async fn outbox_forget(&self, number: u64) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE outbox SET delivered_at = NULL, answer = NULL, due_at = 0 WHERE number = ?",
        )
        .bind(number as i64)
        .execute(&self.pool)
        .await
        .map(drop)
    }

    /// For demonstrations: a waiting sale's message claims a different amount, as a bug would make it.
    pub async fn outbox_tamper(&self, number: u64) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE outbox SET body = json_set(body, '$.amount_due', '1.00') WHERE number = ? AND delivered_at IS NULL",
        )
        .bind(number as i64)
        .execute(&self.pool)
        .await
        .map(drop)
    }

    /// The pool itself, for tests that go behind the store's back (chapter 15's tampering test).
    #[cfg(test)]
    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    // ANCHOR: day_closed
    /// Whether `day` (YYYY-MM-DD) is closed: a Z reading was taken that day and nothing was sold after it.
    /// The till only installs updates then (chapter 19).
    pub async fn day_closed(&self, day: &str) -> Result<bool, sqlx::Error> {
        let closed: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM z_readings z
                            WHERE substr(z.taken_at, 1, 10) = ?
                              AND z.z_counter = (SELECT MAX(z_counter) FROM z_readings)
                              AND NOT EXISTS (SELECT 1 FROM sales s
                                              WHERE s.invoice_number > COALESCE(z.last_invoice,
                                                    (SELECT COALESCE(MAX(last_invoice), 0) FROM z_readings))))",
        )
        .bind(day)
        .fetch_one(&self.pool)
        .await?;
        Ok(closed)
    }
    // ANCHOR_END: day_closed

    /// Recomputes the journal's hash chain (chapter 15).
    pub async fn verify_journal(&self) -> Result<Check, sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        journal::verify(&mut conn).await
    }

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

/// A product row as a line of one.
fn product_line(name: String, price_centavos: i64, treatment: String, discountable: bool) -> Line {
    let treatment = match treatment.as_str() {
        "E" => TaxTreatment::Exempt,
        "Z" => TaxTreatment::ZeroRated,
        _ => TaxTreatment::Vatable,
    };
    let mut product = line(&name, 1, "0", treatment, discountable);
    product.unit_price = Money::centavos(price_centavos);
    product
}

fn treatment_code(t: TaxTreatment) -> &'static str {
    match t {
        TaxTreatment::Vatable => "V",
        TaxTreatment::Exempt => "E",
        TaxTreatment::ZeroRated => "Z",
    }
}

// ANCHOR: period
/// The shell around `readings::reading`: reads where the last Z reading left off, every invoice since, and the
/// journal's head; the arithmetic is done in pos-till-logic (Book 4, chapter 2).
async fn period(
    conn: &mut SqliteConnection,
    kind: ReadingKind,
    at: &str,
) -> Result<Reading, sqlx::Error> {
    let closed = closed(&mut *conn).await?;
    let rows = sqlx::query(
        "SELECT s.invoice_number, v.invoice_number IS NOT NULL, s.gross_centavos, s.vatable_centavos,
                s.vat_centavos, s.exempt_centavos, s.zero_rated_centavos, s.discount_centavos, s.total_centavos
         FROM sales s LEFT JOIN voids v USING (invoice_number)
         WHERE s.invoice_number > ? ORDER BY s.invoice_number",
    )
    .bind(closed.covered_up_to as i64)
    .fetch_all(&mut *conn)
    .await?;
    let money = |row: &SqliteRow, i| Money::centavos(row.get(i));
    let sold: Vec<Sold> = rows
        .iter()
        .map(|row| Sold {
            number: row.get::<i64, _>(0) as u64,
            voided: row.get(1),
            gross: money(row, 2),
            vatable: money(row, 3),
            vat: money(row, 4),
            exempt: money(row, 5),
            zero_rated: money(row, 6),
            discount: money(row, 7),
            total: money(row, 8),
        })
        .collect();
    let journal_hash: Option<String> =
        sqlx::query_scalar("SELECT hash FROM journal ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&mut *conn)
            .await?;
    Ok(readings::reading(
        kind,
        at,
        closed,
        &sold,
        journal_hash.as_deref(),
    ))
}

/// Where the last Z reading left off. Invoice numbers only grow, so the highest one any Z reading covered is
/// where the period starts, even after a Z reading on a day with no sales.
async fn closed(conn: &mut SqliteConnection) -> Result<Closed, sqlx::Error> {
    let last: Option<(i64, i64)> = sqlx::query_as(
        "SELECT z_counter, new_grand_total_centavos FROM z_readings ORDER BY z_counter DESC LIMIT 1",
    )
    .fetch_optional(&mut *conn)
    .await?;
    let covered: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(last_invoice), 0) FROM z_readings")
        .fetch_one(&mut *conn)
        .await?;
    let (counter, grand_total) = last.unwrap_or((0, 0));
    Ok(Closed {
        z_counter: counter as u64,
        covered_up_to: covered as u64,
        grand_total: Money::centavos(grand_total),
    })
}
// ANCHOR_END: period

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

    /// Saves the invoice (which must carry this sale's number) and its lines, puts `message` (the sale as the back
    /// office receives it) in the outbox, and releases the lock: one transaction, so a recorded sale is always a
    /// sale to send (Book 4, chapter 4).
    pub async fn save(
        mut self,
        invoice: &Invoice,
        receipt: &str,
        message: &str,
    ) -> Result<(), sqlx::Error> {
        assert_eq!(
            invoice.number, self.number,
            "the invoice must carry the number this sale was given"
        );
        let b = &invoice.amounts;
        sqlx::query(
            "INSERT INTO sales (invoice_number, sold_at, total_centavos, receipt, gross_centavos, vatable_centavos,
                                vat_centavos, exempt_centavos, zero_rated_centavos, discount_centavos)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(invoice.number as i64)
        .bind(invoice.draft.at.to_string())
        .bind(b.amount_due.as_centavos())
        .bind(receipt)
        .bind(b.gross.as_centavos())
        .bind(b.vatable_sales.as_centavos())
        .bind(b.vat_amount.as_centavos())
        .bind(b.vat_exempt_sales.as_centavos())
        .bind(b.zero_rated_sales.as_centavos())
        .bind((b.less_vat + b.less_discount).as_centavos())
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
        journal::append(
            &mut self.tx,
            &invoice.draft.at.to_string(),
            "invoice",
            receipt,
        )
        .await?;
        // ANCHOR: outbox_insert
        sqlx::query("INSERT INTO outbox (kind, number, body) VALUES ('sale', ?, ?)")
            .bind(invoice.number as i64)
            .bind(message)
            .execute(&mut *self.tx)
            .await?;
        // ANCHOR_END: outbox_insert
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
