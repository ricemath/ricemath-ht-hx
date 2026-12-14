Review the existing CPAN loader change and the post-check line budget.
Keep the planned loader and standalone tarball behavior intact.
Reduce redundant implementation or tests, then run focused Perl checks and the full gate.
Confirmed the prior change is present; reduce duplicate tarball build checks and preserve every license word during layout cleanup.
Reused t/21-dist.t for archive extraction and make test; removed the duplicate Python gate implementation. The first focused run found a perltidy backup; removed it.
Focused tests require the same PERL5LIB as the gate; rerunning with the installed local FFI::Platypus dependency.
All 587 Perl tests passed, including unpacked archive tests. Fixed two helper lint findings; full gate is running.
Task diff is 388 net added lines versus 546 before; license words match exactly. Perl helper lint passes; gate continues through Rust checks.
Gate hit a sandbox-only Go cache write failure; rerun with XDG_CACHE_HOME in /tmp. License content verified against LICENSE-MIT, LICENSE-APACHE and NOTICE.
Gate rerun is progressing with the writable cache; task diff remains 390 net added lines and whitespace checks pass.
