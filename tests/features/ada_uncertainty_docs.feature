Feature: The Ada user page shows the uncertainty functions
  Scenario: The page names each function
    Given docs/ada.md
    When the test compares it with the functions that the checker finds
    Then the page names each function with an Ada uncertainty form

  Scenario: The examples run
    Given the plain example and the uncertainty example in docs/ada.md
    When the test compiles and runs them
    Then each gives the result that the page shows

  Scenario: The generated pages are current
    Given the committed files in docs/pages/
    When the page check runs again
    Then the files do not change
