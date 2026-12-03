Refactor tools/oracle/mirror.py to clear its lint baseline while preserving numeric operations and results.
Read repository rules and lint configuration first; keep fixture data and public APIs unchanged.
Run focused lint and behavior checks, then the configured project gate.
Record progress and any limitations here throughout the task.
Confirmed all 126 Ruff findings; dependency supplies tested --refresh-source-hashes to preserve fixture bytes after source edits. Preserve every numeric expression; simplify only dispatcher/control structure and internal input packing.
