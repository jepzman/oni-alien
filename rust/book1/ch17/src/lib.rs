//! Book 1, Chapter 17 · Concurrency: several tills at once, sharing safely.
use std::sync::{Arc, Mutex};
use std::thread;

// ANCHOR: parallel
/// Adds up a day's sales on several threads. `thread::scope` lets the threads borrow `amounts`,
/// because every thread is joined before the scope ends.
pub fn total_in_parallel(amounts: &[i64], workers: usize) -> i64 {
    let chunk = amounts.len().div_ceil(workers.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = amounts
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().sum::<i64>()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a worker panicked"))
            .sum()
    })
}
// ANCHOR_END: parallel

// ANCHOR: stock
/// `tills` tills each try to sell `attempts` units from one shared stock. Returns (sold, refused, left).
pub fn sell_from_tills(stock: u32, tills: u32, attempts: u32) -> (u32, u32, u32) {
    let shelf = Arc::new(Mutex::new(stock));
    let mut handles = Vec::new();
    for _ in 0..tills {
        let shelf = Arc::clone(&shelf);
        handles.push(thread::spawn(move || {
            let (mut sold, mut refused) = (0, 0);
            for _ in 0..attempts {
                let mut on_shelf = shelf.lock().expect("lock poisoned");
                if *on_shelf > 0 {
                    *on_shelf -= 1;
                    sold += 1;
                } else {
                    refused += 1;
                }
            } // the lock is released each time `on_shelf` goes out of scope
            (sold, refused)
        }));
    }
    let (mut sold, mut refused) = (0, 0);
    for handle in handles {
        let (s, r) = handle.join().expect("a till panicked");
        sold += s;
        refused += r;
    }
    let left = *shelf.lock().expect("lock poisoned");
    (sold, refused, left)
}
// ANCHOR_END: stock

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn parallel_total_matches_a_plain_sum() {
        let amounts: Vec<i64> = (1..=10_000).collect();
        assert_eq!(total_in_parallel(&amounts, 4), amounts.iter().sum());
        assert_eq!(total_in_parallel(&[], 4), 0);
    }

    #[test]
    fn never_sells_more_than_the_shelf_holds() {
        for _ in 0..20 {
            assert_eq!(sell_from_tills(1_000, 4, 300), (1_000, 200, 0));
        }
    }
    // ANCHOR_END: tests
}
