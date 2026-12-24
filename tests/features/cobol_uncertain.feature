Feature: COBOL uncertain entries
  This project has no pytest. The scenarios record the acceptance criteria; the Rust test
  tests/cobol_uncertain.rs and the COBOL programs under cobol/ prove them.

  Scenario: old programs unchanged
    Given the COBOL example programs from before this change
    When they are compiled and run
    Then they compile without a change and give the same output

  Scenario: entries call the propagate functions
    Given each in-scope function
    When its -U copybook entry is used
    Then it calls the C function with the ending _propagate and the value has the bits of the plain result

  Scenario: reference table
    Given tests/data/uncertain_reference.tsv
    When the uncertain calls run in COBOL
    Then value and gradient agree with the table (Ada and Fortran have their own tests)

  Scenario: near limit and errors
    Given an input whose nominal plus or minus 2 std_dev leaves its range
    When the -U call runs
    Then the full result, the success status and a note that names the input are returned
    And a nominal value outside the range gives an error, and a negative, infinite or NaN std_dev gives an error that names std_dev

  Scenario: seams
    Given a seam within 2 std_dev
    When the call runs
    Then the C library gives std_dev = u + s with the near_limit note, or the output is unavailable with the reason in the note
