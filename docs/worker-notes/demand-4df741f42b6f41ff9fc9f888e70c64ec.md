I will inspect the named package pages and existing page checks.
I will replace release-state wording with stable install commands and source-build fallback steps.
I will add a focused check only if an existing gate check does not cover the required wording.
I will run focused page checks and relevant tests; whole gate is out of scope for this session.
The page checker already rejected registry absence phrases; its regression cases now cover all six registry names.
Install-order checks cover C#, VB, Java, npm, Python and Perl pages; release-note absence claims were removed.
Focused page checks and Java packaging tests passed; lint exposed one overlong self-test, now split into a helper.
Final focused checks passed: page self-test and audit, Java packaging tests, lint standard, Ruff and diff whitespace check.
I did not run tools/gate.sh because task instructions prohibit the full gate; factory gate remains final verification.
