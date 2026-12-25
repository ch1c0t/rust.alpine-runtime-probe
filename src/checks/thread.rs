use std::thread;

pub fn run() -> Result<(), String> {
    let worker = thread::Builder::new()
        .name("runtime-probe".to_string())
        .spawn(|| {
            thread::current().name().unwrap_or("unnamed").to_string()
        })
        .map_err(|error| error.to_string())?;
    let name = worker.join().map_err(|_| "thread panicked".to_string())?;
    if name == "runtime-probe" {
        Ok(())
    } else {
        Err(format!("unexpected worker name: {}", name))
    }
}
