# Worker notes demand-6f45b6e2bfc94bcc9f33d0c9fa970c1f
- Goal: make gate green for HX-X20 fouling-resistance fix branch (9 failing tests, perl/t/lib/Replay.pm perltidy diff).
- Plan: read perl/t/lib/Replay.pm and tools/gate.sh, apply the minimal formatting fix the diff shows, run the perl tests, commit.
- Head already has the blank line in Replay.pm; perltidy -st on it is clean (exit 0). Next: find the 9 failing tests.
- Replay.pm: perltidy clean, prove 7/9 files pass with FFI on @INC (00,01,02,03,20,22-examples,22-pod). Remaining 10-replay (needs RICEMATH_HT_HX_RESULTS env; approval blocked) and 21-dist (make test_dynamic). No code bug found; fact's diff is stale vs head abf6a4d6.
