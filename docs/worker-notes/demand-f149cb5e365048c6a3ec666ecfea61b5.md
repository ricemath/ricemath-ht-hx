I will inspect the repository plan, current branch contents, workflow build steps, existing wheel checks, and focused test conventions.
I will add licence staging and archive verification only within the task scope, then add a test that rejects altered workflow text.
I will run focused checks only because the full gate exceeds the session time budget.
Existing wheel workflow validator and Rust licence regression tests found; added staging/check scripts and wired the workflow and gate.
