Feature: Ada uncertainty overloads, second half
  This project has no pytest. The scenarios record the acceptance criteria; the Ada tests
  ada/tests/uncertain_tests.adb and the checker test tests/ada_uncertainty_checker.rs prove them.

  Scenario: All functions are covered
    Given the headers in capi/include/ and the packages in ada/
    When tools/check_ada_uncertainty.py runs without --half
    Then it exits 0, and each function in scope has an Ada form or an exception entry with a reason

  Scenario: New forms agree with the reference
    Given the reference rows for each form that this task adds
    When the Ada form calculates each row
    Then the value, the standard deviation and the gradient agree with the reference

  Scenario: The value has the same bits as the plain result
    Given the same inputs for a plain call and for its new Measured overload
    When the two calls run
    Then the two values have the same bits

  Scenario: Correlated, seam and near-limit cases
    Given one correlated case, one seam case and one near-limit case from the remaining functions
    When the Ada forms run
    Then the standard deviation and the note agree with the reference data

  Scenario: The unavailable output is kept
    Given an input for which the Rust core gives the unavailable output
    When the Ada form runs
    Then it gives the same unavailable output and the same note
