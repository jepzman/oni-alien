//! The till's clock: invoices are dated in Philippine time, whatever time zone the machine is set to.
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pos_core::invoice::{Date, DateTime};

// ANCHOR: clock
/// Philippine Standard Time is UTC+8 all year: the Philippines has no daylight saving time.
const PHT_OFFSET_SECONDS: u64 = 8 * 60 * 60;

/// The date and time in the Philippines at the given instant, to the minute.
pub fn philippine_time(instant: SystemTime) -> DateTime {
    let seconds = instant
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
        + PHT_OFFSET_SECONDS;
    let (days, of_day) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_from_days(days);
    let date = Date::new(year, month, day).expect("a calendar date");
    DateTime::new(date, (of_day / 3_600) as u8, (of_day % 3_600 / 60) as u8).expect("a time of day")
}

/// Days since 1970-01-01 to a (year, month, day), by Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: u64) -> (u16, u8, u8) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // day of the 400-year era
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    let year = (yoe + era * 400 + i64::from(month <= 2)) as u16;
    (year, month, day)
}

/// Reads "YYYY-MM-DD HH:MM", the way invoices print the date and time (pos-core's parser since Book 4).
pub fn parse(text: &str) -> Option<DateTime> {
    text.parse().ok()
}
// ANCHOR_END: clock

// ANCHOR: port
/// Where the time comes from: a port (Book 4, chapter 2). Code that needs "now" asks a `Clock`, and each program
/// plugs in an adapter: the system's clock on a till, a fixed one in tests and demonstrations.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime;
}

/// The machine's clock, in Philippine time.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime {
        philippine_time(SystemTime::now())
    }
}

/// A clock stopped at one minute.
pub struct FixedClock(pub DateTime);

impl Clock for FixedClock {
    fn now(&self) -> DateTime {
        self.0
    }
}

/// The till's clock for a setting such as TILL_CLOCK: fixed at that minute if it reads as one, the system's if
/// it's unset or doesn't. (A setting that doesn't parse is ignored rather than fatal: the till must still sell.)
pub fn from_setting(setting: Option<&str>) -> Arc<dyn Clock> {
    match setting.and_then(parse) {
        Some(at) => Arc::new(FixedClock(at)),
        None => Arc::new(SystemClock),
    }
}
// ANCHOR_END: port

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn philippine_time_is_utc_plus_eight() {
        let at = |secs| philippine_time(UNIX_EPOCH + Duration::from_secs(secs)).to_string();
        assert_eq!(at(0), "1970-01-01 08:00");
        // 2026-12-15 01:42 UTC is 09:42 in Manila; 16:30 UTC is already the next day there.
        assert_eq!(at(1_797_298_920), "2026-12-15 09:42");
        assert_eq!(at(1_797_352_200), "2026-12-16 00:30");
        assert_eq!(at(1_709_164_800), "2024-02-29 08:00"); // a leap day
    }

    #[test]
    fn parse_reads_what_display_writes() {
        assert_eq!(
            parse("2026-12-15 09:42").unwrap().to_string(),
            "2026-12-15 09:42"
        );
        assert_eq!(parse("2026-02-30 09:42"), None);
        assert_eq!(parse("today"), None);
    }

    #[test]
    fn a_fixed_clock_is_used_only_for_a_time_it_can_read() {
        assert_eq!(
            from_setting(Some("2026-12-15 09:42")).now().to_string(),
            "2026-12-15 09:42"
        );
        let real = philippine_time(SystemTime::now()).date;
        for setting in [None, Some("yesterday")] {
            assert!(from_setting(setting).now().date >= real); // the system's clock
        }
    }
    // ANCHOR_END: tests
}
