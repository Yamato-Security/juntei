# Windows notification database (wpndatabase.db) test databases

Kept gzipped; the tests decompress them. The Plaso file is unmodified and carries its license
beside it.

## Public database

| Folder | Source | Windows | What `parse-sqlite notifications` reads |
| --- | --- | --- | --- |
| `plaso/` | [Plaso](https://github.com/log2timeline/plaso)'s `test_data/windows/wpndatabase.db` (commit 70135d080de67ed04b35beec384b09dc6a4191e3), Apache License 2.0 (`plaso/LICENSE`) | Windows 10 (schema version 7) | 6 toasts from Settings, 68 handlers. The header says WAL mode and no `-wal` file came with it, which is reported. |

## Databases made for these tests

`make_fixtures.py` writes them with Python's `sqlite3` module
(`python3 make_fixtures.py <output directory>`). The table definitions are the ones Windows 11
build 26300 writes (copied from the lab VM's `sqlite_master`; schema version 8). SQLite picks new
random salts for each `-wal` file, so a new run gives other bytes with the same contents. Deleted
rows are left in free space, as Windows leaves them.

`windows11-wal/` and `windows11-checkpointed/` replay what Windows stored on the lab VM when
made-up toasts were raised from PowerShell (in an interactive scheduled task, no window opened)
under three app IDs: PowerShell's own AUMID and the registered `Juntei.Sample.Chat` and
`Juntei.Sample.Mail`. The IDs, orders, tags, groups, payloads, expiry, arrival and boot times,
handler times and settings are the values Windows wrote for those toasts, in the order it wrote
them; the VM's other notifications, handlers and push channel are not in them. Two handlers
without notifications (`Windows.SystemToast.Power` and Calculator's) and their times are
invented.

| Folder | What it holds |
| --- | --- |
| `windows11-wal/` | The database file holds only the schema, the limits in `Metadata` and the two older handlers. Everything else is in the `-wal` file (136 frames in 11 commits), as on the VM before Windows copied it into the file: 3 handlers, 8 live toasts (a protocol launch with two images, a reminder with an attribution, a display time and two actions, Japanese text that expires on reboot, three progress toasts, the last with its `NotificationData`, a scheduled toast stored at delivery), a toast removed with `History.Remove` and one replaced by a toast with the same tag and group (both only in older pages of the log), and `DataVersion` rewritten as Windows did. |
| `windows11-checkpointed/` | The same database after 40 filler toasts and a checkpoint. Past the app's limit of 20 toasts (`toast:maxCount`) Windows condensed PowerShell's oldest ones: it deleted each toast and its data and wrote a `toastCondensed` row with the same ID, tag, group and times, no payload and the column defaults (`BootId` 0, `ExpiresOnReboot` the text `FALSE`, `DataVersion` 0). The filler toasts were removed with their group, and five more were raised and removed in a new log (64 frames in 6 commits). |
| `synthetic/windows11/` | Invented rows in rollback-journal mode, with an invented `FutureColumn`: a tile with three bindings, a badge, a raw notification, a payload cut short, a Latin-1 payload, a UTF-16 payload with a byte order mark, a payload stored as text with a display time in +09:00, a toast whose handler does not exist, impossible times (arrival -5, expiry 0, boot time `i64::MAX`), an unknown type with a GUID activity ID, a payload with a document type declaration, a toast with `NotificationData` and a `TransientTable` row, and a deleted toast and its data in free space. Four handlers (other columns, assets with invented keys, unreadable times), two push channels (one with a made-up URI on `example.net`, one without a handler) and a timed notification. |
| `synthetic/rollback/` | A committed handler and toast. A second handler and toast were copied after a cache spill and before rollback: an independent SQLite reader saw only the committed rows. The CLI test also invalidates the first frame's salts to exercise stale WAL recovery. |
| `synthetic/reused-handler/` | The WAL retains a deleted toast and its handler, followed by a new app and toast with the same handler number. The deleted toast must not inherit the new app's identity. |
| `synthetic/minimal/` | Only a `Notification` table, without `ArrivalTime`: one toast. |
| `synthetic/not-notifications/` | Another program's SQLite database named `wpndatabase.db`. |

Before they were committed, the files were searched with `strings` and `strings -el` for the VM's
host name, user names, profile paths and IP addresses: none is in them.

SHA-256 of the uncompressed files:

```
9bcbc457db5a424da059ee48d6113256abd90365cd55c95588775e25e5627020  plaso/wpndatabase.db
b7c1672b22bc8b81930488a378ef64ff9a37aa2b1d5e909d0257676a53b49d73  windows11-wal/wpndatabase.db
1a4e6122a3715b66c1dfe09b1b8b76bce6a0aab7b3dcdbb1dc7a08418d62d76c  windows11-wal/wpndatabase.db-shm
3f502c95b9469b5c129b40f3c34de193b95c305d3878e919e4339eedc5fe9bfa  windows11-wal/wpndatabase.db-wal
30ad8766ddebadefa1bcca8bcb81c02d1b89e563ab4e30a9d5c5ea77ab837b2c  windows11-checkpointed/wpndatabase.db
1f3f48a5222e58117c8ec565805701ae0fe17511984e1365ea437e03927bbb5e  windows11-checkpointed/wpndatabase.db-shm
5661bc90bafa2005ece1c6d1a2bd624b62b07f18873e99c50edaf21cdd9c5ff7  windows11-checkpointed/wpndatabase.db-wal
2fe7b6bc5fc7d03f8cbbbe8c82fcb7bfe75e5f08c8fd94d81775ad6238999100  synthetic/windows11/wpndatabase.db
5d9193aac9ae40b6c5be1a8f1d81f331527a8c75dc2e9cc1bcb05e5a39df0e64  synthetic/rollback/wpndatabase.db
81d0ce7f9a71f868b0d35d7afe6b7f02489f62263eaf075cb8e9d9e2ad350cb0  synthetic/rollback/wpndatabase.db-shm
086d412afc1f5a8ef512626ece63cc88eacefb8be07d145a6bec81b40ee98cb2  synthetic/rollback/wpndatabase.db-wal
ce68e9654e502c47eee5825c679a41ec17a8aaf1c9a65f3f366341f65a75c227  synthetic/minimal/wpndatabase.db
20876035ffc244c8b1f0076f785ace937b89c724ceb0aade037543c60ee415ab  synthetic/not-notifications/wpndatabase.db
5636074a5a5e2ec7b9574184ba1451444bd4ea661899a655700bd2cd0a2db4cf  synthetic/reused-handler/wpndatabase.db
fd8bee89316d93fc0b70586a73dd91a98cc6233cfcaa5b27d607247c5efe88a9  synthetic/reused-handler/wpndatabase.db-wal
```

## Independent readings

Every value `tests/notifications_cli.rs` checks was compared with these readings:

- A Python script that shares no code with Juntei: Python's `sqlite3` module applies the `-wal`
  file itself, FILETIMEs are converted with `datetime`, the payload XML is read with ElementTree,
  and Juntei's times are parsed back into ticks. All live records are equal: 13 records and 237
  values of `windows11-wal/`, 13 and 208 of `windows11-checkpointed/`, 19 and 285 of
  `synthetic/windows11/` (one difference: ElementTree expands the entity the document type
  declaration defines, Juntei does not), 2 and 29 of `synthetic/rollback/`, and 74 and 799 of
  `plaso/`. On four copies of the lab VM's real database taken during the tests (with their
  `-wal` files, kept off the repository) 263 to 274 records and 2,506 to 2,724 values each are
  equal, including other apps' real payloads.
- Every committed state of each `-wal` file, read with Python's `sqlite3` (each commit, and the
  database file alone): every deleted notification Juntei recovers without a problem matches a
  row of an earlier state exactly (ID, type, order, tag, arrival time and payload): 2 of 2 in
  `windows11-wal/`, 33 of 34 in `windows11-checkpointed/` (the filler toasts checkpointed before
  the copy compared with the rule they were made by), and 77 of 79 in the VM's checkpointed copy.
  The others are shapes that fit a row but hold no valid time, and say so in `Problems`.
- Plaso's test values for this database: the first handler (`FamilySafety_Settings`, created and
  modified 2020-12-11 19:09:13 UTC, `app:system`) and the first toast (arrival
  2020-12-11 19:11:35.9025799, boot 19:08:54.1636157 and expiry 19:12:35.9025799 UTC, its
  payload and app) are equal.
- On the lab VM: each toast's `ArrivalTime` fell between the times logged just before and after
  `Show()`; `ExpiryTime` was the `ExpirationTime` the script set (else three days after arrival);
  `BootId` matched the boot time WMI reported to the microsecond; a handler's `CreatedTime` (text)
  matched the UTC time of the app's first toast, on a computer set to UTC+09:00.
