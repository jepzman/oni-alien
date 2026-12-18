//! Chapter 19 · a typo in SQL is found when the query runs, not when the program compiles.
#[tokio::main]
async fn main() {
    // ANCHOR: main
    let pool = sqlx::SqlitePool::connect("sqlite::memory:")
        .await
        .expect("connect");
    sqlx::query("CREATE TABLE products (barcode INTEGER PRIMARY KEY, price_centavos INTEGER)")
        .execute(&pool)
        .await
        .expect("create");
    let result = sqlx::query("SELECT barcode, price FROM products")
        .fetch_all(&pool)
        .await;
    match result {
        Ok(rows) => println!("{} rows", rows.len()),
        Err(error) => println!("query failed: {error}"),
    }
    // ANCHOR_END: main
}
