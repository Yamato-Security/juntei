# Windows Notifications (wpndatabase.db)

## What the database records

Apps use the Windows Push Notification Platform to raise toast notifications, update their Start
tiles and badges and receive raw push notifications. Each user's Windows Push Notifications User
Service (`WpnUserService_<id>`) keeps them in an SQLite database, `wpndatabase.db`, in the user's
profile:

- `Notification`: one row per notification Windows holds, with its type (`toast`, `tile`,
  `badge` or `raw`; `toastCondensed` marks a toast reduced to a placeholder), the XML payload the
  app supplied (the title and text a toast showed, its launch argument, images and buttons), the
  app's tag and group, when it arrived and when it expires;
- `NotificationHandler`: one row per app registered with the platform (its app ID: an
  AppUserModelID, a package family name with its app or a desktop program's path), with its type
  and when the row was created and last changed;
- `HandlerSettings` and `HandlerAssets`: each app's notification settings and assets;
- `NotificationData`: values an app bound into a toast, such as a progress bar's value and title;
- `WNSPushChannel`: the cloud push channels apps opened with Windows Push Notification Services,
  with their URI and times;
- `TimedNotification` (Windows 11) and `TransientTable`: timers and delivery details, usually empty;
- `Metadata`: how many notifications of each type Windows keeps per app.

A notification stays in the table until it expires or until the user, the app or the app's limit
removes it. On the lab VM a toast expired three days after it arrived unless the app set another
time; dismissing or removing it deleted its row; and past 20 toasts per app (`toast:maxCount`)
Windows replaced the oldest toasts with `toastCondensed` rows that keep the ID, tag, group and
times but no payload. Replacing a toast with one of the same tag and group deleted the old row and
wrote a new one with a new ID. A scheduled toast was written only when Windows delivered it. Tiles
and badges of desktop apps that are not packaged were not stored.

<span class="evidence-strength">Best conclusion:</span> Windows received the notification from the
app at the arrival time, with the text and actions the app gave it. Its presence does not show
that the user saw it, read it or acted on it, and the text is what the app wrote.

## Location and collection

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

The database is in SQLite's write-ahead log (WAL) mode and the service keeps it open while the user
is signed in. Its newest changes are only in `wpndatabase.db-wal` until SQLite copies them into the
database file, which by default happens once the log holds about 1,000 pages: on the lab VM all the
toasts of a test session were still only in the `-wal` file. Always collect the `-wal` file beside
the database; the `-shm` file is only an index of the log. The file system times of the open files
can lag behind their contents, so do not date the notifications by them. Directory input and
`auto-parse` read every `wpndatabase.db` at any depth with the files beside it; use `-f` for one
database.

Early builds of Windows 10 kept notifications in a different file, `appdb.dat`, in the same
folder. Juntei does not read it.

## Analyst cautions

- `ArrivalTime` is when Windows stored the notification: on the lab VM it fell between the times
  logged just before and after the app's call. For a scheduled toast it is the delivery time.
- `ExpiryTime` is a scheduled deadline: the app's `ExpirationTime`, else (on the lab VM) three days
  after the arrival. A time in the past at collection means Windows had not removed the row yet.
- `BootTime` is the boot the notification arrived in (`BootId`, a FILETIME that matched the boot
  time WMI reported on the lab VM). `ExpiresOnReboot` is set when the app asked for the
  notification to leave the notification center at the next restart.
- A handler's `HandlerCreatedTime` is when the app first registered with the platform (on the lab
  VM, the first toast of a new app ID) and `HandlerModifiedTime` when its row last changed. They
  are written as text in UTC. A handler outlives its notifications, so it can show that an app
  sent notifications long after they are gone.
- The title, body and images are what the app put in the payload. An app ID is chosen by the
  program that raised the notification: any program can raise toasts under PowerShell's ID or a
  made-up one, as the lab fixtures do.
- `DisplayTimestamp` is a time the app chose to display, not when the notification arrived. One
  without a time zone is kept as written.
- `toastCondensed` rows have no text. The full toast they replaced can survive as a deleted row.
- Notifications removed by the user or the app are not in the table. Deleted rows that survive in
  free space or in older pages of the `-wal` file are recovered with `Status` `Deleted`, a
  confidence and where they were found. Their confidence is usually `Low`; a shape that fits a row
  but holds no valid time says so in `Problems`. Earlier versions of rows that are still live (the
  same ID and type) are not written.
