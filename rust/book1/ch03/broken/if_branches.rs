fn main() {
    let vat_exempt = true;
    let marker = if vat_exempt { 'E' } else { "V" };
    println!("{marker}");
}
