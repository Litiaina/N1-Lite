# N1 Lite product separation

N1 Lite is the NCX/NDX engine in `Litiaina/N1-Lite`. N1 LINK and M1 are developed
in `Litiaina/N1`. The products build separately and have no path, submodule or
runtime dependency on each other. The original source checkpoint is recorded in
[ORIGIN.md](../ORIGIN.md).

| Surface | N1 Lite identity |
| --- | --- |
| Engine package | `n1_lite` |
| Engine binary | `litiaina-n1-lite` |
| Backup helper | `litiaina-n1-lite-backup` |
| Shell package / binary | `n1_lite_shell` / `litiaina-n1-lite-shell` |
| Client crates | `n1_lite_cli_core`, `n1_lite_native_client` |
| Qualification binary | `n1-lite-release-proof` |
| Configuration | `n1_lite_config.ini` |
| Secrets | `n1_lite.env`; keys use `N1_LITE_*` |
| Default HTTPS / native listeners | `127.0.0.1:51001`, `127.0.0.1:51002` |
| Default setup listener | `0.0.0.0:51901` |
| Default install / setup mounts | `/opt/litiaina/n1-lite`, `/mnt/n1-lite` |
| Service | `litiaina-n1-lite.service` |
| Backup / operator units | `litiaina-n1-lite-backup*`, `litiaina-n1-lite-operator*` |
| Accel backend default | `n1-lite-primary` |

Use different credentials, control directories, member directories and backup
repositories for each product. Both may use separate directories on one physical
device, subject to their own failure-domain requirements. They must never share
one member directory. Lite refuses a `.n1-arc-pool.json` LINK member marker;
N1 LINK's enrollment already refuses nonempty member roots.

NCX/NDX, shard, pool and encrypted-backup encodings remain unchanged. Existing
storage magic and the named `n1/0.5` wire identifier retain their format meaning;
they are not references to a running N1 LINK or M1 service. Configure a Console
connection explicitly for the desired product and endpoint.

## Validation

The separated workspace's default `--all-targets` run passed 520 Rust tests,
with zero failures and two helper/opt-in exclusions. It includes the original
storage, upload, GC, repair, backup, native and CLI suites, plus the product
isolation regressions. Formatting and installer syntax checks passed.

The checks used RAM unit fixtures and a private XFS directory for the test that
requires a distinct second filesystem. The first RAM attempt did not set that
second path and failed its device-distinctness assertion; the corrected complete
run passed. An earlier HDD-fixture run was terminated because its broad flushes
competed with other work; it is not a completed test pass. Both attempt logs
remain in the external qualification evidence.

Reproduce with a build target outside the source tree and two different
filesystems for the following fixture roots:

```sh
export CARGO_TARGET_DIR=/path/to/build-target
export TMPDIR=/path/on/first-filesystem/temporary-fixtures
export N1_LITE_TEST_SECOND_FILESYSTEM=/path/on/second-filesystem/private-fixtures
mkdir -p "$TMPDIR" "$N1_LITE_TEST_SECOND_FILESYSTEM"
cargo test --workspace --all-targets --locked -- --test-threads=4
cargo test --workspace --doc --locked
cargo fmt --all -- --check
bash -n scripts/install-n1-lite-systemd.sh
```

This separation does not release either product or qualify hardware power loss,
large object populations, or comparative throughput. Historical test results
remain scoped to their original source checkpoints.
