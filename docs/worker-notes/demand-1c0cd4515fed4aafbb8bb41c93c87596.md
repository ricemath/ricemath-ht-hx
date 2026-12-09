Task HX-NPM-PUBLISH-JOB-SAFE: make npm.yml dry-run on workflow_dispatch and publish only on npm-v tag in environment npm.
Add tools/check_npm_workflow.py with --self-test; call it from tools/gate.sh.
Pin actions by sha; use npm 11.5.1; run actionlint.
Done: npm.yml split into build (dry run on dispatch) and publish (tag npm-v*, environment npm). Checker written, self-test passes. gate.sh calls it. Not run: actionlint (not installed), full gate (many tools missing here).
