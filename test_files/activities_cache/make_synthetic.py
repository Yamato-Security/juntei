#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
# SPDX-License-Identifier: RPL-1.5
"""Write the synthetic ActivitiesCache.db test databases of test_files/activities_cache/synthetic/.

Every value is invented. The schemas are the ones Windows 10 and 11 write (from the public
DFIRArtifactMuseum databases) and the older Windows 10 1803 one; `FutureColumn` is not a real
column and stands for a column a newer build might add. Run with Python 3 and its sqlite3 module:

    python3 make_synthetic.py <output directory>

The databases are copied, with their -wal files, before the connections close, so that part of
their contents is only in the -wal file. gzip with mtime=0 keeps the outputs reproducible.
"""

import gzip
import json
import shutil
import sqlite3
import sys
import tempfile
import uuid
from base64 import b64encode
from pathlib import Path

ACTIVITY = (
    "CREATE TABLE [Activity]([Id] GUID PRIMARY KEY NOT NULL, [AppId] TEXT NOT NULL, "
    "[PackageIdHash] TEXT, [AppActivityId] TEXT, [ActivityType] INT NOT NULL, "
    "[ActivityStatus] INT NOT NULL, [ParentActivityId] GUID, [Tag] TEXT, [Group] TEXT, "
    "[MatchId] TEXT, [LastModifiedTime] DATETIME NOT NULL, [ExpirationTime] DATETIME, "
    "[Payload] BLOB, [Priority] INT, [IsLocalOnly] INT, [PlatformDeviceId] TEXT, "
    "[DdsDeviceId] TEXT, [CreatedInCloud] DATETIME, [StartTime] DATETIME, [EndTime] DATETIME, "
    "[LastModifiedOnClient] DATETIME, [GroupAppActivityId] TEXT, [ClipboardPayload] BLOB, "
    "[EnterpriseId] TEXT, [OriginalPayload] BLOB, [UserActionState] INT,[IsRead] INT,"
    "[OriginalLastModifiedOnClient] DATETIME, [GroupItems] TEXT, [LocalExpirationTime] DATETIME, "
    "[ETag] INT NOT NULL, [FutureColumn] TEXT)"
)
OPERATION = (
    "CREATE TABLE [ActivityOperation]([OperationOrder] INTEGER PRIMARY KEY ASC NOT NULL, "
    "[Id] GUID NOT NULL, [OperationType] INT NOT NULL, [AppId] TEXT NOT NULL, "
    "[PackageIdHash] TEXT, [AppActivityId] TEXT, [ActivityType] INT NOT NULL, "
    "[ParentActivityId] GUID, [Tag] TEXT, [Group] TEXT, [MatchId] TEXT, "
    "[LastModifiedTime] DATETIME NOT NULL, [ExpirationTime] DATETIME, [Payload] BLOB, "
    "[Priority] INT, [CreatedTime] DATETIME, [OperationExpirationTime] DATETIME,"
    "[PlatformDeviceId] TEXT, [DdsDeviceId] TEXT, [CreatedInCloud] DATETIME, "
    "[StartTime] DATETIME NOT NULL, [EndTime] DATETIME, [LastModifiedOnClient] DATETIME NOT NULL, "
    "[CorrelationVector] TEXT, [GroupAppActivityId] TEXT, [ClipboardPayload] BLOB, "
    "[EnterpriseId] TEXT, [UserActionState] INT,[IsRead] INT,[OriginalPayload] BLOB, "
    "[OriginalLastModifiedOnClient] DATETIME, [UploadAllowedByPolicy] INT NOT NULL DEFAULT 1, "
    "[PatchFields] BLOB, [GroupItems] TEXT, [ThrottleReleaseTime] DATETIME, [ETag] INT NOT NULL)"
)
PACKAGE = (
    "CREATE TABLE [Activity_PackageId]([ActivityId] GUID NOT NULL, [Platform] TEXT NOT NULL "
    "COLLATE NOCASE, [PackageName] TEXT NOT NULL COLLATE NOCASE, [ExpirationTime] DATETIME NOT NULL)"
)
OTHERS = [
    "CREATE TABLE [AppSettings]([AppId] TEXT PRIMARY KEY NOT NULL, [SettingsPropertyBag] BLOB, "
    "[AppTitle] TEXT, [Logo4141] TEXT)",
    "CREATE TABLE [ManualSequence]([Key] TEXT PRIMARY KEY NOT NULL, [Value] INT NOT NULL)",
    "CREATE TABLE [Metadata]([Key] TEXT PRIMARY KEY NOT NULL, [Value] TEXT)",
]

