# Install pyrmathhthx

## Install from PyPI

Run this command:

```sh
pip install pyrmathhthx
```

The package needs Python 3.11 or later.
It has no runtime dependency.
Each wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathhthx
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathhthx
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathhthx as hx

eps = hx.counterflow_effectiveness(2.0, 0.5)
print(f"effectiveness: {eps:.6f}")
```

It prints this line:

```text
effectiveness: 0.774600
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin`.
3. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --offline --locked --compatibility linux --out ../target/wheels
   ```

4. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathhthx-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The build makes the compiled pyo3 module `pyrmathhthx._native_pyo3`.
The wheel does not hold a C library.

## Use your own C library

The package has a ctypes layer.
It uses this layer only when it cannot import the compiled module.
For example, you can use the `python/` folder of the repository without a build.
The ctypes layer needs the C library of the repository.

Build the C library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-ht-hx-capi
```

The package looks for the library in this order:

1. The file that the environment variable `RICEMATH_HT_HX_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_HT_HX_LIB` is set, the package tries only that file.
The file is `libricemath_ht_hx_capi.so` on Linux and `libricemath_ht_hx_capi.dylib` on macOS.
On Windows the file is `ricemath_ht_hx_capi.dll`.
Set the variable to the path of a library that you built:

```sh
PYTHONPATH=python RICEMATH_HT_HX_LIB=target/release/libricemath_ht_hx_capi.so python3 -c "import pyrmathhthx"
```

## Error when no library is found

The ctypes layer raises `LibraryNotFoundError` when it finds no C library.
The `import pyrmathhthx` statement raises it in that case.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_HT_HX_LIB` and the two other places.
It has this form:

```text
C library not found: RICEMATH_HT_HX_LIB=None, or <path of _lib/ file>, or <path of target/release/ file>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathhthx
```
