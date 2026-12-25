use std::thread;
use std::time::{Duration, Instant};

pub fn run() -> Result<(), String> {
    let start = Instant::now();
    thread::sleep(Duration::from_millis(2));
    if start.elapsed() >= Duration::from_millis(1) {
        Ok(())
    } else {
        Err("monotonic clock did not advance".to_string())
    }
}
