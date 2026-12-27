#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
# SPDX-License-Identifier: RPL-1.5
"""Write the wpndatabase.db test databases of test_files/notifications/ (except plaso/).

The table definitions are the ones Windows 11 build 26300 writes (copied from the lab VM's
sqlite_master). `windows11-wal/` and `windows11-checkpointed/` replay, row by row, the changes
Windows made on the lab VM when made-up toasts were raised from PowerShell under three app IDs:
the IDs, orders, tags, groups, payloads, settings and times are the ones Windows stored for those
toasts. Nothing else of the VM's database is in them. `synthetic/` holds invented rows for what
the VM did not produce. Run with Python 3 and its sqlite3 module:

    python3 make_fixtures.py <output directory>

The databases are copied, with their -wal and -shm files, before the connections close, so that
part of their contents is only in the -wal file. Deleted rows are left in free space, as Windows
leaves them (secure_delete off). SQLite picks new random salts for each -wal
file, so a new run gives other bytes with the same contents. gzip with mtime=0.
"""

import gzip
import shutil
import sqlite3
import sys
import tempfile
import uuid
from datetime import datetime, timedelta, timezone
from pathlib import Path

# --- schema (Windows 11 26300, user_version 8) -------------------------------------------------

HANDLER = (
    "CREATE TABLE [NotificationHandler] ( [RecordId] INTEGER PRIMARY KEY, [PrimaryId] TEXT NOT "
    "NULL COLLATE NOCASE, [WNSId] TEXT COLLATE NOCASE, [HandlerType] TEXT, [WNFEventName] INT64, "
    "[SystemDataPropertySet] BLOB, [CreatedTime] DATETIME, [ModifiedTime] DATETIME, [ParentId] "
    "TEXT COLLATE NOCASE, [ContainerSid] TEXT COLLATE NOCASE)"
)
SCHEMA = [
    HANDLER,
    "CREATE UNIQUE INDEX [byHandlerName] ON [NotificationHandler] ([PrimaryId])",
    "CREATE TABLE [HandlerSettings]( [HandlerId] INTEGER CONSTRAINT[SettingsToHandler] "
    "REFERENCES[NotificationHandler]([RecordId]) ON DELETE CASCADE ON UPDATE CASCADE, "
    "[SettingKey] TEXT NOT NULL, [Value] INT, CONSTRAINT[] PRIMARY KEY([SettingKey], "
    "[HandlerId]) ON CONFLICT REPLACE)",
    "CREATE INDEX [bySetting] ON[HandlerSettings] ([SettingKey], [Value])",
    "CREATE TABLE [Notification]( [Order] INTEGER NOT NULL PRIMARY KEY, [Id] INTEGER NOT NULL, "
    "[HandlerId] INTEGER CONSTRAINT[NotificationToHandler] REFERENCES[NotificationHandler]"
    "([RecordId]) ON DELETE CASCADE ON UPDATE CASCADE, [ActivityId] GUID,[Type] TEXT NOT NULL, "
    "[Payload] BLOB, [Tag] TEXT, [Group] TEXT, [ExpiryTime] INT64, [ArrivalTime] INT64, "
    "[DataVersion] INT64 DEFAULT '0', [PayloadType] TEXT NOT NULL, [BootId] INT64 DEFAULT '0', "
    "[ExpiresOnReboot] BOOLEAN DEFAULT 'FALSE', UNIQUE([Id]) ON CONFLICT REPLACE)",
    "CREATE INDEX [notificationById] ON [Notification] ([Id])",
    "CREATE INDEX [notificationByApp] ON [Notification] ([HandlerId])",
    "CREATE INDEX [notificationByActivityId] ON [Notification] ([ActivityId])",
    "CREATE INDEX [notificationByAppByType] ON [Notification] ([HandlerId], [Type])",
    "CREATE INDEX [notificationByTagGroup] ON [Notification] ([HandlerId], [Type], [Group], [Tag])",
    "CREATE INDEX [notificationByType] ON [Notification] ([Type])",
    "CREATE INDEX [notificationExpired] ON [Notification] ([ExpiryTime] DESC)",
    "CREATE TABLE [WNSPushChannel]( [ChannelId] TEXT NOT NULL, [HandlerId] INTEGER "
    "REFERENCES[NotificationHandler]([RecordId]) ON DELETE CASCADE ON UPDATE CASCADE, [Uri] TEXT, "
    "[ExpiryTime] INT64, [CreatedTime] INT64, [DeviceVersion] INT64 DEFAULT '0', CONSTRAINT[] "
    "PRIMARY KEY([ChannelId]) ON CONFLICT REPLACE)",
    "CREATE INDEX [channelByApp] ON [WNSPushChannel] ([HandlerId])",
    "CREATE INDEX [channelExpired] ON [WNSPushChannel] ([ExpiryTime] DESC)",
    "CREATE TABLE [Metadata]( [Key] TEXT, [Value] INT64, CONSTRAINT[] PRIMARY KEY([Key]) ON "
    "CONFLICT REPLACE)",
    "CREATE TABLE [NotificationData]( [NotificationId] INTEGER CONSTRAINT[DataToNotification] "
    "REFERENCES[Notification]([Id]) ON DELETE CASCADE ON UPDATE CASCADE, [Key] TEXT NOT NULL, "
    "[Value] TEXT, CONSTRAINT[] PRIMARY KEY([Key], [NotificationId]) ON CONFLICT REPLACE)",
    "CREATE TABLE [HandlerAssets]( [HandlerId] INTEGER CONSTRAINT[AssetsToHandler] "
    "REFERENCES[NotificationHandler]([RecordId]) ON DELETE CASCADE ON UPDATE CASCADE, [AssetKey] "
    "TEXT NOT NULL, [AssetValue] TEXT, CONSTRAINT[] PRIMARY KEY([AssetKey], [HandlerId]) ON "
    "CONFLICT REPLACE)",
    "CREATE TABLE [TransientTable]( [OfflineCacheCount] INTEGER, [NotificationId] INTEGER "
    "CONSTRAINT[TransientToNotification] REFERENCES[Notification]([Id]) ON DELETE CASCADE ON "
    "UPDATE CASCADE, [OfflineBundleId] TEXT, [ServerCacheRollover] BOOLEAN DEFAULT 'FALSE', "
    "[CrossDeviceMatchId] TEXT, [SuppressPopup] BOOLEAN DEFAULT 'FALSE', [IsMirroringDisabled] "
    "BOOLEAN DEFAULT 'FALSE', [RecurrenceId] GUID, [MessageId] GUID, [Priority] INTEGER NOT NULL, "
    "[CV] TEXT)",
    "CREATE TABLE [TimedNotification]( [TimerEventId] GUID NOT NULL, [BBIWorkId] GUID NOT NULL, "
    "[WnfStateName] INT64 NOT NULL, [HandlerId] INTEGER REFERENCES[NotificationHandler]"
    "([RecordId]) ON DELETE CASCADE ON UPDATE CASCADE, [NotificationType] INTEGER NOT NULL, [Url] "
    "TEXT, CONSTRAINT[] PRIMARY KEY([TimerEventId]) ON CONFLICT REPLACE)",
]
METADATA = [
    ("tile:maxCount", 5),
    ("toast:maxCount", 20),
    ("badge:maxCount", 1),
    ("toastCondensed:maxCount", 80),
    ("raw:maxCount", 5),
]
# The 24 settings Windows 11 wrote for each new desktop app handler, in its order
SETTINGS = [
    ("s:tickle", 0), ("c:tile", 0), ("r:badge", 0), ("s:lock:toast", 0), ("s:tile", 0),
    ("s:lock:badge", 0), ("s:banner", 1), ("s:lock:tile", 0), ("s:toast", 1), ("r:tile", 0),
    ("s:badge", 0), ("s:audio", 1), ("s:voip", 0), ("s:stopCloud", 0),
    ("s:listenerEnabled", 0), ("c:cloud", 0), ("c:toast", 1), ("c:internet", 0),
    ("c:badge", 0), ("c:ringing", 1), ("c:tickle", 0), ("c:storage:tile", 0), ("c:voip", 0),
    ("c:storage:toast", 1),
]

