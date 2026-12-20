Task: remove the root Cargo.toml publication guard and its adjacent Guard comment.
The initial checkout is clean; Cargo.toml is already version 0.1.2, but the guard remains.
Keep all other release text and all other manifests unchanged.
Validate the exact diff and run nice -n 10 tools/gate.sh; do not publish.
