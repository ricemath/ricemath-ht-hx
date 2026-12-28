#!/usr/bin/env bash
# Build, test and run the example of the Swift package. Run it from any folder.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "swift gate: ERROR: $*" >&2; exit 1; }

echo "== Swift: the generated files are up to date"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
cargo build --release --offline --locked -p ricemath-ht-hx-capi
test -f target/release/libricemath_ht_hx_capi.so || fail "the C library was not built"

echo "== Swift: the replay data of the Java tests"
mkdir -p target/swift
cargo run --offline --locked --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/swift/fixture_results.tsv
test -s target/swift/fixture_results.tsv || fail "the replay data is empty"

LINK=(-Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
PACKAGE=(--package-path swift --scratch-path "$PWD/target/swift")

echo "== Swift: tests"
status=0
output=$(HX_RESULTS="$PWD/target/swift/fixture_results.tsv" swift test "${PACKAGE[@]}" "${LINK[@]}" 2>&1) || status=$?
echo "$output"
[ "$status" -eq 0 ] || fail "swift test exited with $status"
if echo "$output" | grep -Eqi 'skipped|warning:'; then fail "a test was skipped or the build has a warning"; fi
executed=$(echo "$output" | sed -nE 's/.*Executed ([0-9]+) tests?, with 0 failures.*/\1/p' | tail -n 1)
[ -n "$executed" ] && [ "$executed" -gt 0 ] || fail "no XCTest test was executed"
echo "Swift: $executed tests executed"

echo "== Swift: the example of the page"
swift build "${PACKAGE[@]}" "${LINK[@]}" --product RiceMathHtHxExample
bin=$(swift build "${PACKAGE[@]}" --show-bin-path)
awk '$0 == "## Example" { on = 1 } on && $0 == "```swift" { block = 1; next } block && $0 == "```" { exit } block { print }' swift/README.md > target/swift/example.swift
awk '$0 == "## Example" { on = 1 } on && $0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' swift/README.md > target/swift/example.expected
test -s target/swift/example.swift || fail "the page has no swift example"
test -s target/swift/example.expected || fail "the page has no text output of the example"
diff -u target/swift/example.swift swift/Sources/RiceMathHtHxExample/main.swift
"$bin/RiceMathHtHxExample" > target/swift/example.actual
diff -u target/swift/example.expected target/swift/example.actual
echo "Swift: gate passed"
