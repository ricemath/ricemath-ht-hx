# SVERIF follow-ups after independent confirmation

Reviewed base: 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613. Date: 2027-01-01.
The report records executable evidence from the confirmation after the lint
repair. No task plan or definition of done is amended.

F1 remains open, grade B:

| Statement | Remaining limit | Closure boundary |
|---|---|---|
| D1.8 | The supplied MIT export index includes mechanical geometry and standalone conversions outside the release API and absent from the individually named PLAN.md Later list. DBundle_min and calc_Cmin are concrete examples; the current source audit passes and preserves these gaps. | An owner-scoped task must reconcile the release scope and the upstream inventory. This recheck cannot add APIs or amend the plan. |
| D7.3 | The blanket C9 tolerance statement includes property perturbations and finite-NTU analytic remainders, which are not rounding multipliers. The source audit and small_ntu_limit test pass without changing any bound. | An owner-scoped task must define the distinction between oracle bounds and property bounds; this recheck cannot change the definition of done. |

F12 remains open, grade C (D1.12): direct TOML inspection confirms that the
version 0.1.2 manifest has no package.publish field. The original publish=false
clause is false. The Rust type/dependency test passes but explicitly excludes
the old publication guard; it does not close this finding. An owner-scoped task
must reconcile the historical statement with the intended release policy.
The num_core dependency is separately authorized by AGENTS.md.

None of these limits requires a prohibited source. F2 through F11 remain closed:
all their active regressions pass in the 82-test verification suite. The source
archive integrity regression also passes after the exception-message lint fix.
Ruff and the lint baseline checker pass without a new exception or policy change.
The lowest open grade remains C because F12 remains open at C and F1 at B.

Criterion 3 and D7.10 await the factory's full gate. The session prohibits running
that command; focused gate parts 25 and 26 pass, but no current GATE GREEN is
claimed. This pending validation is separate from the finding grades.
