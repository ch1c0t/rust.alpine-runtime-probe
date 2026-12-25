use std::fs;

pub fn print() {
    println!("\n== Relevant mounts ==");
    let path = "/proc/self/mountinfo";
    match fs::read_to_string(path) {
        Ok(text) => {
            for line in text.lines() {
                if line.contains(" / ") || line.contains(" /proc ")
                    || line.contains(" /mnt/shared ")
                {
                    println!("{}", line);
                }
            }
        }
        Err(error) => println!("{}: {}", path, error),
    }
}
