I will compare the gate requirements with the CI setup.
I will add fixed setup versions for missing prerequisites and test the coverage.
I will keep the gate checks intact and run focused tests and the project gate.
- 2026-12-14T18:54:24Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e46b2a0de03f4ac69a99dc02b9a9bb08.md.
The new coverage test failed on maturin before the fix. Setup now includes maturin 1.16.0, Windows tools and target, Python build support, and both lockfile fetches. Distribution packages use one fixed archive snapshot.
All 98 initial prerequisite tests passed. The full gate is running. Added pin checks and aligned gate jobs to Ubuntu 24.04 and Node 22.22.1. Bash syntax checks apply to shell scripts; the JavaScript test uses node --check.
The focused suite now passes 101 tests, including removed-provider and unpinned-version cases. An offline apt simulation accepted the snapshot option. Actual archive downloads remain a CI check because this run is offline.
