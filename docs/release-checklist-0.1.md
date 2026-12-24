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

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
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

`.cargo_vcs_info.json` and `Cargo.toml.orig` are written into the archive by `cargo package`. They are not files in the tree.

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

## crates.io package

`Cargo.toml` has an `include` list (`publish = false` stays). The earlier notes above about `tools/` in the package are replaced by this list: `tools/` and the documents are not in the package now.

Output line of the gate step `crates.io package: file list and size`: `crates.io package: 68 files, archive 322639 bytes`

Extra paths of the `include` list:

- none (`EXTRA` of the gate step is empty). The data files of the function tests are under `tests/`.

Files left out of the package (owner answer 2026-12-07: the package holds the crate and the tests of its functions, not the tests of the repository), each by a `"!/tests/<file>.rs"` entry at the end of `include`:

- `tests/doc_examples.rs`: reads `docs/guide/` pages and the links of `README.md` to files outside the package.
- `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py`.
- `tests/lint_standard.rs`: runs `tools/lint/check_lints.py` and reads `tools/oracle/`.
- `tests/sverif.rs`: reads `spec/`, `PLAN.md`, `capi/`, `go/`, `python/` and the text of the source `Cargo.toml`, which `cargo package` rewrites.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-ht-hx`, Settings, Trusted Publishing: add repository `ricemath/ricemath-ht-hx-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: Settings, Environments: add the environment `crates-io` with required reviewers.
3. Push a tag `v<version>` that equals the version of `Cargo.toml`. A tag `v*` starts a light check (tests and `cargo package --locked`); trusted publishing sends the crate, and only for a version that is not on crates.io.

Result of the proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line: `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s` (pass).
- `cargo test --offline` in a copy of `package/ricemath-ht-hx-0.1.0/` outside the repository, last line: `    `--test sverif`` after `error: 4 targets failed:` (fail). 12 tests fail in 4 targets: `doc_examples` (1, a README or guide link goes to a file outside the package), `fn_docs` (5, read `tools/lint/check_fn_docs.py`), `lint_standard` (3, read `tools/lint/check_lints.py` and `tools/oracle/`), `sverif` (4, read `spec/`, `PLAN.md`, `capi/`, `go/`, `python/`, and the text of the source `Cargo.toml`, which `cargo package` rewrites). The folders to add are the folders that the package must not hold, and the `Cargo.toml` check cannot pass by an `include` entry. This row may not change tests: the owner decided (answer 2026-12-07) to leave these four files out of the package, as listed above.
- Rerun with the four files left out: not yet run. The run that added the `"!/tests/..."` entries could not call `cargo` outside `tools/gate.sh`. The two last lines go here after the rerun.
- The copy has no `rust-toolchain.toml`, so it builds with the default toolchain of the box.
