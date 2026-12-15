//! Chapter 18 · a terminal that never answers can't hold up the queue.
use std::time::Duration;

use b1_ch18::{Terminal, pay_with_timeout};

// ANCHOR: main
#[tokio::main]
async fn main() {
    let ok = Terminal {
        name: "front",
        delay: Duration::from_millis(200),
        limit: 50_000,
    };
    let stuck = Terminal {
        name: "back",
        delay: Duration::from_secs(60),
        limit: 50_000,
    };
    let wait = Duration::from_millis(500);

    for (terminal, amount) in [(&ok, 38_500), (&ok, 80_000), (&stuck, 38_500)] {
        match pay_with_timeout(terminal, amount, wait).await {
            Ok(code) => println!("{}: approved, code {code}", terminal.name),
            Err(problem) => println!(
                "{}: {problem:?}, ask for another payment method",
                terminal.name
            ),
        }
    }
}
// ANCHOR_END: main
