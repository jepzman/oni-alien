use std::future::Future;
use std::sync::{Arc, Mutex};

async fn print_receipt() {}

/// Stands in for tokio::spawn, which has the same bound: the future must be Send.
fn spawn<F: Future + Send + 'static>(_future: F) {}

fn main() {
    let drawer = Arc::new(Mutex::new(0_i64));
    spawn(async move {
        let mut total = drawer.lock().unwrap();
        *total += 38_500;
        print_receipt().await;
    });
}
