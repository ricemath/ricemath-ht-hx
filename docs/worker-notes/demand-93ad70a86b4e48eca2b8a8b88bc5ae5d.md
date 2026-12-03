Implement the WebAssembly documentation row within its named paths.
Read the plan, wrapper API, and existing gate example checks before editing.
Add a small Node example, capture its module-generated output, and compare it in the gate.
Verify a deliberate documentation mismatch fails, restore it, and run the project gate.
Read the wrapper and C example check; Node 22 and the wasm target are available. Added the output-comparison step first and am checking its initial failure before adding the example.
