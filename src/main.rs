use chrono::Utc;
use regex::Regex;
use smallvec::SmallVec;
use thread_local::ThreadLocal;

fn main() {
    let mut rooms: SmallVec<[&str; 4]> = SmallVec::new();
    rooms.push("lab");
    rooms.push("office");

    let code = Regex::new(r"^[a-z]+$").unwrap();
    let valid = rooms.iter().filter(|r| code.is_match(r)).count();

    let visits: ThreadLocal<u32> = ThreadLocal::new();
    let count = visits.get_or(|| valid as u32);

    println!("{} valid rooms of {} at {}", count, rooms.len(), Utc::now());
}
