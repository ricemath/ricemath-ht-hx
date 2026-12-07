Plan: continue the row after the owner answer. Remove /docs/guide/** from include and EXTRA (documents),
add "!/tests/<file>.rs" entries for repo-checking tests (doc_examples, fn_docs, lint_standard, sverif, ...),
rerun step 7 proof (cargo package + cargo test in a copy outside the repo), update checklist, remove NEEDS_OWNER.json, run gate.
