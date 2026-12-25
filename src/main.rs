mod checks;
mod maps;
mod mounts;
mod process;
mod report;
mod system;

fn main() {
    println!("alpine-runtime-probe v1");
    println!("rustc_version={}", option_env!("RUSTC_VERSION")
        .unwrap_or("unknown"));
    println!("rustc_host={}", option_env!("RUSTC_HOST")
        .unwrap_or("unknown"));
    println!("target_arch={}", std::env::consts::ARCH);
    println!("target_os={}", std::env::consts::OS);
    println!("target_env_musl={}", cfg!(target_env = "musl"));
    println!("crt_static={}", cfg!(target_feature = "crt-static"));
    system::print();
    process::print();
    mounts::print();
    maps::print();
    let failures = checks::run();
    report::section("Summary");
    if failures == 0 {
        println!("All runtime checks passed.");
    } else {
        println!("{} runtime check(s) failed.", failures);
        std::process::exit(2);
    }
}