- `HandlerSettings` keys are not documented by Microsoft and are kept as stored. A new desktop app
  on the lab VM had `s:toast` and `s:banner` set to 1.
- Push channel URIs carry access tokens for the app's cloud service. Treat them as sensitive.
- `DataVersion` is kept as stored. On the lab VM, Windows rewrote it on every row after a toast
  with bound data.

## Parse with Juntei

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed. Add `-C` to overwrite an existing
output. The output is never written over the database or its `-wal` or `-shm` file, even with
`-C`.

Juntei reads the database without SQLite and without changing it, applying the committed frames of
its `-wal` file as SQLite would. It writes one file with a `RecordType` column:

- `Notification`: one record per `Notification` row, with its handler's app ID, type and times and
  its `NotificationData` values;
- `Handler`: one record per `NotificationHandler` row, also for apps without notifications, with
  how many live notifications it has and its settings and assets;
- `PushChannel` and `TimedNotification`: one record per row of those tables, with the handler's
  app ID;

then the recovered deleted rows. Handlers and channels are few, and keeping them in the same file
as the notifications keeps every app's context in one table; filter on `RecordType` to separate
them. The tables and their columns are found by name, so the Windows 10 and Windows 11 schemas are
both read; columns it does not interpret keep their values in `OtherColumns`.

The payload XML is read without its document type declaration, within limits on its size, depth and
number of elements. The title is the first text of the first binding that has text and the body the
rest of that binding's text; a text placed as attribution is kept apart. A tile repeats its text in
a binding per size, so only the first is read; the templates of all are listed. A payload that is
not well-formed keeps what was read before the damage, with a note in `Problems`. Raw notifications
carry the app's own data, which is kept as stored and not read as XML.

The summary counts the databases (and how many had a `-wal` file applied), the users, the schema
versions, the notifications by type, the apps with notifications, the handlers, the push channels,
the deleted rows recovered, the range of arrival times, the records without any time and the
problems. A database whose `-wal` file is missing, unreadable or damaged is reported and read as
far as possible. A file named `wpndatabase.db` that is not a notification database is reported and
skipped; the other databases are still read.

## Output fields

