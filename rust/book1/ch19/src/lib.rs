//! Book 1, Chapter 19 · Talking to a database: products and sales in SQLite, with sqlx.
use sqlx::FromRow;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use thiserror::Error;

// ANCHOR: types
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Product {
    pub barcode: i64,
    pub name: String,
    pub price_centavos: i64,
    pub on_shelf: i64,
}

#[derive(Debug, Error)]
pub enum ShopError {
    #[error("barcode {0} is not in the catalogue")]
    UnknownBarcode(i64),
    #[error("only {on_shelf} of {name} left, {wanted} wanted")]
    NotEnoughStock {
        name: String,
        on_shelf: i64,
        wanted: i64,
    },
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migration: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
}
// ANCHOR_END: types

// ANCHOR: open
pub struct Shop {
    pool: SqlitePool,
}

impl Shop {
    /// Opens (or creates) the database and brings its tables up to date.
    pub async fn open(url: &str) -> Result<Shop, ShopError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect(url)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Shop { pool })
    }
    // ANCHOR_END: open

    // ANCHOR: queries
    pub async fn add_product(&self, product: &Product) -> Result<(), ShopError> {
        sqlx::query(
            "INSERT INTO products (barcode, name, price_centavos, on_shelf) VALUES (?, ?, ?, ?)",
        )
        .bind(product.barcode)
        .bind(&product.name)
        .bind(product.price_centavos)
        .bind(product.on_shelf)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn find(&self, barcode: i64) -> Result<Option<Product>, ShopError> {
        let product = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE barcode = ?")
            .bind(barcode)
            .fetch_optional(&self.pool)
            .await?;
        Ok(product)
    }

    pub async fn total_for_day(&self, day: &str) -> Result<i64, ShopError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(total_centavos), 0) FROM sales WHERE substr(sold_at, 1, 10) = ?",
        )
        .bind(day)
        .fetch_one(&self.pool)
        .await?;
        Ok(total)
    }
    // ANCHOR_END: queries

    // ANCHOR: sale
    /// Records a sale of (barcode, quantity) lines: all of it, or none of it.
    pub async fn record_sale(&self, sold_at: &str, lines: &[(i64, i64)]) -> Result<i64, ShopError> {
        let mut tx = self.pool.begin().await?;
        let sale_id: i64 = sqlx::query_scalar(
            "INSERT INTO sales (sold_at, total_centavos) VALUES (?, 0) RETURNING id",
        )
        .bind(sold_at)
        .fetch_one(&mut *tx)
        .await?;
        let mut total = 0;
        for &(barcode, quantity) in lines {
            let product = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE barcode = ?")
                .bind(barcode)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or(ShopError::UnknownBarcode(barcode))?;
            if product.on_shelf < quantity {
                return Err(ShopError::NotEnoughStock {
                    name: product.name,
                    on_shelf: product.on_shelf,
                    wanted: quantity,
                });
            } // returning early drops `tx` without commit: everything above is rolled back
            let amount = product.price_centavos * quantity;
            sqlx::query("UPDATE products SET on_shelf = on_shelf - ? WHERE barcode = ?")
                .bind(quantity)
                .bind(barcode)
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO sale_lines (sale_id, barcode, quantity, amount_centavos) VALUES (?, ?, ?, ?)")
                .bind(sale_id)
                .bind(barcode)
                .bind(quantity)
                .bind(amount)
                .execute(&mut *tx)
                .await?;
            total += amount;
        }
        sqlx::query("UPDATE sales SET total_centavos = ? WHERE id = ?")
            .bind(total)
            .bind(sale_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(sale_id)
    }
    // ANCHOR_END: sale
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn shop() -> Shop {
        let shop = Shop::open("sqlite::memory:").await.unwrap();
        for (barcode, name, price, on_shelf) in [
            (4_801_234_567_897, "Ground coffee 250 g", 39_500, 5),
            (4_800_001_112_223, "Tablea, 100 g", 12_000, 1),
        ] {
            let product = Product {
                barcode,
                name: name.into(),
                price_centavos: price,
                on_shelf,
            };
            shop.add_product(&product).await.unwrap();
        }
        shop
    }

    // ANCHOR: tests
    #[tokio::test]
    async fn a_sale_updates_stock_and_the_day_total() {
        let shop = shop().await;
        shop.record_sale("2026-12-15 09:42", &[(4_801_234_567_897, 2)])
            .await
            .unwrap();
        assert_eq!(
            shop.find(4_801_234_567_897)
                .await
                .unwrap()
                .unwrap()
                .on_shelf,
            3
        );
        assert_eq!(shop.total_for_day("2026-12-15").await.unwrap(), 79_000);
        assert_eq!(shop.total_for_day("2026-12-16").await.unwrap(), 0);
    }

    #[tokio::test]
    async fn a_failed_sale_changes_nothing() {
        let shop = shop().await;
        let lines = [(4_801_234_567_897, 1), (4_800_001_112_223, 2)]; // only 1 tablea on the shelf
        assert!(matches!(
            shop.record_sale("2026-12-15 10:05", &lines).await,
            Err(ShopError::NotEnoughStock { .. })
        ));
        assert_eq!(
            shop.find(4_801_234_567_897)
                .await
                .unwrap()
                .unwrap()
                .on_shelf,
            5
        ); // rolled back
        assert_eq!(shop.total_for_day("2026-12-15").await.unwrap(), 0);
    }
    // ANCHOR_END: tests
}
