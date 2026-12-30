# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys

# Python before 3.13 has no such function and always has the lock.
IS_GIL_ENABLED = getattr(sys, "_is_gil_enabled", lambda: True)


def main() -> None:
    """Print a JSON list: the GIL state before the import, then after it."""
    before = IS_GIL_ENABLED()
    importlib.import_module("pyrmathhthx")
    print(json.dumps([before, IS_GIL_ENABLED()]))


if __name__ == "__main__":
    main()