| Field | Interpretation |
|---|---|
| `SourceFile` | The database read, relative to the input directory, or its name with `-f`. |
| `User`, `UserSource` | The user: the profile folder in the database's path (`ProfilePath`). Empty for a database outside a profile folder. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` or `TimedNotification`. |
| `Status` | `Live` identifies current rows and `Deleted` identifies recovered deleted rows. `Uncommitted` marks rows from a transaction without a commit. `InvalidWAL` marks rows from an invalid log frame. Both remain in the export and are excluded from deletion counts and `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | When the notification arrived and when it expires (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` or `toastCondensed`, as stored. |
| `AppID`, `HandlerType` | The handler's app ID and type: `app:desktop` (a desktop program or an app ID it registered), `app:immersive` (a packaged app) or `app:system` (a Windows component). |
| `Title`, `Body`, `Attribution` | The payload's text: the first line; the other lines, joined by line breaks; the text placed as attribution. |
| `Launch`, `ActivationType`, `Scenario` | The root element's `launch` argument (what clicking the toast opens or passes to the app), `activationType` and `scenario` (such as `reminder`, `alarm` or `incomingCall`). |
| `Template` | The template of each binding, joined with `, `: `ToastGeneric` for most toasts and the sizes of a tile, such as `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | Every image's `src`, joined with ` \| ` in CSV. |
| `Actions` | Each button or menu item's `Content`, `Args` (its `arguments`) and `ActivationType`; `content (arguments)` joined with ` \| ` in CSV. |
| `BadgeValue` | A badge's `value`: a number or a glyph name. |
| `DisplayTimestamp` | The payload's `displayTimestamp` in UTC, or as written when it has no time zone. |
| `Tag`, `Group` | The app's tag and group for the notification, as stored. A new notification with the same tag and group replaces the old one. |
| `NotificationData` | The values bound into the payload's `{placeholders}`, by key. |
| `ExpiresOnReboot` | Whether the notification is removed at the next boot. |
| `BootTime` | `BootId`: the start of the boot the notification arrived in (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | When the handler row was created and last changed (UTC). On notification and channel records they describe the record's handler. |
| `NotificationCount` | On handler records: the live notifications of the handler. |
| `HandlerSettings`, `HandlerAssets` | On handler records: the handler's `HandlerSettings` and `HandlerAssets` rows, by key. |
| `WNSID`, `ParentID` | The handler's `WNSId` (in the samples `NonImmersivePackage` for a desktop program; `System` or a package name for a Windows component; empty for packaged apps) and `ParentId`. |
| `ChannelID`, `ChannelURI` | A push channel's ID and URI. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | When the push channel was opened and when it expires (UTC). |
| `URL` | A timed notification's `Url`. |
| `NotificationID`, `Order` | The notification's `Id` (kept when Windows condenses it) and `Order`, the row's key (a new one for each new row). |
| `HandlerID` | The handler's `RecordId`. |
| `ActivityID` | The notification's `ActivityId` GUID; empty when it is all zeros. |
| `PayloadType`, `DataVersion` | As stored. |
| `TransientTable` | The notification's `TransientTable` rows, as objects. |
| `Payload` | The payload as stored: XML text, UTF-16 text with a byte order mark decoded or hexadecimal digits for other bytes. |
| `OtherColumns` | Columns of the row that are not interpreted, with their values (for example a handler's `WNFEventName` and `ContainerSid`, a push channel's `DeviceVersion` and a timed notification's `TimerEventId` and `WnfStateName`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | For a recovered row: how sure the match with its table is, where its record was found (page, offset, free space or an older `-wal` frame) and the columns whose values were lost. |
| `Problems` | Values that did not decode, times that are not times, payload damage, missing handlers and other damage. Do not suppress. |

`ArrivalTime`, `ExpiryTime`, `BootTime` and the push channel times are stored as FILETIMEs and
written in UTC with their 100-nanosecond precision. A handler's times are stored as text that
SQLite writes in UTC (`YYYY-MM-DD HH:MM:SS`). Zero means not set and gives an empty field. A value
that is not a time is left out of its field and named in `Problems`.

JSON and JSONL have the same fields in the same order with typed values: numbers stay numbers,
`ExpiresOnReboot` is `true` or `false` and missing values are `null`. `ImageSources`, `Actions`,
`TransientTable` and `LostColumns` are lists, and `NotificationData`, `HandlerSettings`,
`HandlerAssets` and `OtherColumns` objects whose keys are kept as stored.

## Timeline behavior

`auto-parse` saves the records as `Communication/Notifications.csv` (or `.json`/`.jsonl`) and adds
them to the combined `-j` timeline. `super-timeline` makes one event per time that is set:

| Record | Field | Event |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (only when it differs from the creation) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` is the notification type. The arrival is `recorded_activity`; the handler's creation and
last change and the channel's creation `activity_metadata`; the expirations `configuration_metadata`, scheduled times
that do not describe anything that happened. The event's path is the app ID. A handler's times
appear once, on its own record, not on each notification. `BootTime` and `DisplayTimestamp` make no
events. A record without any time stays in the parsed output and is counted as untimed.

## Investigation strategy

1. List the `Handler` records: which apps were registered for notifications, and since when. An
   unexpected desktop program or an app ID that looks made up is worth a closer look.
2. Read the `Notification` records by `ArrivalTime`: chat and mail previews, security product
   alerts, browser notifications, reminders and the launch arguments the toasts would open.
3. Check `Status` `Deleted` rows for notifications removed since, and `toastCondensed` rows for
   apps that sent many toasts.
4. Compare `ExpiryTime` with the collection time: the table holds only notifications that had not
   expired or been removed yet, and only the latest ones per app.
5. Corroborate with the apps' own data, [SRUM](srum.md)'s push notification table, event logs and
   [Prefetch](prefetch.md) for the programs named in `AppID`.

## Tested versions

The tests use Plaso's public Windows 10 database (schema version 7) and databases made for them.
Two replay the rows Windows 11 build 26300 (schema version 8) stored on a lab VM for made-up toasts
raised from PowerShell under three app IDs: one with the changes still in the `-wal` file, one after
condensing, removals and a checkpoint. Synthetic databases hold every notification type, odd values
and damaged payloads, a rolled-back transaction, a minimal table and another program's database;
the tests also damage pages, cut files and break logs. The results were checked against an
independent reading with Python's `sqlite3` module and ElementTree, against every committed state
of each `-wal` file and Plaso's test values, and on the lab VM against the times the toasts were
raised and the boot time.

## Further Details

- [Microsoft — Tile, toast and badge schemas](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Toast schema](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — App notification content schema](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Toast progress bar and data binding](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows Push Notification Services (WNS) overview](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows push notification parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter notification service definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
