Feature: Saved loops
  Slots are 0-based (loop slot A is 0), so "slot 1" reads as slot 0 here.

  Scenario: Place a loop
    Given a strategy rule "loop 8 bars from first downbeat, slot 0"
    When I apply it to an analyzed 120 BPM track with first downbeat 0.5 s
    Then the track has a loop from 0.5 s to 16.5 s in loop slot 0

  Scenario: Export loop
    Given a strategy rule "loop 8 bars from first downbeat, slot 0"
    And I applied it to an analyzed 120 BPM track with first downbeat 0.5 s
    When I export to "out.xml"
    Then a POSITION_MARK with Type 4 has Start 0.500 and End 16.500 in Num 0

  Scenario: Import loop
    Given a Rekordbox XML export with a Type 4 mark from 0.5 s to 16.5 s in Num 0
    When I run "cue-on import rekordbox-xml loop.xml"
    Then the track has a loop from 0.5 s to 16.5 s in loop slot 0
