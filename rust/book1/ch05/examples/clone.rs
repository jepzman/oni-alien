//! Chapter 5 · clone makes a second owner, on purpose and at a cost.
fn main() {
    // ANCHOR: clone
    let name = String::from("Ground coffee 250 g, Benguet");
    let for_receipt = name.clone(); // a new heap buffer, with the same bytes
    let for_kitchen = name; // the original moves; the clone is independent
    println!("receipt: {for_receipt}");
    println!("kitchen: {for_kitchen}");
    // ANCHOR_END: clone
}
