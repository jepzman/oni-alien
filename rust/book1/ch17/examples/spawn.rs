//! Chapter 17 · spawning threads and collecting their results.
use std::thread;

fn main() {
    // ANCHOR: spawn
    let tills = ["front", "back", "kiosk"];
    let mut handles = Vec::new();
    for (i, name) in tills.into_iter().enumerate() {
        handles.push(thread::spawn(move || {
            let sales = (i as i64 + 1) * 10_000; // pretend each till rang something up
            (name, sales)
        }));
    }
    for handle in handles {
        let (name, sales) = handle.join().unwrap(); // wait for each, in order
        println!("{name}: {sales}");
    }
    // ANCHOR_END: spawn
}