# --- the lab VM's toasts ------------------------------------------------------------------------

POWERSHELL = r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe"
CHAT = "Juntei.Sample.Chat"
MAIL = "Juntei.Sample.Mail"
# FILETIME of the boot the toasts arrived in
BOOT = 134423467230584462
ZERO_GUID = bytes(16)

BACKUP = (
    '<toast launch="sample://backup/report?id=42&amp;view=summary" activationType="protocol">'
    '<visual><binding template="ToastGeneric"><text>Backup finished</text><text>The nightly '
    "backup of the sample project completed without errors.</text><image "
    'placement="appLogoOverride" hint-crop="circle" '
    'src="file:///C:/Temp/notifications-claude/blue.png"/><image placement="hero" '
    'src="file:///C:/Temp/notifications-claude/green.png"/></binding></visual></toast>'
)
MEETING = (
    '<toast scenario="reminder" launch="action=openMeeting&amp;meetingId=7" '
    'displayTimestamp="2026-12-27T09:30:00Z"><visual><binding template="ToastGeneric"><text>'
    "Meeting reminder</text><text>The weekly sample sync starts in 10 minutes in room 3.</text>"
    '<text placement="attribution">Sample calendar</text><image placement="appLogoOverride" '
    'src="file:///C:/Temp/notifications-claude/red.png"/></binding></visual><actions><action '
    'content="Snooze" arguments="snooze" activationType="system"/><action content="Dismiss" '
    'arguments="dismiss" activationType="system"/></actions><audio silent="true"/></toast>'
)
BUILD_128 = (
    '<toast launch="action=openThread&amp;threadId=128"><visual><binding template="ToastGeneric">'
    "<text>Sample Bot</text><text>Build 128 passed all 312 tests.</text></binding></visual>"
    '<actions><input id="reply" type="text" placeHolderContent="Type a reply"/><action '
    'content="Send" arguments="action=reply&amp;threadId=128" hint-inputId="reply"/></actions>'
    "</toast>"
)
MAIL_9001 = (
    '<toast launch="mail://message/9001"><visual><binding template="ToastGeneric"><text>New '
    "message</text><text>Subject: Draft of the sample quarterly figures</text></binding></visual>"
    "</toast>"
)
JAPANESE = (
    '<toast><visual><binding template="ToastText02"><text id="1">テスト通知</text><text id="2">'
    "これは架空のメッセージです。</text></binding></visual></toast>"
)
PROGRESS = (
    '<progress title="{progressTitle}" value="{progressValue}" '
    'valueStringOverride="{progressValueString}" status="{progressStatus}"/>'
)


