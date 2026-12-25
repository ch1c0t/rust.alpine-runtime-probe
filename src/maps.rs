use std::fs;

pub fn print() {
    println!("\n== Shared-library mappings ==");
    match fs::read_to_string("/proc/self/maps") {
        Ok(text) => {
            let mut found = false;
            for line in text.lines() {
                if line.contains(".so") || line.contains("ld-musl") {
                    println!("{}", line);
                    found = true;
                }
            }
            if !found {
                println!("<no shared-library mappings found>");
            }
        }
        Err(error) => println!("/proc/self/maps: {}", error),
    }
}
