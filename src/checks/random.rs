use std::fs::File;
use std::io::Read;

pub fn run() -> Result<(), String> {
    let mut file = File::open("/dev/urandom")
        .map_err(|error| error.to_string())?;
    let mut bytes = [0_u8; 32];
    file.read_exact(&mut bytes)
        .map_err(|error| error.to_string())
}
