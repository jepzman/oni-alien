//! Logs and crash reports (Book 2, chapter 20): what the till writes down so that someone who can't see the shop's
//! laptop can still find out what happened, without writing down anything about the customers.
use std::path::{Path, PathBuf};

use pos_core::Invoice;

// ANCHOR: privacy
/// The log line for an issued invoice: its number, size and total. Never the buyer's name, address or TIN, nor a
/// discount holder's ID: logs get copied, emailed and pasted into chats, and those are personal data.
pub fn sale_line(invoice: &Invoice) -> String {
    format!(
        "invoice {} issued: {} line(s), total {}",
        invoice.number_text(),
        invoice.draft.lines.len(),
        invoice.amounts.amount_due
    )
}
// ANCHOR_END: privacy

// ANCHOR: report
/// A crash report: what a developer needs, in plain text the shop can read before sending it.
pub fn crash_report(
    version: &str,
    at: &str,
    message: &str,
    location: &str,
    backtrace: &str,
) -> String {
    format!(
        "Kape't Tinapay Till {version} stopped unexpectedly at {at}.\n\
         Sales saved before this moment are safe in the till's database.\n\n\
         What went wrong: {message}\n\
         Where: {location}\n\n\
         Backtrace (for the developer):\n{backtrace}\n"
    )
}

/// Replaces Rust's panic handling: write a crash report to `dir`, log it, then stop the till. A till that has hit
/// a bug doesn't carry on in a state nobody planned for; what it saved is safe, and it restarts clean.
pub fn install_panic_hook(
    dir: PathBuf,
    version: String,
    now: impl Fn() -> String + Send + Sync + 'static,
) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let at = now();
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        let location = info.location().map_or("unknown".into(), |l| l.to_string());
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let report = crash_report(&version, &at, &message, &location, &backtrace);
        let file = dir.join(format!("crash-{}.txt", at.replace([' ', ':'], "-")));
        let saved = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, &report));
        match saved {
            Ok(()) => log::error!(
                "crash: {message} at {location}; report saved to {}",
                file.display()
            ),
            Err(e) => log::error!("crash: {message} at {location}; report NOT saved: {e}"),
        }
        default_hook(info); // the usual message on standard error, too
        std::process::exit(101);
    }));
}
// ANCHOR_END: report

// ANCHOR: notice
/// The newest crash report not yet shown to the cashier, marked as shown (renamed to .seen).
pub fn take_crash_notice(dir: &Path) -> Option<PathBuf> {
    let mut reports: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("crash-") && n.ends_with(".txt"))
        })
        .collect();
    reports.sort();
    let newest = reports.pop()?;
    let seen = newest.with_extension("txt.seen");
    std::fs::rename(&newest, &seen).ok()?;
    Some(seen)
}
// ANCHOR_END: notice

#[cfg(test)]
mod tests {
    use super::*;
    use pos_core::sample::at;
    use pos_till_logic::{BuyerInput, Till};

    // ANCHOR: tests
    #[test]
    fn a_sale_is_logged_without_the_buyers_details() {
        let mut till = Till::new();
        for _ in 0..3 {
            till.add(5).unwrap();
        }
        let buyer = BuyerInput {
            business: true,
            name: "Cafe Uno Inc.".into(),
            address: "88 Ayala Ave., Makati City".into(),
            tin: "987-654-321-00000".into(),
        };
        let (invoice, _) = till.checkout(at(10, 5), &buyer, 32).unwrap();
        let line = sale_line(&invoice);
        assert_eq!(line, "invoice 0000001024 issued: 1 line(s), total 1,185.00");
        assert!(!line.contains("Cafe Uno") && !line.contains("987"));
    }

    #[test]
    fn crash_notices_are_shown_once() {
        let dir = std::env::temp_dir().join(format!("till-crashes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("crash-2026-12-15-10-40.txt"), "report").unwrap();
        let shown = take_crash_notice(&dir).unwrap();
        assert!(shown.ends_with("crash-2026-12-15-10-40.txt.seen"));
        assert_eq!(take_crash_notice(&dir), None); // already shown
        std::fs::remove_dir_all(&dir).unwrap();
    }
    // ANCHOR_END: tests
}
