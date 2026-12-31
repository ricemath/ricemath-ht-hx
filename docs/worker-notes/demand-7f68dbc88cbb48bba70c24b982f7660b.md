I will inspect the existing COBOL and Excel XLL version interfaces and their coverage tests.
I will add only the missing language declarations or documentation and regenerate the gap lists.
I will run focused checks for the changed files; the factory runs the full gate after this session.
Both version interfaces are absent; I will implement a COBOL pointer-return paragraph and an XLL text UDF, with runtime checks against the existing version sources.
The COBOL test failed before implementation because both version copybooks were absent. Both interfaces are now written; regenerated coverage removes only the version line. Focused runtime and lint checks are starting.
Coverage and its self-test pass; the gap diff removes exactly `version: cobol excel-xll` and adds nothing. mw-test cannot collect Rust tests here, so I am using the focused Cargo test command and the existing XLL registration/replay harness directly.
All five focused COBOL Rust tests pass, including version_matches_package; both language lints pass. The base-text comparison was truncated by the command wrapper, so I verified the compact diff instead: exactly the two version gaps disappear, with no added line. The XLL runtime harness is running next.
XLL runtime passed: 101 registered functions, 0 failures; replay covered 5086 rows with 0 differences. Version text, repeated calls, registration, documentation, invalid inputs and unregister checks passed. C export coverage and rustdoc checks also passed.
Finished: both version APIs, documentation and tests are written. Focused checks pass; the full gate is intentionally left to the factory under the session rule.
