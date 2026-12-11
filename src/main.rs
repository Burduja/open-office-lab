use chrono::Utc;
use smallvec::SmallVec;

fn main() {
    let mut rooms: SmallVec<[&str; 4]> = SmallVec::new();
    rooms.push("lab");
    rooms.push("office");
    println!("{} rooms at {}", rooms.len(), Utc::now());
}
