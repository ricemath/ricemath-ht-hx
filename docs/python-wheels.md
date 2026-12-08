# pyrmathhthx wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each line below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | x86_64 | `ubuntu-24.04` | `musllinux_1_2_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the manylinux wheels.
It sets `manylinux: musllinux_1_2` for the musllinux wheels.
The workflow sets no minimum macOS version.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

Here is the list of a wheel that the gate command built:

- The compiled pyo3 module `pyrmathhthx/_native_pyo3.abi3.so`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub file `__init__.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` in the `.dist-info` folder.
- A software bill of materials in the `.dist-info/sboms` folder.

The wheel does not hold a C library.
`import pyrmathhthx` uses the compiled module.
It uses the ctypes layer only when it cannot import the compiled module.
The ctypes layer then needs a C library that you built.
To see which one is in use, see [python-notes.md](python-notes.md).

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the wheel with maturin.
Before the build, a step makes the Rust results with the `fixture_results` example.
Then the job installs the wheel in a fresh virtual environment.
It checks that `pyrmathhthx._backend` is the compiled module.
It runs `python/tests/test_replay.py` with the installed wheel.
The musllinux jobs do this inside a `python:3.12-alpine` container.
The workflow keeps the wheels as workflow artifacts.
The workflow has no step that uploads to PyPI, and it uses no secret.
