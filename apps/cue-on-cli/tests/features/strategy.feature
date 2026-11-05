Feature: List the built-in strategies

  Scenario: Strategy list
    When I run "cue-on strategy list"
    Then it shows 6 strategies with their versions
