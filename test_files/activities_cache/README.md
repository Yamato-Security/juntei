# Windows Timeline (ActivitiesCache.db) test databases

Kept gzipped; the tests decompress them. The museum files are unmodified and carry their license
beside them.

## Public databases

From [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s
`Windows/WindowsTimeline/` (commit b26e860e0168a47870da9ce8e7681b87691c7ab7), MIT
(`museum/LICENSE`). Each folder holds the database, its `-wal` file and its `-shm` file as the
museum has them.

| Folder | Source | Windows | What `parse-sqlite activities-cache` reads |
| --- | --- | --- | --- |
| `museum/Win10-APTSimulatorVM/` | `Win10/APTSimulatorVM/` | Windows 10 (schema version 29) | 40 activities (20 AppInUse, 17 Open, 2 Settings, 1 CopyPaste), 111 package rows, no pending operations. The `-wal` file is empty: everything is in the database file. |
| `museum/Win10-RathbunVM/` | `Win10/RathbunVM/` | Windows 10 (schema version 28) | 14 activities (5 Open, 4 AppInUse, 4 CopyPaste, 1 Settings), 44 package rows. The `-wal` file has 194 frames in 57 commits; without it the database file holds 1 activity and 2 package rows. |
| `museum/Win11-RathbunVM/` | `Win11/RathbunVM/` | Windows 11 (schema version 29) | 30 activities (11 CopyPaste, 9 AppInUse, 6 Open, 4 Settings), 80 package rows. The database file is one empty 4 KiB page: every table is in the `-wal` file (541 frames in 146 commits). |

The museum's `Win10/BelkasoftCTF_InsiderThreat/` sample is not used.

SHA-256 of the uncompressed files:

```
8599f6b7a7677bd0c31b2c9828da3543728dec16afe09f5da772ffcc0dffea06  museum/Win10-APTSimulatorVM/ActivitiesCache.db
fd4c9fda9cd3f9ae7c962b0ddf37232294d55580e1aa165aa06129b8549389eb  museum/Win10-APTSimulatorVM/ActivitiesCache.db-shm
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  museum/Win10-APTSimulatorVM/ActivitiesCache.db-wal
095adb27b7e55691396f2ec894e9d7de2f7a6593600f7eb7b6f1f0ff2d434891  museum/Win10-RathbunVM/ActivitiesCache.db
f8b191d7dd0bb9ff7c21d4191a5426cebc836471de3d3d01bdbbc90d3edc7353  museum/Win10-RathbunVM/ActivitiesCache.db-shm
8eea3663c5b886dfd7adb8b3df0c2b4078b2b474588d26537399f674d3ca3e9a  museum/Win10-RathbunVM/ActivitiesCache.db-wal
b82d1534443cd79c7b4898e2601384d510b4e89716063530855d71a363219471  museum/Win11-RathbunVM/ActivitiesCache.db
62125e518e08632b6004c03e8b951ec7c8e93624c3134cba30a4755e940a9585  museum/Win11-RathbunVM/ActivitiesCache.db-shm
4a724f9870e4f20cc2e28603dfe16cc78fc05428948606b711e3cc1b0550db0e  museum/Win11-RathbunVM/ActivitiesCache.db-wal
```

## Synthetic databases

`make_synthetic.py` writes them with Python's `sqlite3` module from invented values
(`python3 make_synthetic.py synthetic`). The table definitions are the ones the museum databases
have, and Windows 10 1803's older ones. SQLite picks new random salts for each `-wal` file, so a
new run gives other bytes with the same contents.

| Folder | What it holds |
| --- | --- |
| `synthetic/windows10/` | The current schema plus an invented `FutureColumn`. Five live activities: a document opened in Word with its content URI, Word in use for 42 seconds, clipboard text synchronized from another device (`CreatedInCloud` set), a copy, and an activity of an unknown type with a payload that is not valid JSON and an expiration time of -5. Two pending operations (an upload of the Word activity and the deletion of a deleted activity). The deleted activity and its package rows, and an operation removed after its upload, are only in free space and in older page versions. The deletions and the operations are in the `-wal` file only: without it the database reads 6 live activities. |
| `synthetic/windows10-1803/` | The Windows 10 1803 schema (no `UserActionState`, `IsRead`, `GroupItems`, `LocalExpirationTime` or `DdsDeviceId`; `Attachments` in `ActivityOperation`; the old `ActivityAssetCache` table): one activity and one operation. |
| `synthetic/rollback/` | A committed clipboard activity and queued operation. A second activity, operation and package were copied after a cache spill and before rollback. An independent SQLite reader saw only the committed rows. The CLI test also invalidates the first frame's salts to exercise stale WAL recovery. |
| `synthetic/activity-only/` | Only an `Activity` table, without `StartTime`: one activity. |
| `synthetic/not-timeline/` | Another program's SQLite database named `ActivitiesCache.db`. |

## Independent readings

Every value `tests/activities_cache_cli.rs` checks was compared with these readings:

- Python's `sqlite3` module, which applies the `-wal` file itself, with field decoding written
  separately (GUIDs as Windows stores them, Unix seconds, the payload and `AppId` JSON, the
  clipboard's base64 text, Microsoft's known folder paths): all 2,637 non-empty values of the 84
  museum records are equal, and all 285 values of the 10 live synthetic records.
- dissect.database's own SQLite and WAL reader, with dissect.target's Unix time conversion for
  this database: all 1,255 compared values of the 84 museum records are equal (125 of the
  synthetic ones).
- Plaso's `windows_timeline` parser (20261027): its 33 "user engaged" events have the same start
  time, package name, active duration and reporting application as Juntei's records. Plaso's query
  for the other activities stops at the first settings activity, whose payload is base64 rather
  than JSON, so it was run on copies without the 7 settings activities: its 44 events have the
  same start time, display name and description.
- Every committed state of the two `-wal` files (each commit, and the database file alone), read
  with Python's `sqlite3`: no activity or operation of the museum databases was deleted, and
  Juntei reports no deleted rows for them. The older row versions their logs keep are earlier
  states of live activities (in-use durations growing). In `synthetic/windows10/`, the one deleted
  activity and the one uploaded operation seen in older states are the two rows Juntei recovers.
