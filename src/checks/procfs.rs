use std::fs;

pub fn run() -> Result<(), String> {
    let status = fs::read_to_string("/proc/self/status")
        .map_err(|error| error.to_string())?;
    if status.contains("Name:") {
        Ok(())
    } else {
        Err("status file did not contain Name".to_string())
    }
}
