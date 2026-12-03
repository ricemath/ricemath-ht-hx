Refactor tools/oracle/mirror.py to clear its lint baseline while preserving numeric operations and results.
Read repository rules and lint configuration first; keep fixture data and public APIs unchanged.
Run focused lint and behavior checks, then the configured project gate.
Record progress and any limitations here throughout the task.
Confirmed all 126 Ruff findings; dependency supplies tested --refresh-source-hashes to preserve fixture bytes after source edits. Preserve every numeric expression; simplify only dispatcher/control structure and internal input packing.
Added numpy scalar/dtype annotations and function documentation, replaced the long dispatcher with direct/variant routes, and packed internal rating inputs. Strict Ruff now reports zero findings; removed all 16 mirror file/code baseline pairs. Rust baseline remains unchanged because this Python file had no Rust exceptions.
Differential replay against immutable base f9d5b47 passed: 3,915 forward fixture rows, 30 function/precision groups, identical numpy types and bytes. AST comparison preserved arithmetic subtrees in all 21 original helpers. Generator import smoke check cannot run because mpmath is absent; no package installation attempted. Refreshed source hash through the existing generator command; full gate running.
