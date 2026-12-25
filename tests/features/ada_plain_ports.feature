Feature: Plain Ada functions for the C functions that had none
  This project has no pytest. The scenarios record the acceptance criteria; the Rust test
  tests/ada_plain_ports.rs and the Ada test ada/tests/plain_ports_tests.adb prove them.

  Scenario: Each function has a plain Ada function
    Given the C header in capi/include/ and ada/
    When tools/check_ada_uncertainty.py --plain lists each C function with an uncertainty form and no plain Ada function
    Then the list is empty

  Scenario: The plain ports agree with C
    Given the generated rows tests/data/shell_f_h.tsv and tests/data/shell_j_x.tsv
    When the Ada functions run on the rows
    Then each value is inside the row bound that the Rust and C functions also meet

  Scenario: The plain ports report the C errors
    Given an input that the C function rejects
    When the new Ada function runs with that input
    Then it reports the same error kind and input name as the C function

  Scenario: Existing plain calls do not change
    Given the plain Ada functions that existed at the base head
    When the test compares their declarations
    Then each declaration is still in the specification