def download(number, text):
    return (
        f'<toast launch="sample://download/{number}"><visual><binding template="ToastGeneric">'
        f"<text>{text}</text>{PROGRESS}</binding></visual></toast>"
    )


SCHEDULED = (
    '<toast launch="action=openMeeting&amp;meetingId=8"><visual><binding template="ToastGeneric">'
    "<text>Scheduled reminder</text><text>The sample review meeting starts now.</text></binding>"
    "</visual></toast>"
)
BUILD_129 = (
    '<toast launch="action=openThread&amp;threadId=128"><visual><binding template="ToastGeneric">'
    "<text>Sample Bot</text><text>Build 129 failed 2 of 312 tests.</text></binding></visual>"
    "</toast>"
)


def filler(number):
    return (
        f'<toast><visual><binding template="ToastGeneric"><text>Filler {number}</text><text>'
        f"Made-up filler notification {number}.</text></binding></visual></toast>"
    )


# --- helpers ------------------------------------------------------------------------------------

EPOCH = datetime(1601, 1, 1, tzinfo=timezone.utc)


def filetime(text):
    """FILETIME ticks of an ISO 8601 UTC time with up to 7 fractional digits."""
    whole, _, fraction = text.rstrip("Z").partition(".")
    moment = datetime.fromisoformat(whole).replace(tzinfo=timezone.utc)
    return (moment - EPOCH) // timedelta(seconds=1) * 10_000_000 + int((fraction + "0000000")[:7])


DAY = 864_000_000_000


def guid(text):
    """The 16 bytes Windows stores for a GUID (the first three fields little-endian)."""
    return uuid.UUID(text).bytes_le


