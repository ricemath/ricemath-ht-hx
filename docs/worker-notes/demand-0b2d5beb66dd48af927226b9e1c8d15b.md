Plan: inspect excel/ and excel-xll/ structure, add _U functions for in-scope functions Excel already has, docs, tests.
Plan: generator in excel/tools/addin.mjs emits excel/src/functions_u.ts over wasm uncertain API; XLL via rm_hx_*_propagate; tests vs uncertain_reference.tsv; docs.
Excel add-in _U functions + test pass (excel/tests/uncertain.test.ts). Next: tsc/eslint/prettier, XLL, docs.
