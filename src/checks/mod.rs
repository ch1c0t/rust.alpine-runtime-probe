mod child;
mod clock;
mod cwd;
mod procfs;
mod random;
mod socket;
mod thread;

use crate::report::check;

pub fn run() -> usize {
    let mut failures = 0;
    check("getcwd", cwd::run(), &mut failures);
    check("procfs read", procfs::run(), &mut failures);
    check("/dev/urandom read", random::run(), &mut failures);
    check("Unix socketpair", socket::run(), &mut failures);
    check("thread create/join", thread::run(), &mut failures);
    check("monotonic clock and sleep", clock::run(), &mut failures);
    check("fork/exec/wait", child::run(), &mut failures);
    failures
}
