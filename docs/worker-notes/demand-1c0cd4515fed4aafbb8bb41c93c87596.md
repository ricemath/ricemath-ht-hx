Task HX-NPM-PUBLISH-JOB-SAFE: make npm.yml dry-run on workflow_dispatch and publish only on npm-v tag in environment npm.
Add tools/check_npm_workflow.py with --self-test; call it from tools/gate.sh.
Pin actions by sha; use npm 11.5.1; run actionlint.
