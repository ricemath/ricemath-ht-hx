# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel under `pyrmhthx/_lib/`."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-ht-hx-capi"


def _library_name() -> str:
    if sys.platform == "darwin":
        return "libricemath_ht_hx_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_ht_hx_capi.dll"
    return "libricemath_ht_hx_capi.so"


def _release_dir() -> Path:
    triple = os.environ.get("CARGO_BUILD_TARGET")
    if triple:
        return ROOT / "target" / triple / "release"
    return ROOT / "target" / "release"


class BuildPyWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of `pyrmhthx/_lib/`."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        command = ["cargo", "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603 - a fixed cargo command
        source = _release_dir() / _library_name()
        if not source.is_file():
            msg = f"cargo did not make {source}"
            raise FileNotFoundError(msg)
        target = Path(self.build_lib) / "pyrmhthx" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target / _library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
