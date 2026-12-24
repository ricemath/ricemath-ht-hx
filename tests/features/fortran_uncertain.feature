Feature: Fortran uncertain overloads
  This project has no pytest. The scenarios record the acceptance criteria; the Rust test
  tests/fortran_uncertain.rs and the Fortran programs under fortran/test/ prove them.

  Scenario: old programs unchanged
    Given the Fortran example programs from before this change
    When they are compiled with the module ricemath_hx
    Then they compile without a change and give the same output

  Scenario: same names choose by argument type
    Given an in-scope procedure name
    When it is called with plain arguments or with measured arguments
    Then the plain procedure or the uncertain procedure is chosen, and the value bits are equal

  Scenario: reference table
    Given tests/data/uncertain_reference.tsv
    When each Fortran uncertain call runs with and without the correlation matrix
    Then value bits and gradient agree with the table

  Scenario: near limit and errors
    Given an input whose nominal plus or minus 2 std_dev leaves its range
    When the call runs
    Then the full result and a note that names the input are returned
    And a negative, infinite or NaN std_dev gives an error that names std_dev

  Scenario: seams
    Given a seam within 2 std_dev
    When the call runs
    Then the C library gives std_dev = u + s with the near_limit note, or the output is unavailable with the reason
