struct Barcode(u64);

fn main() {
    let scanned: Barcode = None;
    println!("{}", scanned.0);
}
