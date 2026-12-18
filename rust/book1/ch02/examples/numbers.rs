//! Chapter 2 · integer limits, and three ways to handle overflow on purpose.
fn main() {
    // ANCHOR: limits
    println!("u8  holds 0 to {}", u8::MAX);
    println!("i32 holds {} to {}", i32::MIN, i32::MAX);
    println!("i64 holds up to {} centavos", i64::MAX);
    // ANCHOR_END: limits

    // ANCHOR: overflow
    let stock: u8 = 250;
    println!("checked:    {:?}", stock.checked_add(10)); // None: it would overflow
    println!("saturating: {}", stock.saturating_add(10)); // stops at 255
    println!("wrapping:   {}", stock.wrapping_add(10)); // 260 - 256 = 4
    // ANCHOR_END: overflow
}
