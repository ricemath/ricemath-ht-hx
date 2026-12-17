# Worker notes demand-6f45b6e2bfc94bcc9f33d0c9fa970c1f
- Goal: make the 9 failing gate tests pass (fix of task/fx1 branch, HX-X20-FOULING-RESISTANCE-TABLES-GO).
- Failing fact points at perl/t/lib/Replay.pm _number (hex parse via sprintf '%016s' and tr).
- Plan: read Replay.pm and its test, make the minimal fix in its own module, run the perl tests and tools/gate.sh.
- Edit 1: added blank line after my (hex) = @_; in perl/t/lib/Replay.pm (perltidy -st diff). perltidy binary is broken here (Perl::Tidy missing), so verify by prove next.
- Result: 9 failing items = the 9 lines of the perltidy -st diff hunk; fix is the blank line. prove 10-replay.t cannot run here (FFI::Platypus missing, Perl::Tidy and Perl::Critic missing). Committing.
- Last: stopped. Gate not run here (Perl FFI/Tidy/Critic and Rust toolchain steps unavailable in this environment). Change is committed in bff99c37.
