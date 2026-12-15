//! Chapter 6 · a borrow lasts until its last use, not to the end of the block.
fn main() {
    // ANCHOR: nll
    let mut lines = vec![String::from("Cappuccino 12 oz")];
    let first = &lines[0];
    println!("first line: {first}"); // last use of `first`: the shared borrow ends here
    lines.push(String::from("Ensaymada, ube")); // so this mutable borrow is allowed
    println!("{} lines", lines.len());
    // ANCHOR_END: nll
}
