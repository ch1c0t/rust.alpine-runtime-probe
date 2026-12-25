use std::fs;
use std::process::Command;

pub fn print() {
    println!("\n== Operating system and kernel ==");
    for path in ["/etc/os-release", "/etc/alpine-release"] {
        println!("--- {} ---", path);
        if let Ok(text) = fs::read_to_string(path) {
            for line in text.lines() {
                if path.ends_with("alpine-release")
                    || line.starts_with("ID=")
                    || line.starts_with("VERSION_ID=")
                    || line.starts_with("PRETTY_NAME=")
                {
                    println!("{}", line);
                }
            }
        }
    }
    for path in ["/proc/sys/kernel/ostype",
        "/proc/sys/kernel/osrelease", "/proc/sys/kernel/version"] {
        let value = fs::read_to_string(path);
        println!("{}={:?}", path, value);
    }
    if let Ok(out) = Command::new("uname").arg("-a").output() {
        let value = String::from_utf8_lossy(&out.stdout);
        println!("uname={}", value.trim());
    }
}
