fn main() {
    let mut total = 0;
    let screen = &mut total;
    let printer = &mut total;
    *screen += 15_000;
    *printer += 8_500;
    println!("{total}");
}
