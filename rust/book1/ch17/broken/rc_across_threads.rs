use std::rc::Rc;
use std::thread;

fn main() {
    let catalogue = Rc::new(vec![15_000, 8_500]);
    let shared = Rc::clone(&catalogue);
    let handle = thread::spawn(move || shared.len());
    println!("{}", handle.join().unwrap());
}
