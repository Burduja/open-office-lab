use chrono::Utc;
use crossbeam_epoch as epoch;
use regex::Regex;
use smallvec::SmallVec;
use std::cell::Cell;
use thread_local::ThreadLocal;

fn main() {
    let rooms: SmallVec<[&str; 4]> = ["A1", "B2", "X"].into_iter().collect();
    let code = Regex::new(r"^[A-Z][0-9]$").unwrap();
    let visits: ThreadLocal<Cell<u32>> = ThreadLocal::new();
    let guard = epoch::pin();
    for room in rooms.iter().filter(|r| code.is_match(r)) {
        let count = visits.get_or(|| Cell::new(0));
        count.set(count.get() + 1);
        println!("{} {room} visits={}", Utc::now().format("%H:%M"), count.get());
    }
    drop(guard);
}
