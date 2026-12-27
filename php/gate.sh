#!/usr/bin/env bash
# Gate of the PHP package: generator check, build, syntax, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'PHP: extension ffi is not loaded' >&2; exit 1; }

python3 -I tools/gen_php.py --check

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-ht-hx-capi
LIB="$PWD/target/release/libricemath_ht_hx_capi.so"
test -f "$LIB"

mkdir -p target/php
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/php/fixture_results.tsv

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

export RICEMATH_HT_HX_LIB="$LIB"
PHP="php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr"
for test in coverage errors loader page; do
  $PHP "php/tests/$test.php"
done
$PHP php/tests/replay.php target/php/fixture_results.tsv

$PHP php/examples/example.php > target/php/example.actual
awk '$0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' php/README.md > target/php/example.expected
diff -u target/php/example.expected target/php/example.actual
awk '$0 == "```php" { block = 1; next } block && $0 == "```" { exit } block { print }' php/README.md | diff -u - php/examples/example.php
echo "PHP: package tests passed"
