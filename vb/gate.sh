#!/usr/bin/env bash
# Visual Basic: build the tests and the example with warnings as errors, replay the data, check the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/vb target/vb/nosrc
cargo build --release --offline --locked -p ricemath-ht-hx-capi
lib="$PWD/target/release/libricemath_ht_hx_capi.so"
cargo run --offline --locked --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/vb/fixture_results.tsv
for project in vb/tests/RiceMath.HtHx.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" --no-restore -c Release -warnaserror
done
env RICEMATH_HT_HX_LIB="$lib" RICEMATH_HT_HX_RESULTS="$PWD/target/vb/fixture_results.tsv" RICEMATH_HT_HX_PAGE="$PWD/vb/README.md" \
  dotnet target/vb/bin/RiceMath.HtHx.Vb.Tests/Release/net10.0/RiceMath.HtHx.Vb.Tests.dll
env RICEMATH_HT_HX_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example_output.txt
python3 -I - <<'CHECK_PAGE'
import re
from pathlib import Path
page = Path('vb/README.md').read_text()
match = re.search(r"```vb\n(.*?)```\n\s*The program prints:\n\n```text\n(.*?)```", page, re.S)
assert match, 'vb/README.md: no example with its output'
assert match.group(1) == Path('vb/example/Program.vb').read_text(), 'the example of the page is not vb/example/Program.vb'
assert match.group(2) == Path('target/vb/example_output.txt').read_text(), 'the output of the page differs from the run'
print('Visual Basic page example: passed')
CHECK_PAGE
echo "Visual Basic: passed"
