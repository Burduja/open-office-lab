//! Room codes, opening hours and a shared visit counter.

use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use regex::Regex;

/// A room code is one capital letter followed by one digit, like `B2`.
pub fn is_room_code(code: &str) -> bool {
    Regex::new(r"^[A-Z][0-9]$").map(|re| re.is_match(code)).unwrap_or(false)
}

/// Formats a timestamp the way the front desk prints it.
pub fn desk_time(at: DateTime<Utc>) -> String {
    at.format("%H:%M").to_string()
}

/// Counts visits across threads.
#[derive(Default)]
pub struct Visits(Mutex<u32>);

impl Visits {
    pub fn record(&self) -> u32 {
        let mut n = self.0.lock();
        *n += 1;
        *n
    }
}
