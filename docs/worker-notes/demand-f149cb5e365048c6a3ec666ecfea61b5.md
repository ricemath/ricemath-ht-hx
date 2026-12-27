I will inspect the release workflow, gate, and existing package tests against the pinned base.
I will add licence staging and wheel archive verification only in scoped paths.
I will add a focused regression test for missing workflow calls and run relevant checks.
The requested wheel workflow change already exists in the incoming branch. I ran its regression test, workflow checker, checker self-test, and syntax checks successfully.
The broader gate failure is in the package-test fixture copy and unrelated to this row; no wheel artifact was available locally.
I will finish with the passing focused evidence and leave pre-existing gate code untouched.
