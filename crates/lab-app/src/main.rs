use chrono::Utc;
use lab_core::{desk_time, is_room_code, Visits};
use smallvec::SmallVec;

fn main() {
    let rooms: SmallVec<[&str; 4]> = ["A1", "B2", "X"].into_iter().collect();
    let visits = Visits::default();
    for room in lab_legacy::sync_rooms(&rooms).iter().filter(|r| is_room_code(r)) {
        println!("{} {room} visits={}", desk_time(Utc::now()), visits.record());
    }
}