def gz(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    with open(source, "rb") as src, open(target, "wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as out:
            shutil.copyfileobj(src, out)


def snapshot(db, directory, out):
    """Copy the database and its -wal and -shm files while the connection is still open."""
    for suffix in ["", "-wal", "-shm"]:
        path = Path(str(db) + suffix)
        if path.exists() and (suffix == "" or path.stat().st_size > 0):
            gz(path, out / directory / (path.name + ".gz"))


def create(con, extra=()):
    for sql in [*SCHEMA, *extra]:
        con.execute(sql)
    con.execute("PRAGMA user_version = 8")


def handler(con, record, primary, created, modified=None, wns="NonImmersivePackage",
            kind="app:desktop", settings=SETTINGS, **other):
    con.execute(
        "INSERT INTO NotificationHandler (RecordId, PrimaryId, WNSId, HandlerType, CreatedTime, "
        "ModifiedTime, WNFEventName, SystemDataPropertySet, ParentId, ContainerSid) VALUES "
        "(?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (record, primary, wns, kind, created, modified or created, other.get("WNFEventName"),
         other.get("SystemDataPropertySet"), other.get("ParentId"), other.get("ContainerSid")),
    )
    con.executemany(
        "INSERT INTO HandlerSettings (HandlerId, SettingKey, Value) VALUES (?, ?, ?)",
        [(record, key, value) for key, value in settings],
    )


def toast(con, order, ident, owner, payload, tag, group, arrival, expiry, data_version=0,
          expires_on_reboot=0, kind="toast", boot=BOOT, activity=ZERO_GUID, payload_type="Xml"):
    con.execute(
        "INSERT INTO Notification ([Order], Id, HandlerId, ActivityId, Type, Payload, Tag, "
        "[Group], ExpiryTime, ArrivalTime, DataVersion, PayloadType, BootId, ExpiresOnReboot) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (order, ident, owner, activity, kind,
         payload.encode() if isinstance(payload, str) else payload, tag, group, expiry, arrival,
         data_version, payload_type, boot, expires_on_reboot),
    )
    con.execute("INSERT INTO Metadata VALUES ('CurrentNotificationId', ?)", (ident,))


def data_version(con, version):
    """Windows rewrote DataVersion on every row after a toast with data bindings."""
    con.execute("UPDATE Notification SET DataVersion = ?", (version,))


def condense(con, order, new_order):
    """Past toast:maxCount Windows deletes an app's oldest toast and its data, and writes a
    toastCondensed row with the same Id, tag, group and times, no payload and the column
    defaults for DataVersion, BootId and ExpiresOnReboot."""
    row = con.execute(
        "SELECT Id, HandlerId, Tag, [Group], ExpiryTime, ArrivalTime FROM Notification "
        "WHERE [Order] = ?", (order,)
    ).fetchone()
    con.execute("DELETE FROM Notification WHERE [Order] = ?", (order,))
    con.execute("DELETE FROM NotificationData WHERE NotificationId = ?", (row[0],))
    con.execute(
        "INSERT INTO Notification ([Order], Id, HandlerId, ActivityId, Type, Payload, Tag, "
        "[Group], ExpiryTime, ArrivalTime, PayloadType) VALUES (?, ?, ?, ?, 'toastCondensed', "
        "NULL, ?, ?, ?, ?, 'Xml')",
        (new_order, row[0], row[1], ZERO_GUID, row[2], row[3], row[4], row[5]),
    )


# --- windows11-wal/ and windows11-checkpointed/ ------------------------------------------------

