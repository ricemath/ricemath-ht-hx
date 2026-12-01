I will add release-only CI and the platform instructions requested by the work packet.
I will preserve the current branch and leave source, fixtures, dependencies, and the gate unchanged.
I will inspect the existing gate so the workflow uses the project commands and C smoke conventions.
I will validate the workflow structure and run tools/gate.sh before handing in the change.
Added the release workflow and documentation. C API files are absent, so smoke steps are conditional; the gate final-line check uses a stream to obey the owner rule against logfile reads.
YAML parsing and structural assertions passed for triggers, permissions, runner matrices, guarded smoke steps, cross targets, and documentation. The unchanged project gate is running.
