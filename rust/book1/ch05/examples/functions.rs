//! Chapter 5 · moving into a function, and getting ownership back.
// ANCHOR: print
fn print_label(name: String) {
    println!("[{name}]");
} // `name` goes out of scope here: its String is freed
// ANCHOR_END: print

// ANCHOR: shout
fn shout(mut name: String) -> String {
    name.make_ascii_uppercase();
    name // returned: ownership goes back to the caller
}
// ANCHOR_END: shout

fn main() {
    // ANCHOR: main
    let name = String::from("Ensaymada, ube");
    print_label(name); // `name` moves into print_label

    let name = String::from("Ensaymada, ube");
    let name = shout(name); // in, and back out again
    println!("{name}");
    // ANCHOR_END: main
}