def replay(work, out):
    db = work / "vm" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.executescript(
        "PRAGMA page_size=4096; PRAGMA secure_delete=OFF; PRAGMA journal_mode=WAL; "
        "PRAGMA wal_autocheckpoint=0;"
    )
    con.execute("BEGIN")
    create(con)
    con.executemany("INSERT INTO Metadata VALUES (?, ?)", METADATA)
    con.execute("INSERT INTO Metadata VALUES ('CurrentNotificationId', 11)")
    # Two invented handlers that were there before: no notifications
    handler(con, 258, "Windows.SystemToast.Power", "2026-12-14 03:21:09", "2026-12-26 22:15:03",
            wns="System", kind="app:system")
    handler(con, 259, "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "2026-12-15 11:02:44",
            wns=None, kind="app:immersive")
    con.execute("COMMIT")
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()

    # Only in the -wal file from here on (steps as the VM's log has them, UTC)
    def step(*changes):
        con.execute("BEGIN")
        for change in changes:
            change()
        con.execute("COMMIT")

    def show(order, ident, owner, payload, tag, group, arrival, expiry=None, **kw):
        arrival = filetime(arrival)
        return lambda: toast(con, order, ident, owner, payload, tag, group, arrival,
                             expiry if expiry is not None else arrival + 3 * DAY, **kw)

    step(lambda: handler(con, 260, POWERSHELL, "2026-12-27 09:07:35"),
         show(5, 12, 260, BACKUP, "backup-42", "jobs", "2026-12-27T09:07:35.8255905",
              expiry=filetime("2026-12-29T09:07:35.7579184")))
    step(lambda: handler(con, 261, CHAT, "2026-12-27 09:07:36"),
         show(6, 13, 261, MEETING, "meeting-7", "calendar", "2026-12-27T09:07:36.5599591",
              expiry=filetime("2026-12-27T10:07:36.5547756")))
    step(show(7, 14, 261, BUILD_128, "msg-128", "builds", "2026-12-27T09:07:37.2827384"))
    step(lambda: handler(con, 262, MAIL, "2026-12-27 09:07:38"),
         show(8, 15, 262, MAIL_9001, "mail-9001", "inbox", "2026-12-27T09:07:38.0050146"))
    step(show(9, 16, 260, JAPANESE, "jp-1", "jobs", "2026-12-27T09:07:38.7341289",
              expires_on_reboot=1))
    step(show(10, 17, 260, download(5, "Downloading sample files"), "download-5", "downloads",
              "2026-12-27T09:07:39.5651602"),
         lambda: data_version(con, 17))
    # A scheduled toast is stored when Windows delivers it
    step(show(11, 22, 261, SCHEDULED, "sched-8", "calendar", "2026-12-27T09:11:40.7927409"))
    # History.Remove of the mail, then msg-128 replaced by a toast with the same tag and group
    step(lambda: con.execute("DELETE FROM Notification WHERE Id = 15"))
    step(lambda: con.execute("DELETE FROM Notification WHERE Id = 14"),
         show(12, 23, 261, BUILD_129, "msg-128", "builds", "2026-12-27T09:12:14.8338277"))
    step(show(13, 24, 260, download(6, "Downloading more sample files"), "download-6",
              "downloads", "2026-12-27T09:12:42.0156354"),
         lambda: data_version(con, 24))
    step(show(14, 25, 260, download(7, "Downloading a sample archive"), "download-7",
              "downloads", "2026-12-27T09:13:16.7018363"),
         lambda: con.executemany(
             "INSERT INTO NotificationData VALUES (25, ?, ?)",
             [("progressValue", "0.25"), ("progressTitle", "sample-archive.zip"),
              ("progressValueString", "1/4 parts"), ("progressStatus", "Downloading...")]),
         lambda: data_version(con, 25))
    snapshot(db, "windows11-wal", out)

    # 40 filler toasts: past 20 toasts PowerShell's oldest are condensed, then the group goes
    order, ident = 15, 26
    full = [5, 9, 10, 13, 14]  # PowerShell's toasts, oldest first
    first = filetime("2026-12-27T09:13:48.5000000")
    for number in range(1, 41):
        changes = []
        if len(full) >= 20:
            oldest = full.pop(0)
            changes.append(lambda oldest=oldest, order=order: condense(con, oldest, order))
            order += 1
        arrival = first + (number - 1) * 7_180_000
        changes.append(lambda number=number, order=order, ident=ident, arrival=arrival: toast(
            con, order, ident, 260, filler(number), f"flood-{number}", "flood", arrival,
            arrival + 3 * DAY))
        full.append(order)
        order += 1
        ident += 1
        step(*changes)
    step(lambda: con.execute("DELETE FROM Notification WHERE HandlerId = 260 AND [Group] = 'flood'"))
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    # A new log: five more filler toasts, removed again
    for number, arrival in enumerate(
        ["2026-12-27T09:14:44.4846286", "2026-12-27T09:14:45.2007276",
         "2026-12-27T09:14:45.9216902", "2026-12-27T09:14:46.6273446",
         "2026-12-27T09:14:47.3389498"], start=1):
        arrival = filetime(arrival)
        step(lambda number=number, order=order, ident=ident, arrival=arrival: toast(
            con, order, ident, 260, filler(number), f"flood-{number}", "flood", arrival,
            arrival + 3 * DAY))
        order += 1
        ident += 1
    step(lambda: con.execute("DELETE FROM Notification WHERE HandlerId = 260 AND [Group] = 'flood'"))
    snapshot(db, "windows11-checkpointed", out)
    con.close()