# Windows 10 1803: no DdsDeviceId, UserActionState, IsRead, GroupItems, LocalExpirationTime;
# ActivityOperation has Attachments (as plaso's first schema lists it)
ACTIVITY_1803 = (
    "CREATE TABLE [Activity]([Id] GUID PRIMARY KEY NOT NULL, [AppId] TEXT NOT NULL, "
    "[PackageIdHash] TEXT, [AppActivityId] TEXT, [ActivityType] INT NOT NULL, "
    "[ActivityStatus] INT NOT NULL, [ParentActivityId] GUID, [Tag] TEXT, [Group] TEXT, "
    "[MatchId] TEXT, [LastModifiedTime] DATETIME NOT NULL, [ExpirationTime] DATETIME, "
    "[Payload] BLOB, [Priority] INT, [IsLocalOnly] INT, [PlatformDeviceId] TEXT, "
    "[CreatedInCloud] DATETIME, [StartTime] DATETIME, [EndTime] DATETIME, "
    "[LastModifiedOnClient] DATETIME, [GroupAppActivityId] TEXT, [ClipboardPayload] BLOB, "
    "[EnterpriseId] TEXT, [OriginalPayload] BLOB, [OriginalLastModifiedOnClient] DATETIME, "
    "[ETag] INT NOT NULL)"
)
OPERATION_1803 = (
    "CREATE TABLE [ActivityOperation]([OperationOrder] INTEGER PRIMARY KEY ASC NOT NULL, "
    "[Id] GUID NOT NULL, [OperationType] INT NOT NULL, [AppId] TEXT NOT NULL, "
    "[PackageIdHash] TEXT, [AppActivityId] TEXT, [ActivityType] INT NOT NULL, "
    "[ParentActivityId] GUID, [Tag] TEXT, [Group] TEXT, [MatchId] TEXT, "
    "[LastModifiedTime] DATETIME NOT NULL, [ExpirationTime] DATETIME, [Payload] BLOB, "
    "[Priority] INT, [CreatedTime] DATETIME, [Attachments] TEXT, [PlatformDeviceId] TEXT, "
    "[CreatedInCloud] DATETIME, [StartTime] DATETIME NOT NULL, [EndTime] DATETIME, "
    "[LastModifiedOnClient] DATETIME NOT NULL, [CorrelationVector] TEXT, "
    "[GroupAppActivityId] TEXT, [ClipboardPayload] BLOB, [EnterpriseId] TEXT, "
    "[OriginalPayload] BLOB, [OriginalLastModifiedOnClient] DATETIME, [ETag] INT NOT NULL)"
)
ASSET_CACHE_1803 = (
    "CREATE TABLE [ActivityAssetCache]([ResourceId] INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, "
    "[AppId] TEXT NOT NULL, [AssetHash] TEXT NOT NULL, [TimeToLive] DATETIME NOT NULL, "
    "[AssetUri] TEXT, [AssetId] TEXT, [AssetKey] TEXT, [Contents] BLOB)"
)

T0 = 1767261600  # 2026-01-01T10:00:00Z
DEVICE = "c3ludGhldGljLWRldmljZS0x"  # this computer
OTHER_DEVICE = "c3ludGhldGljLWRldmljZS0y"  # another device of the same account
WORD = r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Microsoft Office\root\Office16\WINWORD.EXE"
NOTEPAD = r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe"


