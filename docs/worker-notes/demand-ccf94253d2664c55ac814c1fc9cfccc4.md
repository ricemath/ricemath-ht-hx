Implement HX-JAVA-2: package native libraries in the Java jar and add Maven release metadata and workflow.
Read the repository plan and provenance before changing the existing Java loader and offline gate.
Verify jar replay without loader overrides, missing-platform diagnostics, and Maven/workflow metadata.
Run the declared project gate; do not publish, tag, or change git metadata.
Confirmed regression tests fail on the base (missing Maven workflow and jar-native load); added platform normalization, private extraction, unload-before-cleanup, and dependency-free Maven metadata.
Added the five-target native build/merged jar/replay workflow and protected tag-only Central publishing; integrated XML metadata validation and jar replay/cleanup into the offline gate. Workflow regression tests now pass.
Adjusted workflow assertions for its shell test loop; both Node checks now pass. Focused Java compile/replay/javadoc/jar cleanup checks are running; Maven XML validation and workflow inline Python syntax pass.
Focused Java checks all passed, including jar replay (10,082 rows), missing-platform diagnostics and extraction cleanup. Full gate exposed the prerequisite test's fixed tool list; updated it to recognize jar from the existing JDK package, then restarted validation.
Added platform-alias edge cases and mutations that reject manual publication, an unprotected environment, short action pins and external workflows. All three Node packaging checks pass; the full offline gate is still running.
The prerequisite suite now passes all 129 checks. Added an offline execution test of the workflow's actual Central version-check code (200 skips, 404 allows, HTTP errors and wrong tags stop). Isolated jar class output to prevent stale test classes entering the jar.
All four packaging tests pass offline, including the Central HTTP mock cases. Added licenses to the gate jar and an assertion that no test class leaks into it; waiting for the first full gate's cached Rust builds before the final gate run.
The preliminary gate reached all Java jar tests successfully but its already-running shell saw a syntax error after the gate file was edited. bash -n passes on the final file; restarted the full gate with implementation files now frozen.
The final gate passed Java jar loading, 10,082-row replay, alias diagnostics, cleanup and jar-content checks, then stopped at Staticcheck's read-only default cache. Rerunning with XDG_CACHE_HOME under target/ resolves the sandbox cache location without a code change.
