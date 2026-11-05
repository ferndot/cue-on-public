Feature: Export playlists to Rekordbox XML
  Tracks are named by TrackID, which stays the same for a track in every export.
  In these scenarios "track N" is the track "Track N" of the library.

  Background:
    Given a library with 3 tracks

  Scenario: Export a playlist
    Given a playlist "Intro loops" with tracks 1 and 3
    When I export to "out.xml"
    Then out.xml has a playlist "Intro loops" with tracks 1 and 3 in that order

  Scenario: Import reads the playlist back
    Given a playlist "Intro loops" with tracks 3 and 1
    And I exported to "out.xml"
    When I import "out.xml" into a new library and export it to "again.xml"
    Then again.xml has a playlist "Intro loops" with tracks 3 and 1 in that order

  Scenario: Unknown track id
    Given a playlist "Intro loops" with tracks 1 and 3
    When I try to add track 9 to "Intro loops"
    Then the command fails with "no track with id 9"

  Scenario: Import reports a playlist that already exists
    Given a playlist "Intro loops" with tracks 1 and 3
    And I exported to "out.xml"
    When I run "cue-on import rekordbox-xml out.xml"
    Then the import report says it skipped the playlist "Intro loops"

  Scenario: Import reports a playlist entry whose track is missing
    Given a Rekordbox XML export "gaps.xml" whose playlist "Gaps" lists TrackID 99 that is not in the collection
    When I run "cue-on import rekordbox-xml gaps.xml"
    Then the import report says it dropped TrackID 99 from the playlist "Gaps"
