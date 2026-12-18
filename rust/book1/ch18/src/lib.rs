//! Book 1, Chapter 18 · Async Rust and Tokio: card terminals that answer when they answer.
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

// ANCHOR: terminal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalError {
    Declined,
    TimedOut,
}

/// A simulated card terminal: it answers after `delay`, and approves amounts up to `limit`.
pub struct Terminal {
    pub name: &'static str,
    pub delay: Duration,
    pub limit: i64,
}

impl Terminal {
    /// Asks the bank to approve a payment. Returns an approval code.
    pub async fn authorise(&self, amount: i64) -> Result<u64, TerminalError> {
        sleep(self.delay).await; // waiting for the bank: the thread is free to do other work meanwhile
        if amount <= self.limit {
            Ok(amount as u64 % 997 * 1_000 + 42)
        } else {
            Err(TerminalError::Declined)
        }
    }
}
// ANCHOR_END: terminal

// ANCHOR: timeout
/// Gives the terminal `wait` to answer, and gives up after that.
pub async fn pay_with_timeout(
    terminal: &Terminal,
    amount: i64,
    wait: Duration,
) -> Result<u64, TerminalError> {
    match timeout(wait, terminal.authorise(amount)).await {
        Ok(answer) => answer,
        Err(_elapsed) => Err(TerminalError::TimedOut),
    }
}
// ANCHOR_END: timeout

// ANCHOR: many
/// Authorises many payments at once, one task each, and returns the answers in the order asked.
pub async fn authorise_all(
    terminal: Arc<Terminal>,
    amounts: &[i64],
) -> Vec<Result<u64, TerminalError>> {
    let mut tasks = JoinSet::new();
    for (i, &amount) in amounts.iter().enumerate() {
        let terminal = Arc::clone(&terminal);
        tasks.spawn(async move { (i, terminal.authorise(amount).await) });
    }
    let mut answers = vec![Err(TerminalError::TimedOut); amounts.len()];
    while let Some(done) = tasks.join_next().await {
        let (i, answer) = done.expect("a task panicked");
        answers[i] = answer;
    }
    answers
}
// ANCHOR_END: many

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    fn terminal(delay_ms: u64) -> Terminal {
        Terminal {
            name: "test",
            delay: Duration::from_millis(delay_ms),
            limit: 50_000,
        }
    }

    // ANCHOR: tests
    #[tokio::test(start_paused = true)]
    async fn approves_and_declines() {
        let t = terminal(300);
        assert!(t.authorise(38_500).await.is_ok());
        assert_eq!(t.authorise(80_000).await, Err(TerminalError::Declined));
    }

    #[tokio::test(start_paused = true)]
    async fn slow_terminal_times_out() {
        let answer = pay_with_timeout(&terminal(5_000), 38_500, Duration::from_millis(500)).await;
        assert_eq!(answer, Err(TerminalError::TimedOut));
    }

    #[tokio::test(start_paused = true)]
    async fn many_payments_take_as_long_as_one() {
        let start = Instant::now();
        let answers = authorise_all(Arc::new(terminal(300)), &[100, 200, 90_000]).await;
        assert_eq!(start.elapsed(), Duration::from_millis(300)); // paused time: exactly 300 ms
        assert_eq!(answers[2], Err(TerminalError::Declined));
    }
    // ANCHOR_END: tests
}
