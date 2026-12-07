# Worker notes: HX-PYTHON-PYO3-PYRMHTHX-1 (post-check fix attempt)

Fix the post-check findings in python/tests/test_pyo3_errors.py:
- ruff I001 import order; pyright Optional spec/loader; vulture unused attributes code/field.
Plan: sort imports with ruff, guard spec/loader with an assert, build ErrorDetail with keyword args.
Then run ruff, pyright, vulture on the file and tools/gate.sh.
- Done: import order fixed (ruff check clean), spec/loader asserts added, ErrorDetail built with keyword args.
- pytest on the file: 30 skipped (RICEMATH_HT_HX_PYO3 not set here). vulture, pyright and tools/gate.sh need approval in this session; not run.
- Last line: committing the fix.
