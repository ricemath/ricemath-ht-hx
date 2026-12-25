Feature: The gate checks the Ada uncertainty forms
  Scenario: The gate step passes on full coverage
    Given the finished ada/ directory
    When the coverage step of the gate runs
    Then it exits 0 and prints no name

  Scenario: A removed form fails the check
    Given a temporary copy of ada/ with one uncertainty form taken out
    When the coverage check runs on the copy
    Then it exits with a code that is not 0 and prints the name of that function

  Scenario: The gate runs the coverage check
    Given tools/gate.sh
    When the test examines its steps
    Then the coverage check is a step without --half and a failure stops the gate before GATE GREEN