def guid(text):
    """The 16 bytes Windows stores for a GUID (the first three fields little-endian)."""
    return uuid.UUID(text).bytes_le


def app_id(*entries):
    return json.dumps(
        [{"application": a, "platform": p} for p, a in entries], separators=(",", ":")
    )


def payload(**fields):
    return json.dumps(fields, separators=(",", ":")).encode()


def gz(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    with open(source, "rb") as src, open(target, "wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as out:
            shutil.copyfileobj(src, out)


def snapshot(db, directory, out):
    """Copy the database and its -wal file while the connection is still open."""
    for suffix in ["", "-wal"]:
        path = Path(str(db) + suffix)
        if path.exists() and (suffix == "" or path.stat().st_size > 0):
            gz(path, out / directory / (path.name + ".gz"))


def activity(con, **row):
    defaults = dict(
        AppId=app_id(("packageId", ""), ("alternateId", "")), PackageIdHash="aGFzaA==",
        AppActivityId=None, ActivityStatus=1, ParentActivityId=bytes(16), Tag=None,
        Group=None, MatchId=None, ExpirationTime=None, Payload=None, Priority=3, IsLocalOnly=0,
        PlatformDeviceId=DEVICE, DdsDeviceId=None, CreatedInCloud=0, EndTime=0,
        GroupAppActivityId="", ClipboardPayload=None, EnterpriseId="", OriginalPayload=None,
        UserActionState=0, IsRead=0, OriginalLastModifiedOnClient=None, GroupItems="",
        LocalExpirationTime=0, FutureColumn=None,
    )
    defaults.update(row)
    defaults.setdefault("LastModifiedTime", defaults["StartTime"])
    defaults.setdefault("LastModifiedOnClient", defaults["StartTime"])
    columns = ", ".join(f"[{k}]" for k in defaults)
    marks = ", ".join("?" for _ in defaults)
    con.execute(f"INSERT INTO Activity ({columns}) VALUES ({marks})", list(defaults.values()))


def operation(con, **row):
    defaults = dict(
        AppId=app_id(("packageId", ""), ("alternateId", "")), PackageIdHash="aGFzaA==",
        AppActivityId=None, ParentActivityId=bytes(16), Tag=None, Group=None, MatchId=None,
        ExpirationTime=None, Payload=None, Priority=3, PlatformDeviceId=DEVICE,
        DdsDeviceId=None, CreatedInCloud=0, EndTime=0, CorrelationVector=None,
        GroupAppActivityId="", ClipboardPayload=None, EnterpriseId="", UserActionState=0,
        IsRead=0, OriginalPayload=None, OriginalLastModifiedOnClient=None,
        UploadAllowedByPolicy=1, PatchFields=None, GroupItems="", ThrottleReleaseTime=None,
    )
    defaults.update(row)
    defaults.setdefault("LastModifiedTime", defaults["StartTime"])
    defaults.setdefault("LastModifiedOnClient", defaults["StartTime"])
    columns = ", ".join(f"[{k}]" for k in defaults)
    marks = ", ".join("?" for _ in defaults)
    con.execute(
        f"INSERT INTO ActivityOperation ({columns}) VALUES ({marks})", list(defaults.values())
    )


def packages(con, activity_id, expiration, *entries):
    for platform, name in entries:
        con.execute(
            "INSERT INTO Activity_PackageId VALUES (?, ?, ?, ?)",
            (activity_id, platform, name, expiration),
        )


def windows10(work, out):
    """`windows10/`: every activity type the tests decode, pending operations, deleted rows,
    and changes in the -wal file only."""
    db = work / "w10" / "ActivitiesCache.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("PRAGMA page_size=4096")
    con.execute("PRAGMA secure_delete=OFF")
    con.execute("PRAGMA journal_mode=WAL")
    con.execute("PRAGMA wal_autocheckpoint=0")
    for sql in [ACTIVITY, OPERATION, PACKAGE, *OTHERS]:
        con.execute(sql)
    con.execute("INSERT INTO ManualSequence VALUES ('Activity', 9)")
    con.execute("INSERT INTO Metadata VALUES ('DatabaseInstanceId', '4242')")
    word = guid("11111111-2222-3333-4444-555555555555")
    open_doc = dict(
        Id=word, ActivityType=5, StartTime=T0, ExpirationTime=T0 + 30 * 86400, ETag=1,
        AppId=app_id(("windows_win32", WORD), ("packageId", WORD), ("alternateId", "")),
        AppActivityId="ECB32AF3-1440-4086-94E3-5311F97F89C4",
        Payload=payload(
            displayText="report.docx", activationUri="ms-shellactivity:",
            appDisplayName="Word", description=r"C:\Users\alice\Documents\report.docx",
            contentUri="file:///C:/Users/alice/Documents/report.docx?VolumeId={0F8B6D2A-1C3E-4A5B-9D7E-112233445566}&ObjectId={AABBCCDD-EEFF-0011-2233-445566778899}&KnownFolderId=Documents&KnownFolderLength=26",
            backgroundColor="black",
        ),
    )
    activity(con, **open_doc)
    packages(con, word, T0 + 30 * 86400, ("windows_win32", WORD.lower()), ("packageid", WORD.lower()), ("host", ""))
    in_use = guid("22222222-3333-4444-5555-666666666666")
    activity(
        con, Id=in_use, ActivityType=6, StartTime=T0 + 5, EndTime=T0 + 125,
        ExpirationTime=T0 + 30 * 86400, ETag=2, ParentActivityId=word,
        AppId=app_id(("windows_win32", WORD), ("packageId", WORD), ("alternateId", "")),
        AppActivityId="ECB32AF3-1440-4086-94E3-5311F97F89C4",
        Payload=payload(
            type="UserEngaged", reportingApp="ShellActivityMonitor", activeDurationSeconds=42,
            shellContentDescription={"MergedGap": 600, "ActivityEngagementFlags": 1},
            userTimezone="Asia/Tokyo",
        ),
        DdsDeviceId="ZGRzLWRldmljZQ==",
    )
    packages(con, in_use, T0 + 30 * 86400, ("windows_win32", WORD.lower()), ("host", ""))
    clip = guid("33333333-4444-5555-6666-777777777777")
    activity(
        con, Id=clip, ActivityType=10, StartTime=T0 + 60, ExpirationTime=T0 + 3600, ETag=3,
        AppId=app_id(("windows_win32", NOTEPAD), ("packageId", NOTEPAD), ("alternateId", "")),
        PlatformDeviceId=OTHER_DEVICE, CreatedInCloud=T0 + 61, IsLocalOnly=0,
        Payload=payload(gdprType="ProductAndServiceUsage"),
        ClipboardPayload=json.dumps(
            [{"content": b64encode("synthetic clipboard text \u3042".encode()).decode(),
              "formatName": "Text"}]
        ).encode(),
        OriginalLastModifiedOnClient=T0 + 59,
    )
    copy = guid("44444444-5555-6666-7777-888888888888")
    activity(
        con, Id=copy, ActivityType=16, StartTime=T0 + 70, EndTime=T0 + 70, Group="Copy",
        ParentActivityId=in_use, ExpirationTime=T0 + 7 * 86400, ETag=4, Priority=1,
        AppId=app_id(("windows_win32", WORD), ("packageId", WORD), ("alternateId", "")),
        Payload=payload(gdprType="ProductAndServiceUsage", clipboardDataId="{0A0B0C0D-0000-1111-2222-333344445555}"),
        IsLocalOnly=1,
    )
    odd = guid("55555555-6666-7777-8888-999999999999")
    activity(
        con, Id=odd, ActivityType=99, ActivityStatus=3, StartTime=T0 + 80,
        ExpirationTime=-5, ETag=5, Payload=b"{broken", FutureColumn="kept as stored",
        AppId=app_id(("x_exe_path", r"C:\Tools\tool.exe"), ("packageId", ""), ("alternateId", "")),
    )
    # A deleted activity and its package rows: freed, not overwritten
    gone = guid("66666666-7777-8888-9999-aaaaaaaaaaaa")
    activity(
        con, Id=gone, ActivityType=5, StartTime=T0 + 90, ExpirationTime=T0 + 30 * 86400,
        ETag=6, AppId=app_id(("windows_win32", NOTEPAD), ("packageId", NOTEPAD), ("alternateId", "")),
        Payload=payload(displayText="secret.txt", appDisplayName="Notepad",
                        description=r"C:\Users\alice\Desktop\secret.txt"),
    )
    packages(con, gone, T0 + 30 * 86400, ("windows_win32", NOTEPAD.lower()), ("host", ""))
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    # Only in the -wal file from here on
    con.execute("DELETE FROM Activity WHERE Id = ?", (gone,))
    con.execute("DELETE FROM Activity_PackageId WHERE ActivityId = ?", (gone,))
    operation(
        con, Id=word, OperationType=1, ActivityType=5, StartTime=T0, ETag=1,
        AppId=open_doc["AppId"], Payload=open_doc["Payload"], CreatedTime=T0 + 1,
        OperationExpirationTime=T0 + 86400, CorrelationVector="c3ludGg.1",
        ThrottleReleaseTime=T0 + 300,
    )
    operation(
        con, Id=gone, OperationType=3, ActivityType=5, StartTime=T0 + 90, ETag=7,
        CreatedTime=T0 + 95, OperationExpirationTime=T0 + 86400,
    )
    # An uploaded (deleted) operation
    operation(
        con, Id=in_use, OperationType=2, ActivityType=6, StartTime=T0 + 5, EndTime=T0 + 125,
        ETag=8, CreatedTime=T0 + 126, OperationExpirationTime=T0 + 86400,
        CorrelationVector="dXBsb2FkZWQ.2",
    )
    con.execute("DELETE FROM ActivityOperation WHERE ETag = 8")
    con.execute("UPDATE ManualSequence SET Value = 8 WHERE Key = 'Activity'")
    snapshot(db, "windows10", out)
    con.close()


def rolled_back(work, out):
    """Capture uncommitted cells in a WAL before rolling back the whole transaction."""
    db = work / "rollback" / "ActivitiesCache.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.executescript("""
        PRAGMA page_size=4096;
        PRAGMA journal_mode=WAL;
        PRAGMA wal_autocheckpoint=0;
        PRAGMA cache_size=2;
        PRAGMA cache_spill=1;
    """)
    for sql in [ACTIVITY, OPERATION, PACKAGE, "CREATE TABLE Other (value BLOB)"]:
        con.execute(sql)
    con.execute("ALTER TABLE Activity ADD COLUMN UnknownEventTime TEXT")
    current = guid("11111111-2222-3333-4444-555555555555")
    pending = guid("bbbbbbbb-0000-1111-2222-aaaaaaaaaaaa")
    activity(con, Id=current, ActivityType=10, StartTime=T0, ETag=1,
             UnknownEventTime="2024-12-31T22:30:00Z",
             ClipboardPayload=json.dumps([{
                 "formatName": "UnicodeText",
                 "content": b64encode("あいうえお".encode("utf-16le")).decode(),
             }]).encode())
    operation(con, Id=pending, ActivityType=5, OperationType=1, StartTime=T0, ETag=2)
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    con.execute("BEGIN")
    activity(con, Id=pending, ActivityType=5, StartTime=T0+60, ETag=3,
             Payload=payload(displayText="never-committed.txt"))
    operation(con, Id=pending, ActivityType=5, OperationType=2, StartTime=T0+60, ETag=4)
    packages(con, pending, T0+3600, ("windows_win32", "uncommitted.exe"))
    # Force dirty pages to disk without a commit marker.
    con.executemany("INSERT INTO Other VALUES (zeroblob(?))", [(1024,)] * 32)
    reader = sqlite3.connect(db)
    for table in ["Activity", "ActivityOperation", "Activity_PackageId"]:
        assert reader.execute(f"SELECT count(*) FROM {table}").fetchone()[0] == (0 if table == "Activity_PackageId" else 1)
    reader.close()
    snapshot(db, "rollback", out)
    con.rollback()
    assert con.execute("SELECT ETag FROM Activity").fetchall() == [(1,)]
    assert con.execute("SELECT ETag FROM ActivityOperation").fetchall() == [(2,)]
    con.close()


def windows10_1803(work, out):
    """`windows10-1803/`: the first schema, with fewer columns and ActivityAssetCache."""
    db = work / "w1803" / "ActivitiesCache.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("PRAGMA page_size=4096")
    for sql in [ACTIVITY_1803, OPERATION_1803, PACKAGE, ASSET_CACHE_1803, *OTHERS]:
        con.execute(sql)
    old = guid("77777777-8888-9999-aaaa-bbbbbbbbbbbb")
    con.execute(
        "INSERT INTO Activity VALUES (?, ?, 'aGFzaA==', NULL, 5, 1, ?, NULL, NULL, NULL, ?, ?, ?, "
        "3, 0, ?, 0, ?, 0, ?, '', NULL, '', NULL, NULL, 1)",
        (old, app_id(("windows_universal", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
                     ("packageId", "Microsoft.WindowsCalculator_8wekyb3d8bbwe")),
         bytes(16), T0 - 86400, T0 + 29 * 86400,
         payload(displayText="Calculator", appDisplayName="Calculator",
                 activationUri="ms-shellactivity:"),
         DEVICE, T0 - 86400, T0 - 86400),
    )
    con.execute(
        "INSERT INTO ActivityOperation VALUES (1, ?, 1, ?, 'aGFzaA==', NULL, 5, ?, NULL, NULL, "
        "NULL, ?, ?, NULL, 3, ?, '[]', ?, 0, ?, 0, ?, 'b2xk.1', '', NULL, '', NULL, NULL, 1)",
        (old, app_id(("windows_universal", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App")),
         bytes(16), T0 - 86400, T0 + 29 * 86400, T0 - 86399, DEVICE, T0 - 86400, T0 - 86400),
    )
    packages(con, old, T0 + 29 * 86400,
             ("windows_universal", "microsoft.windowscalculator_8wekyb3d8bbwe!app"), ("host", ""))
    con.close()
    gz(db, out / "windows10-1803" / "ActivitiesCache.db.gz")


def damaged(work, out):
    """`activity-only/`: an Activity table without StartTime and no other table.
    `not-timeline/`: an SQLite database of another program under the same name."""
    db = work / "only" / "ActivitiesCache.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute(
        "CREATE TABLE [Activity]([Id] GUID PRIMARY KEY NOT NULL, [AppId] TEXT NOT NULL, "
        "[ActivityType] INT NOT NULL, [LastModifiedTime] DATETIME NOT NULL, [Payload] BLOB, "
        "[ETag] INT NOT NULL)"
    )
    con.execute(
        "INSERT INTO Activity VALUES (?, ?, 6, ?, ?, 1)",
        (guid("88888888-9999-aaaa-bbbb-cccccccccccc"),
         app_id(("windows_win32", NOTEPAD)), T0 + 200,
         payload(type="UserEngaged", activeDurationSeconds=7)),
    )
    con.close()
    gz(db, out / "activity-only" / "ActivitiesCache.db.gz")
    db = work / "other" / "ActivitiesCache.db"
    db.parent.mkdir()
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)")
    con.execute("INSERT INTO notes (body) VALUES ('not a Timeline database')")
    con.close()
    gz(db, out / "not-timeline" / "ActivitiesCache.db.gz")


def main():
    out = Path(sys.argv[1])
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        windows10(work, out)
        windows10_1803(work, out)
        rolled_back(work, out)
        damaged(work, out)


if __name__ == "__main__":
    main()
