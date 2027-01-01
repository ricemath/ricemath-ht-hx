# Platforms

## Release CI: how to run

The `release-ci` workflow runs only when a version tag matching `v*` is pushed or
when started by hand. To start it by hand, use the Actions page or run:

```sh
gh workflow run release-ci.yml --ref <branch>
```

The workflow has three jobs:

- `gate` runs `tools/gate.sh` on `ubuntu-latest` and checks that its final line is
  `GATE GREEN`. It sets up Rust with clippy, rustfmt, the microcontroller and WebAssembly
  targets, and Node.js 22. A missing tool stops the gate with `MISSING TOOL: name`.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64). When
  `capi/tests/smoke.c` exists, each runner also builds the C static library and
  compiles and runs the C smoke test with its native compiler.
- `emulated` runs release tests on `ubuntu-latest` using cross-rs with QEMU user
  emulation inside Docker images for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. These tests include the root crate's unit tests and
  full fixture replay with the spec tolerances.

Runner minutes for macOS, Windows, and arm runners count against the account in a
private repository. The result table of each run is added to this page by hand
after the run.
