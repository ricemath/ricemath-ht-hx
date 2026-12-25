Feature: Measured forms for the other C functions
  This project has no pytest. The scenarios record the acceptance criteria; the Rust test
  tests/ada_uncertainty_forms.rs and the Ada test ada/tests/measured_forms_tests.adb prove them.

  Scenario: The checker is clean
    Given ada/ after this row
    When tools/check_ada_uncertainty.py runs without --half
    Then it exits 0 and prints no name

  Scenario: The new forms agree with the reference data
    Given tests/data/uncertain_reference.tsv
    When the Ada test calls each new Measured form with the reference inputs
    Then the gradient agrees with the reference row at relative tolerance 1e-8

  Scenario: Correlated, seam and near-limit cases
    Given the correlated, seam and near-limit rows the library has
    When the Ada test calls the new Measured forms
    Then each result agrees with the reference row

  Scenario: A form with more than four inputs
    Given ua_from_temperatures with a Measured value for each input
    When its Measured form runs
    Then it accepts all five inputs and the gradient has five entries

  Scenario: Forms with more than one output
    Given a function with more than one output
    When its Measured form runs
    Then each output is a Measured value

  Scenario: The plain calls do not change
    Given the plain Ada functions
    When the declarations are read
    Then the signatures are those of the base head
