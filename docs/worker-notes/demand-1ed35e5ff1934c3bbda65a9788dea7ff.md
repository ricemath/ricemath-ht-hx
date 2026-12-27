Plan: add tools/third_party_notices.py (task text), run --write, add gate step --check, fix libm licence in NOTICE, copy NOTICE+licence files into python/ for wheel, check npm/C archive NOTICE.
First fix the red gate: check_lints ruff-baseline pairs differ.
- 05:35 fixed E501 in check_notice_copies; notices --check rc=0; copies/pins already present
- 05:35 lint ok, ruff ok, CHANGELOG entry added; committing
