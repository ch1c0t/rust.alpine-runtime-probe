use std::env;

pub fn run() -> Result<(), String> {
    env::current_dir()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
