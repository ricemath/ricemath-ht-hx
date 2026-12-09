# Worker notes: HX-PYPI-PUBLISH-ACTION-REAL-PIN

- Plan: repin pypa/gh-action-pypi-publish in .github/workflows/wheels.yml (line 137) to 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3.
- Add tools/check_action_pins.py (--self-test: bad pin, short sha, correct file) and call it from tools/gate.sh.
- Run actionlint on the workflow, then git grep for the old pin.
- The gate needs many toolchains; run the gate if available, otherwise run the new check and report.
- Done: repin, check_action_pins.py with self-test passes, gate.sh call added, grep finds old pin only in the check.
- Not done: actionlint is not installed on this machine (not at the trillian path or PATH); full tools/gate.sh run was refused by a permission prompt, so GATE GREEN was not verified here.
