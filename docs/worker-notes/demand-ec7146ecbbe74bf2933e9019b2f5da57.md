# demand-ec7146ec notes
Resolve merge conflicts of dev-001 into this branch in docs/sverif/report.md and tests/sverif.rs.
Keep both sides: union of tests and report rows, no conflict markers.
Then run cargo test --test sverif.
- resolved both files (report: HEAD D3/D4 rows + dev D5 rows, merged F1; sverif.rs: union of tests); running cargo test
- cargo test --test sverif: 60 passed, 0 failed, 9 ignored; report count line updated. Done.
