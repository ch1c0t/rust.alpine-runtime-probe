# rust.alpine-runtime-probe

A dependency-free Rust probe for comparing static Linux executables
across Debian, stock Alpine, and custom Alpine images.

It reports OS and kernel details, process environment, working
directory, procfs, mounts, mapped shared libraries, and checks
kernel interactions used by language runtimes.

## Build and install as an APK

On Alpine 3.25, install the package build tools and build the APK:

```sh
apk add --no-cache alpine-sdk git rust binutils
cd packaging
abuild -r
```

The APK installs the statically linked executable at
`/usr/bin/alpine-runtime-probe`. Rust and binutils are build
dependencies; they are not required by the installed package.

The package CI runs the probe and uploads the APK. Tagged releases
publish the APK and its signing public key as separate assets.

Install a locally built package after trusting its public key:

```sh
cp ~/packages/alpine-runtime-probe-*.rsa.pub /etc/apk/keys/
apk add ~/packages/alpine-runtime-probe-*.apk
```

The `alpine.agent` host REPL installs the release APK and saves
the guest package-install stream under
`shared/alpine/packages/alpine-runtime-probe/<run-id>/install.log`.

See [docs/APK_RELEASE.md](docs/APK_RELEASE.md) for tagging and
publishing the signed APK release.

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
