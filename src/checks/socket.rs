use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

pub fn run() -> Result<(), String> {
    let (mut left, mut right) = UnixStream::pair()
        .map_err(|error| error.to_string())?;
    let message = b"runtime-probe";
    left.write_all(message).map_err(|error| error.to_string())?;
    let mut received = [0_u8; 13];
    right.read_exact(&mut received)
        .map_err(|error| error.to_string())?;
    if received == *message {
        Ok(())
    } else {
        Err("socketpair returned unexpected data".to_string())
    }
}
