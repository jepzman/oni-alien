//! Chapter 18 · three payments, one after another, then at the same time.
use std::time::{Duration, Instant};

use b1_ch18::Terminal;

/// Elapsed time rounded to the nearest 100 ms, so small timing noise doesn't show.
fn about(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 50) / 100 * 100
}

// ANCHOR: main
#[tokio::main]
async fn main() {
    let front = Terminal {
        name: "front",
        delay: Duration::from_millis(300),
        limit: 50_000,
    };
    let back = Terminal {
        name: "back",
        delay: Duration::from_millis(300),
        limit: 50_000,
    };
    let kiosk = Terminal {
        name: "kiosk",
        delay: Duration::from_millis(300),
        limit: 50_000,
    };

    let start = Instant::now();
    let a = front.authorise(38_500).await;
    let b = back.authorise(12_000).await;
    let c = kiosk.authorise(9_000).await;
    println!(
        "one after another: about {} ms, {:?} {:?} {:?}",
        about(start),
        a,
        b,
        c
    );

    let start = Instant::now();
    let (a, b, c) = tokio::join!(
        front.authorise(38_500),
        back.authorise(12_000),
        kiosk.authorise(9_000)
    );
    println!(
        "at the same time:  about {} ms, {:?} {:?} {:?}",
        about(start),
        a,
        b,
        c
    );
}
// ANCHOR_END: main
