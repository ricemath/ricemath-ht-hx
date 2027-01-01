I will inspect the C binding and number-form index, then add generated forms and coverage.
I will preserve the plain ABI, fixtures, and exact integer checks.
I will run focused generator, C binding, and language compatibility checks; the full gate is reserved for the factory.
The existing ABI has 50 f32 forms; 47 indexed ratio forms are rounded, one is exact, and two are excluded by the index. Added a coverage test first; implementing concrete generated exports next.
