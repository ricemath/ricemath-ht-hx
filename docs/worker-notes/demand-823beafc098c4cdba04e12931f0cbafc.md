I will document the Perl binding and add a reproducible example checked against the document.
I will add documentation and temporary-copy distribution tests within the named task paths.
I will preserve the existing API, fixtures, gate, and dependency list.
I will run focused Perl checks and the declared project gate, and record results here.
The new tests fail before implementation: the document is absent and MANIFEST lacks the three new Perl files. Next I will add the example and full API reference.
The C library is built; the document now covers all 74 exports and binding conventions. I am checking formatting and copying actual example output into the document.
Focused distribution, documentation, and manifest tests pass (126 assertions); perlcritic passes. A temporary-copy mutation of output line 1 fails with that line named. The full gate is next.
README comparison with the dependency head confirms exactly one added Perl line. The gate has passed fixture/spec checks, Rust formatting/clippy and source lints, and is running the language test suites.
The README patch check confirms one addition and zero deletions against the checkout base. The gate is still progressing through the existing Rust suites without failures.
