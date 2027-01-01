# SVERIF follow-ups after the final independent recheck

Reviewed base: 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613. Date: 2027-01-01.
The report records commands and results from this recheck. Historical repair
packets have been replaced here by the remaining open work; this does not amend
any task plan or definition of done.

F1 remains open, grade B, for two statement limits:

| Statement | Open outcome | Closure boundary |
|---|---|---|
| D1.8 | The supplied MIT export index includes mechanical geometry and standalone conversions absent from the release API and not individually named in the PLAN.md Later list. The source audit explicitly records these scope gaps. | An owner-scoped task must reconcile the coverage statement with the intended release scope, or authorize the missing APIs. Classification alone does not close the original claim. |
| D7.3 | The blanket comparison of every test tolerance with a C9 oracle multiplier does not apply to finite-NTU asymptotic remainders and property input perturbations. | An owner-scoped task must define the intended distinction between oracle rounding bounds and analytic property bounds, then check each applicable tolerance. Preserve existing oracle bounds. |

F12 remains open, grade C (D1.12): the historical publish=false clause is
absent from the current release 0.1.2 manifest. A direct TOML inspection confirms
that package.publish is absent; the passing Rust test explicitly excludes the
old publication guard. An owner-scoped task must reconcile the historical
statement and the intended current release policy. This recheck does not infer
whether an earlier owner authorized removal, and does not restore the field.
The dependency on num_core is separately authorized by AGENTS.md and is not a
finding. The lowest grade is C because F12 remains open.

None of these limits requires a prohibited source. No library repair or change to the
definition of done is authorized by this recheck. F2 through F11 have existing
active regression tests; their current executable results are in the report.

The full gate (criterion 3 and statement D7.10) must run in factory merge tests.
The session expressly forbids running it here; no current GATE GREEN is claimed.
This pending validation does not close or lower the grade of F1.

The source archive post-check preserves the supplied upstream bytes as
`docs/sources/sverif/ht-hx.py.txt`. Its digest is checked before parsing; the
archive is never imported. The archive change adds no open numerical finding
and does not change the C grade or the F1/F12 closure boundaries.
