Task: document MATLAB/Octave bindings and add a tested Octave package builder.
Read project rules and existing bindings before editing the seven task paths.
Start with documentation/package tests, then implement and run focused Octave tests.
Run the project gate; leave git writes to the launcher.
Added failing documentation and isolated-package tests; missing docs/builder fail as expected. Next: implement builder and example.
Implemented example and staging builder. Package tests use a child Octave with temporary config to avoid touching user package lists.
