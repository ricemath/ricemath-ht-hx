I will compare the gate requirements with the CI setup.
I will add fixed setup versions for missing prerequisites and test the coverage.
I will keep the gate checks intact and run focused tests and the project gate.
- 2026-12-14T18:54:24Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e46b2a0de03f4ac69a99dc02b9a9bb08.md.
The new coverage test failed on maturin before the fix. Setup now includes maturin 1.16.0, Windows tools and target, Python build support, and both lockfile fetches. Distribution packages use one fixed archive snapshot.
All 98 initial prerequisite tests passed. The full gate is running. Added pin checks and aligned gate jobs to Ubuntu 24.04 and Node 22.22.1. Bash syntax checks apply to shell scripts; the JavaScript test uses node --check.
The focused suite now passes 101 tests, including removed-provider and unpinned-version cases. An offline apt simulation accepted the snapshot option. Actual archive downloads remain a CI check because this run is offline.
Setup inventory: maturin 1.16.0; ruff 0.17.6; pytest 9.2.0; miss_hit 0.9.44; TypeScript 5.9.3; typescript-eslint 8.74.0; ESLint 9.39.5; Prettier 3.10.1; @types/node 22.20.7; gofumpt 0.8.0; goimports 0.31.0; staticcheck 0.8.2; golangci-lint 2.15.0.
Distribution tools use Ubuntu archive snapshot 20261201T000000Z: build-essential, clang-tidy, cppcheck, libffi-platypus-perl, octave-dev, libperl-critic-perl, libtest2-suite-perl, octave, perltidy, gcc-mingw-w64-x86-64, wine, python3-dev, python3-pip, python3-venv.
Workflow toolchains: Rust 1.100.1 with clippy and rustfmt; Node 22.22.1; Go 1.26.11. Rust targets: thumbv7em-none-eabihf, wasm32-unknown-unknown, x86_64-pc-windows-gnu. Fetches: root Cargo.lock (includes capi and wasm) and python/pyo3/Cargo.lock. Bash, coreutils, findutils, grep, diff, awk, tar, Git, Python, and core Perl commands come from the runner image.
Found that rust-toolchain.toml selects stable and overrides rustup default. A failing workflow regression exposed this in all three gate jobs. Each gate job now sets RUSTUP_TOOLCHAIN=1.100.1 so target installs, fetches and gate builds use the pinned compiler.
