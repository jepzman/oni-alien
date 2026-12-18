//! Book 1, Chapter 1 · build step: a first receipt, printed with format specifiers.
fn main() {
    // ANCHOR: receipt
    let shop = "Kape't Tinapay Cafe & Pantry";
    let item = "Cappuccino 12 oz";
    let quantity = 2;
    let price = 150; // whole pesos for now; Chapter 2 switches to centavos

    println!("{shop}");
    println!("{}", "-".repeat(32));
    println!("{quantity} x {item:<18} {:>9}", quantity * price);
    println!("{:<22} {:>9}", "TOTAL", quantity * price);
    // ANCHOR_END: receipt
}
