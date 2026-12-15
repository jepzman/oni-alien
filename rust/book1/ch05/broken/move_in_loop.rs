fn print_label(name: String) {
    println!("[{name}]");
}

fn main() {
    let name = String::from("Cappuccino 12 oz");
    for _copy in 0..2 {
        print_label(name);
    }
}
