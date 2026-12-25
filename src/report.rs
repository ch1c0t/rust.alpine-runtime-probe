pub fn section(name: &str) {
    println!("\n== {} ==", name);
}

pub fn check(
    name: &str,
    result: Result<(), String>,
    failures: &mut usize,
) {
    match result {
        Ok(()) => println!("[PASS] {}", name),
        Err(error) => {
            *failures += 1;
            println!("[FAIL] {}: {}", name, error);
        }
    }
}
