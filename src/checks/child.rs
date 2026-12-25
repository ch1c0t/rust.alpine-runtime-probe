use std::process::Command;

pub fn run() -> Result<(), String> {
    let status = Command::new("/bin/sh")
        .args(["-c", "exit 23"])
        .status()
        .map_err(|error| error.to_string())?;
    if status.code() == Some(23) {
        Ok(())
    } else {
        Err(format!("unexpected child status: {}", status))
    }
}
