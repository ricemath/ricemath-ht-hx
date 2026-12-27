#!/usr/bin/env bash
# Gate of the Kotlin package: build the Java and Kotlin sources, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib" >&2; exit 1; }

echo "Kotlin: the generated files are current"
python3 tools/gen_kotlin.py --check

OUT=target/kotlin
mkdir -p "$OUT"
cargo build --release --offline --locked -p ricemath-ht-hx-capi
# The replay data: the command of the Java step of tools/gate.sh, with its output here.
cargo run --offline --locked --release --quiet -p ricemath-ht-hx-wasm --example fixture_results > "$OUT/fixture_results.tsv"

rm -rf "$OUT/java" "$OUT/classes" "$OUT/example"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/hthx/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin/com/ricemath/hthx/kotlin/*.kt kotlin/src/test/kotlin/*.kt

LIB="$PWD/target/release/libricemath_ht_hx_capi.so"
CP="$OUT/classes:$OUT/java:$STDLIB"
run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.ht-hx.lib="$LIB" \
    -Dhx.headers="$PWD/capi/include/ricemath_hx.h,$PWD/capi/include/ricemath_ht_hx_uncertain.h" \
    -Dhx.tsv="$PWD/kotlin/not-in-this-package.tsv" -Dhx.readme="$PWD/kotlin/README.md" \
    -Dhx.results="$PWD/$OUT/fixture_results.tsv" -cp "$CP" "$@"
}
for test in coverage replay errors page; do
  echo "Kotlin test: $test"
  run_java com.ricemath.hthx.kotlin.TestMainKt "$test"
done

# The example of the page: the kotlin block is the program, the text block is its output.
awk '$0 == "```kotlin" { block = 1; next } block && $0 == "```" { exit } block { print }' kotlin/README.md > "$OUT/example/Example.kt"
awk '$0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' kotlin/README.md > "$OUT/example.expected"
[ -s "$OUT/example/Example.kt" ] && [ -s "$OUT/example.expected" ] || { echo "Kotlin: the page has no example" >&2; exit 1; }
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example" "$OUT/example/Example.kt"
run_java -cp "$OUT/example:$CP" ExampleKt > "$OUT/example.actual"
diff -u "$OUT/example.expected" "$OUT/example.actual"
echo "Kotlin: tests and the example of the page passed"
