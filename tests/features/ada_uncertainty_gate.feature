Feature: Ada uncertainty coverage in the gate
  This project has no pytest. The Rust test tests/ada_uncertainty_gate.rs proves each scenario.

  Scenario: The gate step passes on full coverage
    Given the finished ada/ directory
    When the coverage step of the gate runs
    Then it exits 0, and each function with an uncertainty form has an Ada form or an exception entry with a reason

  Scenario: A removed form fails the check
    Given a temporary copy of ada/ with one uncertainty form removed
    When the coverage check runs on the copy
    Then it exits with a code that is not 0 and prints the name of the removed function

  Scenario: The gate runs the coverage check
    Given tools/gate.sh
    When the test examines its steps
    Then the coverage check is a step without --half, and a failure of that step stops the gate before GATE GREEN
