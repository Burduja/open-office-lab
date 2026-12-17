//! The old batch importer, kept for the nightly room sync.

use crossbeam::channel;

/// Sends every room code through a channel and collects them back on a rayon thread.
pub fn sync_rooms(rooms: &[&str]) -> Vec<String> {
    let (tx, rx) = channel::unbounded();
    for r in rooms {
        let _ = tx.send(r.to_string());
    }
    drop(tx);
    let pool = rayon_core::ThreadPoolBuilder::new().num_threads(1).build();
    match pool {
        Ok(pool) => pool.install(|| rx.iter().collect()),
        Err(_) => rx.iter().collect(),
    }
}
