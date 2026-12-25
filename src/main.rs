mod checks;
mod maps;
mod mounts;
mod process;
mod report;
mod system;

fn main() {
    println!("alpine-runtime-probe v1");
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
