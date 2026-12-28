Plan: read AGENTS.md, java README/ReplayTest, tools/gate.sh java step; build gen_swift.py, Package, tests, gate.sh, README.
- turn ~6: read headers (no bulk/batch yet; 100ish propagate calls -> tsv). Writing tools/gen_swift.py next.
- 2026-12-28T00:05:34Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-cea42fee117e4e0eaa60f1f796f12257.md.
- turn ~12: tools/gen_swift.py written; now Package.swift, Support.swift, tests, gate.sh, README
- turn ~16: tests+gate.sh written; compiling swift (cargo build in bg)
- turn ~20: ruff clean; swift test running in bg to /tmp/swift-test.log; next: README page
- turn ~23: README written, check_pages ok; running swift test
- turn ~26: 13 tests pass; now fill example output, run swift/gate.sh, commit
- turn ~32: gate green (13 tests), skip path ok, ruff/lints/pages ok. Final.
