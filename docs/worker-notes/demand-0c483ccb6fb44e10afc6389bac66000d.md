# Worker notes: HX-PYPI-PUBLISH-ACTION-REAL-PIN

- Plan: repin pypa/gh-action-pypi-publish in .github/workflows/wheels.yml (line 137) to 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3.
- Add tools/check_action_pins.py (--self-test: bad pin, short sha, correct file) and call it from tools/gate.sh.
- Run actionlint on the workflow, then git grep for the old pin.
- The gate needs many toolchains; run the gate if available, otherwise run the new check and report.
