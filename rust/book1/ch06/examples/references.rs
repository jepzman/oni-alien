//! Chapter 6 · references: looking without taking.
// ANCHOR: print
fn print_label(name: &String) {
    println!("[{name}]");
} // `name` is only a reference: nothing is dropped here
// ANCHOR_END: print

// ANCHOR: count
fn count_sale(sold: &mut u32) {
    *sold += 1; // change the value the reference points to
}
// ANCHOR_END: count

fn main() {
    // ANCHOR: main
    let name = String::from("Cappuccino 12 oz");
    for _copy in 0..2 {
        print_label(&name); // lend it; we still own it
    }
    println!("still ours: {name}");

    let mut sold = 0;
    count_sale(&mut sold);
    count_sale(&mut sold);
    println!("sold {sold}");
    // ANCHOR_END: main
}
