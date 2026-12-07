# Worker notes: HX-PYTHON-PYO3-PYRMHTHX-1

Plan: create python/pyo3 (cdylib, own Cargo.lock, pyo3 pinned, abi3-py311 + extension-module),
exclude it from the root workspace, add exception classes that mirror python/pyrmhthx/_errors.py,
map the Rust error to the class that the ctypes layer raises for the same C status, add a gate step.
First check: is pyo3 in the offline cargo registry (the gate is offline)?
