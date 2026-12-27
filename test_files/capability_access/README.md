# Capability Access Manager test databases

Kept gzipped; the tests decompress them. `make_fixtures.py` writes all of them with Python's
`sqlite3` module (`python3 make_fixtures.py .`). SQLite picks new random salts for each `-wal`
file, so a new run gives other bytes with the same contents.

No public CapabilityAccessManager.db under a license that allows committing it was found, so
the databases were rebuilt from what a lab VM wrote.

## The lab VM's rows (`vm/`)

Windows 11 build 26300 on a lab VM, December 27, 2026. The table definitions (and
`user_version` 1538 and 257) are copied from the VM's databases. The VM has no camera or
microphone, so the location was used:

1. The location was off for the whole computer. A PowerShell script asked for it
   (`Windows.Devices.Geolocation.Geolocator`): no use was recorded, and
   `NonPackagedGlobalPromptHistory` got a row with `ShownTime` 0 (no prompt was shown).
2. The location was turned on. `Geolocator.GetGeopositionAsync()` in PowerShell, then a
   `GeoCoordinateWatcher` started and stopped 25 seconds later, then a small test program
   (`camprobe.exe`, file description "Juntei capability probe") for 8 seconds as the user and
   for 6 seconds as SYSTEM. Each use got one row when it stopped (a copy taken during a use had
   no row for it), with the start and stop times as FILETIMEs in UTC: they match the times the
   scripts logged to within 0.05 seconds. The SYSTEM use has `UserSid` 0.
3. Desktop programs were denied the location and the test program asked again: only its
   `FileIDs`, `ProgramIDs` and `BinaryNames` strings were written, no use and no prompt row.

The `FileID` strings are `0000` and the SHA-1 of the program file (checked with `sha1sum` for
powershell.exe and camprobe.exe). The usage rows have `FileID`, `ProgramID`, `AccessGUID`,
`Label` and `Context` 0. The privacy settings were read back from the registry: values 1, 2 and 3
of `SystemGlobal`, `UserGlobal`, `ClassicGlobal` and `App` are the `Allow`, `Deny` and `Prompt`
of the `Value` in `...\CapabilityAccessManager\ConsentStore\<capability>` (HKLM for
`SystemGlobal`; the user's hive for `UserGlobal`, its `NonPackaged` subkey for `ClassicGlobal`,
its `<package family name>` subkey for `App`).

`vm/CapabilityAccessManager.db` holds these rows, in the order and transactions the VM wrote
them, all in the `-wal` file as on the VM. Two `BinaryNames` rows from before the test are left
out. `vm/CapabilityConsentStorage.db` holds 14 settings of the same capabilities and apps; turning
the location on wrote the user's `UserGlobal` row (`Deny`), the test set it to `Allow`, and
restoring the settings deleted it: both versions are only in superseded `-wal` frames. The VM
user's SID is replaced with `S-1-5-21-1000000001-1000000002-1000000003-1000`.

## Synthetic databases (`synthetic/`)

Invented values in the same table definitions.

| Folder | What it holds |
| --- | --- |
| `synthetic/windows11/` | Every table and lookup table. Packaged uses (Camera with the webcam, Sound Recorder with the microphone for half a second), a desktop program's microphone and webcam uses with its `FileID`, `ProgramID`, `AccessGUID`, `Label` 2 and `Context` 1, a use with `AccessBlocked` 1 and only a stop time, a service's use as SYSTEM with its `ServiceName`, an identity row and both prompt tables. Two uses deleted before the last checkpoint (in free space of the database file only), and in the `-wal` file only: a second user's use, a use whose capability and app name are not in their lookup tables with its stop before its start, one deleted again, and one whose start time is text. A packaged use copied after a cache spill and before its transaction was rolled back (uncommitted frames). `CapabilityConsentStorage.db` has every consent table, a setting value 0 and no `-wal` file. |
| `synthetic/windows11-1537/` | The older table definitions (`user_version` 1537): no `Context` columns, no `BinaryName` column, no `PackagedGlobalPromptHistory` or `BinaryNames` table. |
| `synthetic/reused-ids/` | A microphone use is deleted, then another user and app use location with the same lookup numbers. Only the service name stays the same. |
| `synthetic/not-cam/` | Another program's SQLite database named `CapabilityAccessManager.db`. |

SHA-256 of the uncompressed files:

```
79eb47e002c38fcbf2c4120a8ed92d2b17559d48025927c1df43af33b1342240  vm/CapabilityAccessManager.db
d4ee1e034e5901885837e7b5ab60de479d44b2ef128d5840b652ed9189c335ea  vm/CapabilityAccessManager.db-wal
675478caa21a597f4076680a43e8d44eac82217efe4a6167d035aa1c694fd4ab  vm/CapabilityConsentStorage.db
0138d8f01798f0c821d810a51b9397efad4bec19980aa945dac57ea28ee6b644  vm/CapabilityConsentStorage.db-wal
48dcd3278846b3ef248698cf8b4b5f90bf22cad9148b77c36bec57ef2cde0874  synthetic/windows11/CapabilityAccessManager.db
de2cd67a3bb3fbb677981952d7ea04ce6aba3d0ec585ae2266ce6d6c4b90913b  synthetic/windows11/CapabilityAccessManager.db-wal
c9905d54895448555c6be486e0a739f01721e50dfb907e6a8ef4d7e468e7181a  synthetic/windows11/CapabilityConsentStorage.db
5b7d12236a0f4a68a79ef5cb42aa3a4f5e5cd5dcb89cb151a9d9363bab2f5a66  synthetic/windows11-1537/CapabilityAccessManager.db
b8397440d5382818d376c57dea7cc59a414320fd2c6d1472fc8808ea74857ebc  synthetic/not-cam/CapabilityAccessManager.db
7c7017dc2999e0fb70a708710b7a32e92d8fe1c97ddec3781272bb8ac67e9a2c  synthetic/reused-ids/CapabilityAccessManager.db
9781d44184faf691b3c40a3a2917f5315f05db7c3b1c3a1d380154fb4476b28c  synthetic/reused-ids/CapabilityAccessManager.db-wal
```

## Independent readings

Every value `tests/capability_access_cli.rs` checks was compared with these readings:

- A Python script written separately from Juntei's code: Python's `sqlite3` module (which
  applies the committed `-wal` frames itself) reads every table, joins the lookup tables, and
  converts the FILETIMEs, the `FileID` SHA-1 and the setting names itself. All 434 values of
  the 44 live records of these databases are equal, and so are all values of the VM's own
  copies (5 usage and prompt rows, 88 settings) and of the three live rows of dissect.target's
  test database (see below).
- The same script reads every committed state of each `-wal` file (the database file alone,
  then each commit): the deleted rows Juntei reports from `-wal` frames are in an earlier state
  and not in the last one, and the uncommitted row is in none. The two uses deleted before the
  last checkpoint are the ones `make_fixtures.py` deleted.
- dissect.target's `cam` plugin test (commit 46c4a45c3548df9e6fa87cedf027a55222af6c2d,
  `tests/plugins/os/windows/test_cam.py`) and its test database, used locally and not committed
  (AGPL-3.0): Juntei reads the same Edge microphone use (start, stop, `FileID`, `ProgramID`,
  `Label` 2), the Sound Recorder use and the identity row's `LastObservedTime`.
