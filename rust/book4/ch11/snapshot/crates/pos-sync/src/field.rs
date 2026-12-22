//! How a till in the field is doing, from what the back office knows about it (Book 4, chapter 7): rules as a
//! plain function, so the fleet list's verdicts are tested without a database or a till.

// ANCHOR: health
/// What the back office knows about one till.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Observed {
    /// Seconds since its last heartbeat.
    pub seen_seconds_ago: i64,
    /// Its invoice clock minus the back office's, in seconds: positive when the till is ahead.
    pub skew_seconds: i64,
    pub waiting: u32,
    pub held: u32,
    /// Catalogue changes the till doesn't have yet.
    pub feed_behind: i64,
    /// Z readings whose journal hash the till now reports differently from the first time.
    pub journal_mismatches: u32,
    /// Crash reports received in the last seven days.
    pub crashes: u32,
}

/// How urgently a person should look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Fine,
    Look,
    Act,
}

/// The verdict, and every reason for it, most urgent first.
pub fn health(o: &Observed) -> (Level, Vec<String>) {
    let mut found: Vec<(Level, String)> = Vec::new();
    if o.journal_mismatches > 0 {
        found.push((
            Level::Act,
            format!(
                "the e-journal changed after {} Z reading(s) were reported",
                o.journal_mismatches
            ),
        ));
    }
    if o.held > 0 {
        found.push((
            Level::Act,
            format!("{} held document(s) in its outbox", o.held),
        ));
    }
    let online = o.seen_seconds_ago <= 30 * 60;
    if !online {
        found.push((
            Level::Look,
            format!("not heard from for {} minutes", o.seen_seconds_ago / 60),
        ));
    }
    if o.skew_seconds.abs() > 5 * 60 {
        let way = if o.skew_seconds > 0 {
            "ahead"
        } else {
            "behind"
        };
        found.push((
            Level::Look,
            format!("its clock is {} minutes {way}", o.skew_seconds.abs() / 60),
        ));
    }
    // Waiting sales and an old catalogue are normal for a while, and only worth a look on a till that's online.
    if online && o.waiting > 20 {
        found.push((
            Level::Look,
            format!("{} sales waiting to be sent", o.waiting),
        ));
    }
    if online && o.feed_behind > 0 {
        found.push((
            Level::Look,
            format!("{} catalogue change(s) behind", o.feed_behind),
        ));
    }
    if o.crashes > 0 {
        found.push((
            Level::Look,
            format!("{} crash report(s) this week", o.crashes),
        ));
    }
    found.sort_by_key(|(level, _)| std::cmp::Reverse(*level)); // stable: reasons keep their order within a level
    let level = found.first().map_or(Level::Fine, |(level, _)| *level);
    (level, found.into_iter().map(|(_, reason)| reason).collect())
}
// ANCHOR_END: health

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn a_quiet_till_is_fine() {
        assert_eq!(
            health(&Observed {
                seen_seconds_ago: 40,
                ..Observed::default()
            }),
            (Level::Fine, vec![])
        );
    }

    #[test]
    fn a_rewritten_journal_comes_first() {
        let o = Observed {
            seen_seconds_ago: 50 * 60,
            journal_mismatches: 1,
            skew_seconds: -400,
            ..Observed::default()
        };
        let (level, reasons) = health(&o);
        assert_eq!(level, Level::Act);
        assert_eq!(
            reasons[0],
            "the e-journal changed after 1 Z reading(s) were reported"
        );
        assert!(reasons.contains(&"its clock is 6 minutes behind".to_string()));
    }

    #[test]
    fn an_offline_till_isnt_blamed_for_waiting() {
        let o = Observed {
            seen_seconds_ago: 3 * 3600,
            waiting: 120,
            feed_behind: 4,
            ..Observed::default()
        };
        assert_eq!(
            health(&o),
            (
                Level::Look,
                vec!["not heard from for 180 minutes".to_string()]
            )
        );
    }
    // ANCHOR_END: tests
}
