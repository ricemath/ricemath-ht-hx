Plan: continue the row after the owner answer. Remove /docs/guide/** from include and EXTRA (documents),
add "!/tests/<file>.rs" entries for repo-checking tests (doc_examples, fn_docs, lint_standard, sverif, ...),
rerun step 7 proof (cargo package + cargo test in a copy outside the repo), update checklist, remove NEEDS_OWNER.json, run gate.
- include: 4 repo-check tests left out, docs/guide removed, EXTRA empty; gate step: 68 files 322639 bytes; direct cargo needs approval here, so step 7 cannot be rerun by me; gate running
