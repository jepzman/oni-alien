//! Chapter 21 · the real Money type, from pos-core.
use pos_core::Money;

fn main() {
    // ANCHOR: parse
    for typed in ["150", "150.5", "1,234.50", "-3.05", "19.999", "₱150", ""] {
        match Money::parse(typed) {
            Ok(amount) => println!(
                "{typed:>10} → {amount:>9} ({} centavos)",
                amount.as_centavos()
            ),
            Err(problem) => println!("{typed:>10} → refused: {problem}"),
        }
    }
    // ANCHOR_END: parse

    // ANCHOR: arithmetic
    let coffee = Money::parse("150").unwrap();
    let bread = Money::parse("85").unwrap();
    let total = coffee.times(2) + bread;
    let paid = Money::pesos(1_000);
    println!("total {total}, change {}", paid - total);
    println!("a third of ₱100.00: {}", Money::pesos(100).mul_ratio(1, 3));
    println!("two thirds:         {}", Money::pesos(100).mul_ratio(2, 3));
    let tenth: Money = (0..10).map(|_| Money::centavos(10)).sum();
    println!("ten 10-centavo coins: {tenth}");
    println!(
        "overflow? {:?}",
        Money::centavos(i64::MAX).checked_add(Money::centavos(1))
    );
    // ANCHOR_END: arithmetic
}
