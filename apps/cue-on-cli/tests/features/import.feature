Feature: Import my Rekordbox collection

  Scenario: Import tracks and cues
    Given a Rekordbox XML export "collection.xml" with 3 tracks and 5 hot cues
    When I run "cue-on import rekordbox-xml collection.xml"
    Then the library lists 3 tracks
    And the track "Track A" shows its 2 existing hot cues at their original positions

  Scenario: Unreadable XML
    Given a file "broken.xml" that is not valid Rekordbox XML
    When I run "cue-on import rekordbox-xml broken.xml"
    Then the command fails with a message naming the line of the first error
    And the library is unchanged
