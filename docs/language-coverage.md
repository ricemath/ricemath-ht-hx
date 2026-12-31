# Language coverage

Each language folder of this library should have the same functions as the C header. A function that
a language does not have is in one of two places. It is in the table below with a reason that you can
read, or it is in `tools/language_gaps.txt`, the list of functions that are not written yet. That list
only becomes shorter. The tool `tools/check_language_functions.py` checks both, and the gate runs it.

| language | function | reason |
| -------- | -------- | ------ |
