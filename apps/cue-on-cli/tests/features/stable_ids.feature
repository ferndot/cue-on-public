Feature: TrackIDs are stable
  A track's TrackID depends only on its file path, so adding tracks or importing
  from another source never changes it.

  Scenario: Scanning an extra track keeps existing TrackIDs
    Given a folder with 2 MP3 files and 1 FLAC file and 1 text file
    And the folder was already scanned
    And I noted the library listing
    When a track that sorts before all others is added and the folder is scanned again
    Then every noted track keeps its TrackID

  Scenario: The same track has the same TrackID from a scan and from XML
    Given a folder with 2 MP3 files and 1 FLAC file and 1 text file
    And the folder was already scanned
    When I import the folder's tracks from Rekordbox XML into a new library
    Then both libraries show the same TrackID for every track
