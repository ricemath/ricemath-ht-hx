I will inspect the four scoped lint exceptions and the declared gate.
I will remove exceptions with behavior-preserving fixes and lower their baseline counts.
I will check focused solver and fixture-helper coverage, then run the project gate.
Public signatures, arithmetic order, and generated fixtures will stay unchanged.
Removed the scoped attributes to expose clippy findings; downward growth can be selected explicitly without changing bracket arithmetic.
Clippy exposed helper parsing, indexing, and stderr sites in the example build; the first solver rewrite also triggered if_not_else, now corrected with Down first.
All four exceptions are removed and both baseline entries are gone. Default-feature workspace clippy passed; focused solver/replay tests and malformed-field regression checks are running.
