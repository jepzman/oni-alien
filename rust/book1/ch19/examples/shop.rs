//! Chapter 19 · a day at the shop, in an in-memory SQLite database.
use b1_ch19::{Product, Shop};

// ANCHOR: main
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let shop = Shop::open("sqlite::memory:").await?; // a file would be "sqlite://shop.db?mode=rwc"
    shop.add_product(&Product {
        barcode: 4_801_234_567_897,
        name: "Ground coffee 250 g".into(),
        price_centavos: 39_500,
        on_shelf: 5,
    })
    .await?;
    shop.add_product(&Product {
        barcode: 4_800_001_112_223,
        name: "Tablea, 100 g".into(),
        price_centavos: 12_000,
        on_shelf: 1,
    })
    .await?;

    let id = shop
        .record_sale(
            "2026-12-15 09:42",
            &[(4_801_234_567_897, 2), (4_800_001_112_223, 1)],
        )
        .await?;
    println!("sale {id} recorded");

    match shop
        .record_sale(
            "2026-12-15 10:05",
            &[(4_801_234_567_897, 1), (4_800_001_112_223, 1)],
        )
        .await
    {
        Ok(id) => println!("sale {id} recorded"),
        Err(problem) => println!("sale refused: {problem}"),
    }

    let coffee = shop
        .find(4_801_234_567_897)
        .await?
        .expect("coffee is in the catalogue");
    println!("{} on the shelf: {}", coffee.name, coffee.on_shelf);
    println!(
        "total for 2026-12-15: {}",
        shop.total_for_day("2026-12-15").await?
    );
    Ok(())
}
// ANCHOR_END: main
