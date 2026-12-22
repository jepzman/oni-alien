//! Chapter 20 · measuring before optimising: three questions a till's code actually raises.
// run: --release
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

/// Runs `work` and prints how long it took, in milliseconds.
fn measure<T: std::fmt::Debug>(label: &str, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = black_box(work());
    println!(
        "{label:<34} took {:.2}ms",
        start.elapsed().as_secs_f64() * 1000.0
    );
    result
}

fn main() {
    // ANCHOR: layout
    let n = 5_000_000;
    let flat: Vec<i64> = (0..n).collect();
    let boxed: Vec<Box<i64>> = (0..n).map(Box::new).collect();
    let a = measure("sum of a Vec<i64>", || black_box(&flat).iter().sum::<i64>());
    let b = measure("sum of a Vec<Box<i64>>", || {
        black_box(&boxed).iter().map(|x| **x).sum::<i64>()
    });
    assert_eq!(a, b);
    // ANCHOR_END: layout

    // ANCHOR: lookup
    let catalogue: Vec<(u64, i64)> = (0..10_000)
        .map(|i| (4_800_000_000_000 + i, 100 + i as i64))
        .collect();
    let by_barcode: HashMap<u64, i64> = catalogue.iter().copied().collect();
    let scans: Vec<u64> = (0..10_000)
        .map(|i| 4_800_000_000_000 + (i * 7_919) % 10_000)
        .collect();
    let a = measure("10,000 lookups, scanning a Vec", || {
        scans
            .iter()
            .map(|code| {
                catalogue
                    .iter()
                    .find(|(c, _)| c == code)
                    .map_or(0, |(_, p)| *p)
            })
            .sum::<i64>()
    });
    let b = measure("10,000 lookups in a HashMap", || {
        scans.iter().map(|code| by_barcode[code]).sum::<i64>()
    });
    assert_eq!(a, b);
    // ANCHOR_END: lookup

    // ANCHOR: strings
    use std::fmt::Write;
    let lines: Vec<(String, i64)> = (0..200_000).map(|i| (format!("Item {i}"), i)).collect();
    let a = measure("receipt with a format! per line", || {
        let mut out = String::new();
        for (name, amount) in &lines {
            out += &format!("{name:<20}{amount:>10}\n");
        }
        out.len()
    });
    let b = measure("receipt written into one String", || {
        let mut out = String::with_capacity(lines.len() * 31);
        for (name, amount) in &lines {
            writeln!(out, "{name:<20}{amount:>10}").unwrap();
        }
        out.len()
    });
    assert_eq!(a, b);
    // ANCHOR_END: strings
}
