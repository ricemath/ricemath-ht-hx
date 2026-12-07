# Worker notes: HX-PYTHON-PYO3-PYRMHTHX-1 (post-check fix attempt)

Fix the post-check findings in python/tests/test_pyo3_errors.py:
- ruff I001 import order; pyright Optional spec/loader; vulture unused attributes code/field.
Plan: sort imports with ruff, guard spec/loader with an assert, build ErrorDetail with keyword args.
Then run ruff, pyright, vulture on the file and tools/gate.sh.
