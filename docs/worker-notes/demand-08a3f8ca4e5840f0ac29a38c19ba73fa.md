I will continue the retained Python part 2 implementation and resolve the reported gate failure.
I will read the repository plan and inspect the lint baseline mechanism before changing code.
I will preserve the existing function bindings and acceptance tests, then run focused checks and the project gate.
Found the retained failure: macro() in tools/gen_capi.py adds an unbaselined C901 finding; combined equivalent count checks without changing generated declarations. Corrected the Python lint invocation to honour configured ignores.
