Feature: Export cues to Rekordbox XML

  Scenario: Export
    Given a library with 2 tracks and 8 hot cues
    When I run "cue-on export rekordbox-xml out.xml"
    Then out.xml validates against the Rekordbox XML fixtures
    And contains 8 POSITION_MARK entries with Num 0-3 per track

  Scenario: Lossless round trip
    Given a Rekordbox XML export "collection.xml" with 3 tracks and 5 hot cues
    And "collection.xml" was imported and no strategy applied
    When I export to "out.xml"
    Then every cue in out.xml matches collection.xml within 1 ms

  Scenario: Refuse while running
    Given a library with 2 tracks and 8 hot cues
    And out.xml exists from a previous export
    And a process named like Rekordbox is running
    When I run "cue-on export rekordbox-xml out.xml"
    Then the command fails with "Close Rekordbox before exporting"
    And out.xml is not modified

  Scenario: Backup and undo
    Given a library with 2 tracks and 8 hot cues
    And out.xml exists from a previous export
    When I export again and then run "cue-on undo"
    Then out.xml is byte-identical to the previous export
    And a timestamped backup of it exists in the backup folder
