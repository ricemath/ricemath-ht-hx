Read PLAN.md and README.md; README has no factory progress markers.
I will insert the supplied block immediately after the first heading, preserving its text exactly.
Then I will inspect the README diff and run the project gate if its required tools are available.
Inserted the exact block after the title and confirmed one marker pair and the README-only diff.
The project gate passed through Rust, C, JavaScript, Python, shell and Rust tests; Go hit a disk quota error.
Next I am recording that gate limitation and checking the final changed paths and block text.
Final check: the requested README change is in place; the full gate stopped at Go build because the worker disk quota was exhausted.
