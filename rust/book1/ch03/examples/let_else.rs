//! Chapter 3 · if let and let else, with the result of parse().
fn main() {
    // ANCHOR: iflet
    let typed = "3";
    if let Ok(quantity) = typed.parse::<u32>() {
        println!("adding {quantity}");
    }
    // ANCHOR_END: iflet

    // ANCHOR: letelse
    for typed in ["12", "twelve"] {
        let Ok(quantity) = typed.parse::<u32>() else {
            println!("{typed:?} is not a quantity; ask again");
            continue;
        };
        println!("adding {quantity}");
    }
    // ANCHOR_END: letelse
}
