Feature: Scan music folders

  Scenario: Scan a folder
    Given a folder with 2 MP3 files and 1 FLAC file and 1 text file
    When I run "cue-on scan" on the folder
    Then the library lists 3 tracks with title, artist and duration from their tags
    And the scan report lists 1 skipped non-audio file

  Scenario: Rescan is idempotent
    Given a folder with 2 MP3 files and 1 FLAC file and 1 text file
    And the folder was already scanned
    When I run "cue-on scan" on the folder
    Then the library lists 3 tracks with title, artist and duration from their tags
