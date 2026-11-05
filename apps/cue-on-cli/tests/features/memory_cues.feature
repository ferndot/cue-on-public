Feature: Hot cues and memory cues

  Scenario: Strategy with both kinds
    Given an analyzed track
    When I run "cue-on apply mix-points --all"
    Then the track has 1 hot cue in slot A and 1 memory cue without slot

  Scenario: Applying twice does not duplicate the memory cue
    Given an analyzed track
    When I run "cue-on apply mix-points --all"
    And I run "cue-on apply mix-points --all"
    Then the track has 1 hot cue in slot A and 1 memory cue without slot

  Scenario: Export both kinds
    Given an analyzed track
    And "mix-points" was applied
    When I run "cue-on export rekordbox-xml out.xml"
    Then the hot cue is a POSITION_MARK with Num 0 and the memory cue has Num -1
