Feature: Factory progress block in README
  This project has no pytest. The scenario below records the acceptance
  criteria; the README block itself is checked by reading README.md.

  Scenario: README refresh uses ordinary project tasks
    Given README.md with one pair of factory-progress markers
    When the task is authored and reviewed through the ordinary project lane
    Then only the progress block between the markers in README.md changes
    And no direct development-branch push occurs
    And tests run under one minute, no whole-board or logfile reads occur, and the Petri net is unchanged
