//! Chapter 8 · String and &str, bytes and characters.
fn main() {
    // ANCHOR: build
    let mut label = String::from("Piña");
    label.push_str(" juice");
    label.push(' ');
    label += "₱75";
    println!("{label}");
    // ANCHOR_END: build

    // ANCHOR: lengths
    for text in ["Tea", "Piña", "₱75"] {
        println!(
            "{text:5} {} bytes, {} chars",
            text.len(),
            text.chars().count()
        );
    }
    // ANCHOR_END: lengths

    // ANCHOR: slices
    let name = String::from("Ensaymada, ube");
    let first: &str = &name[0..9]; // bytes 0 to 8: all ASCII, so also characters
    println!("{first}");
    println!("{:?}", "₱75".get(0..1)); // not on a character boundary: None, no panic
    println!("{:?}", "₱75".get(0..3)); // the ₱ sign is 3 bytes
    // ANCHOR_END: slices
}
