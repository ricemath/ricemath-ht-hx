# Worker notes demand-6f45b6e2bfc94bcc9f33d0c9fa970c1f
- Goal: make gate green for HX-X20 fouling-resistance fix branch (9 failing tests, perl/t/lib/Replay.pm perltidy diff).
- Plan: read perl/t/lib/Replay.pm and tools/gate.sh, apply the minimal formatting fix the diff shows, run the perl tests, commit.
- Head already has the blank line in Replay.pm; perltidy -st on it is clean (exit 0). Next: find the 9 failing tests.