# --- synthetic/ ---------------------------------------------------------------------------------

T0 = filetime("2026-01-01T10:00:00")
MINUTE = 600_000_000
WEATHER = "Sample.Weather_8wekyb3d8bbwe!App"
DESKTOP = "Sample.Desktop.App"
SYSTEM = "Windows.SystemToast.Sample"


def synthetic(work, out):
    """`synthetic/windows11/`: every notification type and the odd values the VM did not
    produce, in rollback-journal mode, with a toast deleted into free space."""
    db = work / "synthetic" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("PRAGMA page_size=4096")
    con.execute("PRAGMA secure_delete=OFF")
    con.execute("BEGIN")
    create(con, ["ALTER TABLE Notification ADD COLUMN FutureColumn TEXT"])
    con.executemany("INSERT INTO Metadata VALUES (?, ?)", METADATA)
    handler(con, 1, WEATHER, "2026-01-01 09:00:00", "2026-01-01 09:30:00", wns=None,
            kind="app:immersive", settings=[("s:toast", 1), ("s:tile", 1)],
            WNFEventName=1234567890123, ContainerSid="S-1-15-2-1-2-3-4-5-6-7")
    handler(con, 2, DESKTOP, "2026-01-01 09:01:00", settings=[("s:toast", 1)])
    handler(con, 3, SYSTEM, "2026-01-01 09:02:00", wns="System", kind="app:system",
            settings=[], ParentId=WEATHER, SystemDataPropertySet=bytes([1, 2, 3, 4]))
    handler(con, 4, "Sample.Broken.Times", "yesterday", "", settings=[])
    con.executemany(
        "INSERT INTO HandlerAssets VALUES (?, ?, ?)",
        [(1, "SampleAssetKey", "sample asset value"), (1, "SampleIcon", "ms-appx:///icon.png")],
    )
    con.execute(
        "INSERT INTO WNSPushChannel VALUES (?, 1, ?, ?, ?, 1)",
        ("1;1234567890", "https://wns.example.net/?token=c2FtcGxlLWNoYW5uZWw",
         T0 + 30 * DAY, T0 - MINUTE),
    )
    con.execute(
        "INSERT INTO WNSPushChannel VALUES ('2;orphan', 99, NULL, 0, -5, 0)"
    )
    con.execute(
        "INSERT INTO TimedNotification VALUES (?, ?, ?, 1, 2, ?)",
        (guid("11111111-2222-3333-4444-555555555555"), guid("66666666-7777-8888-9999-aaaaaaaaaaaa"),
         4321, "https://example.com/feeds/sample-tile.xml"),
    )
    tile = (
        '<tile><visual><binding template="TileSmall"><image src="https://example.com/sun.png"/>'
        '</binding><binding template="TileMedium"><text hint-style="caption">Sample weather'
        '</text><text>Sunny, 21°C</text></binding><binding template="TileWide"><text>Sample '
        "weather</text><text>Sunny all day, 21°C</text></binding></visual></tile>"
    )
    rows = [
        # Order, Id, handler, type, payload, tag, group, arrival, expiry, extra columns
        (1, 31, 1, "tile", tile, "today", None, T0, T0 + DAY, {}),
        (2, 32, 1, "badge", '<badge value="7"/>', None, None, T0 + MINUTE, T0 + DAY, {}),
        (3, 33, 1, "raw", b"sample raw data {\"count\": 2}", None, None, T0 + 2 * MINUTE,
         T0 + DAY, {"PayloadType": "Raw"}),
        (4, 34, 2, "toast",
         '<toast launch="x"><visual><binding template="ToastGeneric"><text>Cut title</text>'
         "<text>Cut bo", "cut", "damaged", T0 + 3 * MINUTE, T0 + DAY, {}),
        (5, 35, 2, "toast", "<toast><visual><binding><text>Caf\xe9</text></binding></visual></toast>"
         .encode("latin-1"), "latin1", "damaged", T0 + 4 * MINUTE, T0 + DAY, {}),
        (6, 36, 2, "toast",
         b"\xff\xfe" + '<toast><visual><binding><text>UTF-16 title</text></binding></visual>'
         "</toast>".encode("utf-16-le"), "utf16", None, T0 + 5 * MINUTE, T0 + DAY, {}),
        (7, 37, 2, "toast",
         '<toast displayTimestamp="2026-01-01T19:00:00+09:00"><visual><binding><text>Stored as '
         "text</text></binding></visual></toast>", "text", None, None, T0 + DAY,
         {"as_text": True}),
        (8, 38, 99, "toast",
         '<toast><visual><binding><text>No handler</text></binding></visual></toast>',
         "orphan", None, T0 + 7 * MINUTE, T0 + DAY, {}),
        (9, 39, 2, "toast",
         '<toast displayTimestamp="2026-01-01T10:00:00"><visual><binding><text>Odd times</text>'
         "</binding></visual></toast>", "times", None, -5, 0,
         {"BootId": 2**63 - 1, "ExpiresOnReboot": "TRUE"}),
        (10, 40, 2, "future", "<future><text>Unknown type</text></future>", None, None,
         T0 + 9 * MINUTE, T0 + DAY, {"FutureColumn": "future value",
                                      "ActivityId": guid("01234567-89ab-cdef-0123-456789abcdef")}),
        (11, 41, 3, "toast",
         '<!DOCTYPE toast [<!ENTITY sample "expanded">]><toast><visual><binding><text>&sample;'
         "</text></binding></visual></toast>", "entity", None, T0 + 10 * MINUTE, T0 + DAY, {}),
        (12, 42, 2, "toast",
         '<toast launch="data"><visual><binding template="ToastGeneric"><text>With data</text>'
         f"{PROGRESS}</binding></visual></toast>", "data", "downloads", T0 + 11 * MINUTE,
         T0 + DAY, {"DataVersion": 42}),
    ]
    for order, ident, owner, kind, payload, tag, group, arrival, expiry, extra in rows:
        if isinstance(payload, str) and not extra.get("as_text"):
            payload = payload.encode()
        con.execute(
            "INSERT INTO Notification ([Order], Id, HandlerId, ActivityId, Type, Payload, Tag, "
            "[Group], ExpiryTime, ArrivalTime, DataVersion, PayloadType, BootId, "
            "ExpiresOnReboot, FutureColumn) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (order, ident, owner, extra.get("ActivityId", ZERO_GUID), kind, payload, tag, group,
             expiry, arrival, extra.get("DataVersion", 0), extra.get("PayloadType", "Xml"),
             extra.get("BootId", T0 - DAY), extra.get("ExpiresOnReboot", 0),
             extra.get("FutureColumn")),
        )
    con.executemany(
        "INSERT INTO NotificationData VALUES (42, ?, ?)",
        [("progressValue", "0.5"), ("progressStatus", "Copying...")],
    )
    con.execute(
        "INSERT INTO TransientTable VALUES (1, 42, 'bundle-1', 'FALSE', 'match-1', 0, 1, ?, ?, 2, "
        "'cv.1')",
        (guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"), guid("12345678-1234-1234-1234-123456789abc")),
    )
    # A toast and its data, deleted: only in free space
    con.execute(
        "INSERT INTO Notification ([Order], Id, HandlerId, ActivityId, Type, Payload, Tag, "
        "[Group], ExpiryTime, ArrivalTime, DataVersion, PayloadType, BootId, ExpiresOnReboot, "
        "FutureColumn) VALUES (13, 43, 2, ?, 'toast', ?, 'gone', 'deleted', ?, ?, 0, 'Xml', ?, 0, "
        "NULL)",
        (ZERO_GUID,
         b'<toast launch="sample://deleted"><visual><binding template="ToastGeneric"><text>'
         b"Deleted title</text><text>Deleted body</text></binding></visual></toast>",
         T0 + DAY, T0 + 12 * MINUTE, T0 - DAY),
    )
    con.execute("INSERT INTO NotificationData VALUES (43, 'deletedKey', 'deleted value')")
    con.execute("INSERT INTO Metadata VALUES ('CurrentNotificationId', 43)")
    con.execute("COMMIT")
    con.execute("BEGIN")
    con.execute("DELETE FROM Notification WHERE Id = 43")
    con.execute("DELETE FROM NotificationData WHERE NotificationId = 43")
    con.execute("COMMIT")
    con.close()
    gz(db, out / "synthetic" / "windows11" / "wpndatabase.db.gz")


def rolled_back(work, out):
    """`synthetic/rollback/`: a committed toast, and a handler and toast copied after a cache
    spill and before rollback."""
    db = work / "rollback" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.executescript("""
        PRAGMA page_size=4096;
        PRAGMA secure_delete=OFF;
        PRAGMA journal_mode=WAL;
        PRAGMA wal_autocheckpoint=0;
        PRAGMA cache_size=2;
        PRAGMA cache_spill=1;
    """)
    con.execute("BEGIN")
    create(con, ["CREATE TABLE Other (value BLOB)"])
    handler(con, 1, DESKTOP, "2026-01-01 09:01:00", settings=[("s:toast", 1)])
    toast(con, 1, 1, 1, '<toast><visual><binding><text>Committed</text></binding></visual></toast>',
          "kept", None, T0, T0 + DAY, boot=T0 - DAY)
    con.execute("COMMIT")
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    con.execute("BEGIN")
    handler(con, 2, "Sample.Never.Committed", "2026-01-01 10:05:00", settings=[])
    toast(con, 2, 2, 2,
          '<toast><visual><binding><text>Never committed</text></binding></visual></toast>',
          "pending", None, T0 + 5 * MINUTE, T0 + DAY, boot=T0 - DAY)
    # Force dirty pages to disk without a commit marker.
    con.executemany("INSERT INTO Other VALUES (zeroblob(?))", [(1024,)] * 32)
    reader = sqlite3.connect(db)
    assert reader.execute("SELECT count(*) FROM Notification").fetchone()[0] == 1
    assert reader.execute("SELECT count(*) FROM NotificationHandler").fetchone()[0] == 1
    reader.close()
    snapshot(db, "synthetic/rollback", out)
    con.rollback()
    con.close()


def reused_handler(work, out):
    """Two different applications used the same handler number in successive commits."""
    db = work / "reused-handler" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db)
    con.executescript("PRAGMA page_size=4096; PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;")
    create(con)
    con.commit()
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    for ident, label in [(1, "First"), (2, "Second")]:
        if ident == 2:
            con.execute("DELETE FROM Notification")
            con.execute("DELETE FROM NotificationHandler")
            con.commit()
        handler(con, 1, "Sample." + label, f"2026-01-01 09:0{ident}:00", settings=[])
        toast(con, ident, ident, 1,
              f"<toast><visual><binding><text>{label}</text></binding></visual></toast>",
              label, None, T0 + ident * MINUTE, T0 + DAY, boot=T0 - DAY)
        con.commit()
    for suffix in ["", "-wal"]:
        gz(Path(str(db) + suffix), out / "synthetic" / "reused-handler" / (db.name + suffix + ".gz"))
    con.close()


def others(work, out):
    """`synthetic/minimal/`: a Notification table without ArrivalTime and no other table.
    `synthetic/not-notifications/`: another program's database under the same name."""
    db = work / "minimal" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute(
        "CREATE TABLE [Notification]( [Order] INTEGER NOT NULL PRIMARY KEY, [Id] INTEGER NOT NULL, "
        "[HandlerId] INTEGER, [Type] TEXT NOT NULL, [Payload] BLOB)"
    )
    con.execute(
        "INSERT INTO Notification VALUES (1, 7, 5, 'toast', ?)",
        (b'<toast><visual><binding><text>Minimal</text></binding></visual></toast>',),
    )
    con.close()
    gz(db, out / "synthetic" / "minimal" / "wpndatabase.db.gz")
    db = work / "other" / "wpndatabase.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)")
    con.execute("INSERT INTO notes (body) VALUES ('not a notification database')")
    con.close()
    gz(db, out / "synthetic" / "not-notifications" / "wpndatabase.db.gz")


def main():
    out = Path(sys.argv[1])
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        replay(work, out)
        synthetic(work, out)
        rolled_back(work, out)
        reused_handler(work, out)
        others(work, out)


if __name__ == "__main__":
    main()
