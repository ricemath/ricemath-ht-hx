# Release checklist 0.1

The owner does the first publish. This row publishes nothing. `publish = false` stays in `Cargo.toml` until the owner removes it.

## Owner steps

1. Remove `publish = false` from `Cargo.toml`.
2. Run `tools/gate.sh`. Its last line is `GATE GREEN`.
3. Run `cargo package --offline --locked --list`.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag `v0.1.0`.

## Package file list

This is the output of `cargo package --offline --locked --list --allow-dirty`, run in this tree:

- `.cargo_vcs_info.json` (written into the archive by `cargo package`; not a file in the tree)
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig` (written into the archive by `cargo package`; not a file in the tree)
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-aae05e5f7a694771be2a58e5a9da309c.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/correction.yaml`
- `spec/crossflow_inverse.yaml`
- `spec/crossflow_mixed.yaml`
- `spec/crossflow_unmixed.yaml`
- `spec/flow.yaml`
- `spec/flow_inverse.yaml`
- `spec/lmtd.yaml`
- `spec/rating.yaml`
- `spec/shell_tube.yaml`
- `src/arrangement.rs`
- `src/correction.rs`
- `src/crossflow_inverse.rs`
- `src/crossflow_mixed.rs`
- `src/crossflow_unmixed.rs`
- `src/error.rs`
- `src/float.rs`
- `src/flow.rs`
- `src/flow_inverse.rs`
- `src/lib.rs`
- `src/lmtd.rs`
- `src/rating.rs`
- `src/shell_tube.rs`
- `src/solve.rs`
- `tests/common/mod.rs`
- `tests/correction.rs`
- `tests/crossflow_inverse.rs`
- `tests/crossflow_mixed.rs`
- `tests/crossflow_unmixed.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/flow.rs`
- `tests/flow_inverse.rs`
- `tests/lmtd.rs`
- `tests/rating.rs`
- `tests/replay_guard.rs`
- `tests/shell_tube.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

`tests/fixtures/` is in the package. The list has `tests/fixtures/MANIFEST`, `tests/fixtures/values.tsv` and `tests/fixtures/values_f32.tsv`.

`tools/` is in the package. The list has `tools/check_fixtures.py`, `tools/check_specs.py`, `tools/gate.sh` and the four files under `tools/oracle/`.

The fixture files on disk are 830621 bytes together (about 0.79 MiB): `values.tsv` 410815 bytes, `values_f32.tsv` 419145 bytes, `MANIFEST` 661 bytes. The owner decides if the package holds them.

## Open points

These points from `PLAN.md` ("Not measured or not done in the seed") are still open:

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror. The scale of each inverse row holds the condition of the root.
- No comparison with Shah and Sekulic tables or with another heat-exchanger package (not read, not installed, nothing downloaded).
- Route S of the 1-2 shell is skipped above NTU 20 for one shell (the matrix exponential loses digits) and route S of the crossflow series above NTU 100 (time). Route O alone covers those rows.
- The `no_std` build for `thumbv7em-none-eabihf` is a `SKIPPED` line in the gate when the target is not installed. `cargo test --no-default-features` runs the `no_std` mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint. There is no 1.85 toolchain build.
- No CI workflow file. Adding one is an owner step.
- Speed is not measured.

The seed line that the stub functions have no code, and so do not meet their tolerances, is not still open: the 22 functions are implemented. The float-mirror note stays: the mirror uses the C library of the host for `exp`, `expm1`, `log1p` and `sqrt`, the crate uses `libm`, and the factor 4 covers the difference. The gate is the check that the fixture bounds hold.
