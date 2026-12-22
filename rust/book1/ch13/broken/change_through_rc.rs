use std::rc::Rc;

fn main() {
    let stock = Rc::new(vec![2_u32, 5]);
    let front = Rc::clone(&stock);
    front.push(1);
    println!("{stock:?}");
}
