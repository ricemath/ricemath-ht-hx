# HX-X20-FOULING-RESISTANCE-TABLES-ADAPL

The expansion note says nothing was built for fouling resistance tables or the extra TEMA F factors. No public function is listed as built, so Ada and Perl must not gain a new binding. I will add one line to docs/expansion/x20-fouling-resistance-tables.md that records that, then run tools/gate.sh and require its last line to be GATE GREEN.

- Minute 0: read AGENTS.md, PLAN.md, and the expansion note. Confirmed the Rust, C, and Python parts all recorded "nothing built". Next: append the Ada and Perl line and start the gate.
- Minute 1: appended the Ada and Perl line to docs/expansion/x20-fouling-resistance-tables.md. No ada/ or perl/ code, because nothing is listed as built. Next: run tools/gate.sh.
- Minute 2: tools/gate.sh passed every step through the C library release smoke test, then the 30 minute command limit killed it during "C library: no_std static library". No gate error. About 5 minutes of session time may remain. Next: rerun tools/gate.sh; compiled artifacts should make the early steps faster.
- Minute 3: the second gate run reached Go staticcheck and exited 1 because /home/kevin/.cache/staticcheck is not writable (permission denied). The docs change did not cause it. Next: rerun tools/gate.sh with STATICCHECK_CACHE and GOLANGCI_LINT_CACHE under /tmp.
- Minute 4: with those caches the gate passed Go and the Ada build, then the 30 minute limit killed it during gnatprove phase 2. ada/ and docs/ were still clean aside from this note and the expansion line. Next: rerun the same gate with a longer limit so gnatprove and the later language steps can finish.
- 2026-12-17T00:16:03Z launcher: no commit for 61 s; 124 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:17:08Z launcher: no commit for 60 s; 189 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:18:10Z launcher: no commit for 60 s; 251 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:19:12Z launcher: no commit for 60 s; 313 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:20:15Z launcher: no commit for 60 s; 375 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:21:49Z launcher: no commit for 60 s; 470 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:22:51Z launcher: no commit for 60 s; 532 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:23:53Z launcher: no commit for 60 s; 594 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:25:32Z launcher: no commit for 62 s; 692 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:26:34Z launcher: no commit for 60 s; 755 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:29:09Z launcher: no commit for 60 s; 909 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:31:20Z launcher: no commit for 61 s; 1041 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:32:23Z launcher: no commit for 60 s; 1103 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:33:28Z launcher: no commit for 61 s; 1168 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
- 2026-12-17T00:34:31Z launcher: no commit for 61 s; 1232 s elapsed. Files changed so far: docs/expansion/x20-fouling-resistance-tables.md, docs/worker-notes/demand-6d6cbce2fb8b46cd87e31a0fc34b4d45.md.
