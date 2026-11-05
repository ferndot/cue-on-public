Feature: Preview and apply a built-in strategy

  Scenario: Dry run
    Given 2 analyzed tracks without cues
    When I run "cue-on apply phrases-16 --all --dry-run"
    Then the report lists the cues to add for each track
    And no events are recorded

  Scenario: Apply
    Given 2 analyzed tracks without cues
    When I run "cue-on apply phrases-16 --all"
    Then each track has hot cues at bar 1, 17, 33 and 49 after the first downbeat
    And the history shows one "StrategyApplied" entry naming "phrases-16" and its version

  Scenario: Keep existing cues
    Given a track with a user hot cue in slot A
    When I apply "phrases-16" with the default policy
    Then slot A is unchanged
    And the report lists slot A as "kept"
