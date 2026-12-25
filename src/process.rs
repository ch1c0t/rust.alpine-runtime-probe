use std::env;
use std::fs;

pub fn print() {
    println!("\n== Process environment ==");
    println!("pid={}", std::process::id());
    println!("executable={:?}", env::current_exe());
    println!("PWD={:?}", env::var_os("PWD"));
    println!("HOME={:?}", env::var_os("HOME"));
    println!("PATH={:?}", env::var_os("PATH"));
    match env::current_dir() {
        Ok(path) => println!("current_dir={}", path.display()),
        Err(error) => println!("current_dir_error={}", error),
    }
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        let keys = ["Name:", "State:", "Uid:", "Gid:", "Threads:",
            "NoNewPrivs:", "Seccomp:", "CapEff:"];
        for line in status.lines() {
            if keys.iter().any(|key| line.starts_with(key)) {
                println!("{}", line);
            }
        }
    }
    println!("proc_self_exe={:?}", fs::read_link("/proc/self/exe"));
}
