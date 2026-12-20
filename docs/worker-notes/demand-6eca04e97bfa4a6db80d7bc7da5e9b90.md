Task: remove the root Cargo.toml publication guard and its adjacent Guard comment.
The initial checkout is clean; Cargo.toml is already version 0.1.2, but the guard remains.
Keep all other release text and all other manifests unchanged.
Validate the exact diff and run nice -n 10 tools/gate.sh; do not publish.
Verified exact two-line deletion against starting base a644d856; other manifests match that base. Launcher snapshots advance HEAD, so validation uses the fixed starting commit. Gate has passed prerequisite, release/package, fixture/spec, formatting and Rust lint checks; C checks are running.
- 2026-12-20T18:00:29Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-6eca04e97bfa4a6db80d7bc7da5e9b90.md.
