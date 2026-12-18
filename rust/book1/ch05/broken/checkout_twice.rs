struct Cart {
    lines: Vec<String>,
}

impl Cart {
    fn checkout(self) -> usize {
        self.lines.len()
    }
}

fn main() {
    let cart = Cart { lines: vec![String::from("Cappuccino 12 oz")] };
    let first = cart.checkout();
    let second = cart.checkout();
    println!("{first} {second}");
}
