# rust.alpine-runtime-probe

A dependency-free Rust probe for comparing static Linux executables
across Debian, stock Alpine, and custom Alpine images.

It reports OS and kernel details, process environment, working
directory, procfs, mounts, mapped shared libraries, and checks
kernel interactions used by language runtimes.

## Build in Alpine

Boot an Alpine 3.25 guest with `alpine.agent`, then run:

```sh
sh /mnt/shared/alpine/runtime-probe/source/build-alpine-runtime-probe.sh
```

The script installs Rust and binutils, compiles with
`-C target-feature=+crt-static`, and rejects an ELF interpreter
or any `DT_NEEDED` dynamic-library entry. It installs the executable
in `/usr/local/bin` and saves a copy in the shared directory.

The host REPL installer in `ch1c0t/alpine.agent` stages this
repository at a run-specific path and saves its complete install
stream to `shared/alpine/runtime-probe/<agent-run-id>/install.log`.

## Compare the same executable

The shared copy is deliberately stored on the 9p mount so that it
can be reused after switching guest ISOs. Copy it to `/tmp` before
executing it, because the shared mount may be `noexec`.

On the Debian host:

```sh
cd ~/shared/alpine/runtime-probe/<agent-run-id>
sha256sum alpine-runtime-probe
./alpine-runtime-probe > host.log 2>&1
echo "exit=$?"
(cd / && env -u PWD ./alpine-runtime-probe) > host-root.log 2>&1
echo "exit=$?"
```

In each Alpine guest, stock and custom:

```sh
cp /mnt/shared/alpine/runtime-probe/<agent-run-id>/alpine-runtime-probe /tmp/
chmod 755 /tmp/alpine-runtime-probe
sha256sum /tmp/alpine-runtime-probe
/tmp/alpine-runtime-probe > /mnt/shared/alpine/runtime-probe/<agent-run-id>/guest.log 2>&1
echo "exit=$?"
(cd / && env -u PWD /tmp/alpine-runtime-probe) \
  > /mnt/shared/alpine/runtime-probe/<agent-run-id>/root.log 2>&1
echo "exit=$?"
```

Do not rebuild between tests. Confirm that all SHA-256 values match.
Compare kernel versions, mount information, process restrictions,
working-directory results, and the individual `[PASS]`/`[FAIL]`
checks.

A successful Rust test does not prove that every Crystal runtime
system call works. It does help separate general static-executable
and kernel problems from Crystal-specific startup behaviour.
