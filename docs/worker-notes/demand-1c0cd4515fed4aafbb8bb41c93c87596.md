# Worker notes: HX-NPM-PUBLISH-JOB-SAFE (fix pass)

- The workflow .github/workflows/npm.yml already has the dry-run and tag-only publish split.
- Post-check findings: C901 complexity in check_npm_workflow.py problems(), 208 lines over the 150 budget, stray root file gate-run.log.
- Plan: split problems() into small helpers, shorten the self-test fixture, move gate-run.log out of the root into target/ (ignored build output).
- Then run the self-test, the real check, actionlint, and tools/gate.sh.
- Split problems(), 148 lines; self-test and real check pass; ruff clean. actionlint needs approval in this sandbox. Running gate.
