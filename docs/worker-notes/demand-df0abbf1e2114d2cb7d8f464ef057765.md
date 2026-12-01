Implement HX-CROSSFLOW-UNMIXED-INVERSE within its three-file row scope.
Read the plan, provenance, stub contract, and existing solver/test conventions first.
Add replay and property tests and establish failure before implementing the inverse.
Use the specified closed form and private monotone solver, then run the project gate.
Added replay and property tests; focused test failed on the missing inverse import as expected. Implementing the documented solver and boundary checks next.
Initial implementation exposed forward rounding above 1 at NTU 1e6: effectiveness 1 incorrectly returned finite roots for cr 0.25, 0.5, and 0.9 in both types. Added the required mathematical endpoint rejection; all five focused tests now pass, including both fixture replays. Next run the gate.
Completed: tools/gate.sh exited 0 with GATE GREEN; fixture integrity, spec, formatting, clippy, standard/no_std host suites, and docs passed. Embedded target check skipped because target is absent. Protected files unchanged; spec changed only to implemented. No git writes, push, or publish performed.
