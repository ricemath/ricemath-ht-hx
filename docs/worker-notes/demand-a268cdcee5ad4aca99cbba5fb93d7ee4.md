Plan: read python/ layout and capi _propagate ABI; add uncertain fallback in python wrapper; Rust tests (no pytest in project).
Done: _uncertain.py, hook in _functions, stub overloads, tests/python_uncertain/check.py + tests/python_uncertain.rs, docs. Next: pytest python/tests, gate.
- 2026-12-24T04:56:14Z launcher: no commit for 61 s; 377 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-a268cdcee5ad4aca99cbba5fb93d7ee4.md, python/pyrmathhthx/__init__.py, python/pyrmathhthx/__init__.pyi, python/pyrmathhthx/_functions.py, python/pyrmathhthx/_uncertain.py, python/tests/test_pyo3_functions.py, python/tests/test_readme.py, tests/python_uncertain.rs, tests/python_uncertain/check.py.
Lint clean, pytest python/tests green with env; running gate.
