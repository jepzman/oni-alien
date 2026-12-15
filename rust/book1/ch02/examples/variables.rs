//! Chapter 2 · let, mut and shadowing.
fn main() {
    // ANCHOR: let
    let shop = "Kape't Tinapay";
    let mut items_sold = 0;
    items_sold += 1;
    items_sold += 2;
    println!("{shop}: {items_sold} items sold");
    // ANCHOR_END: let

    // ANCHOR: shadow
    let quantity = "3"; // text, as typed at the till
    let quantity: u32 = quantity.parse().expect("not a whole number");
    let quantity = quantity * 2; // a new `quantity`, shadowing the last
    println!("quantity = {quantity}");
    // ANCHOR_END: shadow
}
