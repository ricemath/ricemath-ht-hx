I will inspect the repository plan and the named lint regression before changing behavior.
I will reproduce the source-hash refresh failure and identify its cause.
I will add targeted regression coverage and make the smallest authorized fix.
I will run focused tests and tools/gate.sh, preserving numerical fixture outputs.
The focused test passes on checked-in fixtures; dense fixture overlays retain the original manifest, causing the temporary source-refresh command to reject mismatched fixture hashes. I will cover this setup and normalize only the temporary manifest.
