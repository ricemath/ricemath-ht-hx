# pyrmathhthx

Heat exchanger calculations (effectiveness-NTU, LMTD correction factor, heat duty and
outlet temperatures) for Python. The package calls the C library of the Rust crate
`ricemath-ht-hx` through standard-library `ctypes`; the platform wheel holds that library.

```sh
pip install pyrmathhthx
```

```python
import pyrmathhthx as hx

eps = hx.counterflow_effectiveness(2.0, 0.5)
```

Licence: MIT OR Apache-2.0.
