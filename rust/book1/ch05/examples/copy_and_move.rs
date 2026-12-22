//! Chapter 5 · a Copy value and a moved value, side by side.
fn main() {
    // ANCHOR: copy
    let price: i64 = 15_000; // ₱150.00, in centavos
    let same_price = price; // i64 is Copy: the bits are copied, both stay usable
    println!("price = {price}, same_price = {same_price}");
    // ANCHOR_END: copy

    // ANCHOR: move
    let name = String::from("Cappuccino 12 oz");
    let label = name; // String is not Copy: ownership moves to `label`
    println!("label = {label}");
    // ANCHOR_END: move
}
