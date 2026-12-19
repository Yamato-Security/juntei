"""Make the synthetic Windows 11 22H2+ Windows Search pair with write-ahead logs.

The tables are created with the statements Windows writes (as in the DFIRArtifactMuseum pair
beside this folder); every value is made up. Part of the content is committed to each database
file, the rest only to its -wal file, which is copied while the connection is still open, before
SQLite checkpoints it at close.

Usage: python3 -I gen.py <empty output directory>
Writes Windows.db, Windows.db-wal, Windows-gather.db and Windows-gather.db-wal there.
"""

import datetime
import shutil
import sqlite3
import struct
import sys
import uuid
from pathlib import Path

out = Path(sys.argv[1])
work = out / "work"
work.mkdir(parents=True)

EPOCH = datetime.datetime(1601, 1, 1, tzinfo=datetime.timezone.utc)


def ticks(text):
    """FILETIME ticks of an RFC 3339 UTC time with up to seven fractional digits."""
    whole, _, frac = text.rstrip("Z").partition(".")
    dt = datetime.datetime.strptime(whole, "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone.utc)
    return (dt - EPOCH) // datetime.timedelta(seconds=1) * 10_000_000 + int((frac + "0000000")[:7])


def le(text):
    return struct.pack("<Q", ticks(text))


def utf16(*strings):
    return "\0".join(strings).encode("utf-16-le")


def collation(a, b):
    return (a.lower() > b.lower()) - (a.lower() < b.lower())


# --- Windows.db --------------------------------------------------------------------------------
METADATA = [
    # Id, UniqueKey, Name, PropertyId, VariantType, StorageType, MaxSize, Flags (as Windows writes them)
    (13, "4434-System_IsFolder", "System.IsFolder", 4434, 11, 8, None, 54),
    (26, "4630F-System_Search_GatherTime", "System.Search.GatherTime", 4630, 64, 12, 8, 58),
    (33, "4447-System_ItemPathDisplay", "System.ItemPathDisplay", 4447, 31, 11, 65536, 51),
    (39, "33-System_ItemUrl", "System.ItemUrl", 33, 31, 11, 65536, 51),
    (93, "4396-System_FileOwner", "System.FileOwner", 4396, 31, 11, 256, 55),
    (297, "4105-System_Activity_AppDisplayName", "System.Activity.AppDisplayName", 4105, 31, 11, 512, 55),
    (311, "4112-System_Activity_ContentUri", "System.Activity.ContentUri", 4112, 31, 11, 2048, 54),
    (315, "4115-System_Activity_DisplayText", "System.Activity.DisplayText", 4115, 31, 11, 512, 55),
    (324, "4121-System_ActivityHistory_ActiveDuration", "System.ActivityHistory.ActiveDuration", 4121, 21, 12, 8, 22),
    (341, "4130-System_ActivityHistory_EndTime", "System.ActivityHistory.EndTime", 4130, 21, 12, 8, 22),
    (342, "4456-System_Kind", "System.Kind", 4456, 65, 13, 10240, 119),
    (346, "4139-System_ActivityHistory_StartTime", "System.ActivityHistory.StartTime", 4139, 21, 12, 8, 22),
    (360, "4702-System_VolumeId", "System.VolumeId", 4702, 72, 9, None, 54),
    (376, "4636-System_Search_Store", "System.Search.Store", 4636, 31, 11, 512, 55),
    (436, "13F-System_Size", "System.Size", 13, 21, 12, 8, 58),
    (438, "14F-System_FileAttributes", "System.FileAttributes", 14, 19, 4, None, 26),
    (441, "15F-System_DateModified", "System.DateModified", 15, 64, 12, 8, 58),
    (445, "16F-System_DateCreated", "System.DateCreated", 16, 64, 12, 8, 26),
    (449, "17F-System_DateAccessed", "System.DateAccessed", 17, 64, 12, 8, 26),
    (462, "4442-System_ItemName", "System.ItemName", 4442, 31, 11, 520, 50),
    (557, "4184-System_ComputerName", "System.ComputerName", 4184, 31, 11, 512, 54),
    (567, "4450-System_ItemType", "System.ItemType", 4450, 31, 11, 512, 51),
]

VOLUME = uuid.UUID("{7CD62469-58D0-3743-8E3E-954A5CC57C23}").bytes_le

COMMITTED = {
    1: {
        33: "C:\\Users\\alice\\Documents",
        39: "file:C:/Users/alice/Documents",
        462: "Documents",
        13: 1,
        567: "Directory",
        342: utf16("folder"),
        376: "file",
        438: 17,
        441: le("2024-03-01T09:00:00.1234567Z"),
        445: le("2024-02-01T08:00:00Z"),
        26: le("2024-03-01T09:05:00Z"),
        360: VOLUME,
    },
}

LOGGED = {
    # An activity of the timeline that Windows Search indexed: its times are 64-bit integers
    2: {
        39: "activityhistory://{S-1-5-21-1000-2000-3000-1001}/notepad-notes",
        567: "ActivityHistoryItem",
        376: "activityhistory",
        297: "Notepad",
        315: "notes.txt",
        311: "file:///C:/Users/alice/Documents/notes.txt",
        346: le("2024-03-02T10:00:00Z"),
        341: le("2024-03-02T10:30:00Z"),
        324: struct.pack("<Q", 18_000_000_000),
        26: le("2024-03-02T10:31:00Z"),
    },
    # A file whose values don't all fit their types
    4: {
        33: "C:\\Users\\alice\\Documents\\report.txt",
        39: "file:C:/Users/alice/Documents/report.txt",
        462: "report.txt",
        13: 0,
        567: ".txt",
        342: utf16("document"),
        376: "file",
        436: struct.pack("<Q", 1234),
        438: 32,
        93: "WIN11\\alice",
        557: "WIN11",
        # big-endian, unlike the rest of the index
        441: struct.pack(">Q", ticks("2024-03-03T11:00:00Z")),
        445: le("2024-03-03T10:59:59Z"),
        # three bytes: no FILETIME
        449: bytes([1, 2, 3]),
        26: le("2024-03-03T11:01:00Z"),
        # a column the metadata table doesn't name
        9999: b"\xde\xad\xbe\xef",
    },
}

store = work / "Windows.db"
con = sqlite3.connect(store)
con.executescript(
    """
CREATE TABLE SystemIndex_1_PropertyStore_Metadata (Id INTEGER PRIMARY KEY, UniqueKey TEXT NOT NULL UNIQUE, Name TEXT NOT NULL, PropertyId INTEGER NOT NULL, VariantType INTEGER NOT NULL, StorageType INTEGER NOT NULL, MaxSize INTEGER, Flags INTEGER NOT NULL);
CREATE TABLE SystemIndex_1_PropertyStore (WorkId INTEGER NOT NULL, ColumnId INTEGER NOT NULL, Value BLOB NOT NULL, PRIMARY KEY (WorkId, ColumnId)) WITHOUT ROWID;
"""
)
con.executemany("INSERT INTO SystemIndex_1_PropertyStore_Metadata VALUES (?, ?, ?, ?, ?, ?, ?, ?)", METADATA)


def put(con, items):
    for work_id, values in items.items():
        con.executemany(
            "INSERT INTO SystemIndex_1_PropertyStore VALUES (?, ?, ?)",
            [(work_id, column, value) for column, value in values.items()],
        )


put(con, COMMITTED)
con.commit()

# --- Windows-gather.db -------------------------------------------------------------------------
gather = work / "Windows-gather.db"
gcon = sqlite3.connect(gather)
gcon.create_collation("UNICODE_en-US_LINGUISTIC_IGNORECASE", collation)
gcon.executescript(
    """
CREATE TABLE SystemIndex_GthrAppOwner (OwnerId UNSIGNEDLONG_INTEGER NOT NULL, UserSid TEXT_TEXT(64) NOT NULL, AppUserModelId LONGTEXT_TEXT(130) NOT NULL, PRIMARY KEY (OwnerId ASC)) WITHOUT ROWID;
CREATE TABLE SystemIndex_Gthr (ScopeID UNSIGNEDLONG_INTEGER NOT NULL, FileName LONGTEXT_TEXT(512) DEFAULT NULL, DocumentID UNSIGNEDLONG_INTEGER NOT NULL, SDID UNSIGNEDLONG_INTEGER DEFAULT NULL, UserData LONGBINARY_BLOB(26214400) DEFAULT NULL, AppOwnerId UNSIGNEDLONG_INTEGER DEFAULT NULL, LastModified BINARY_BLOB(8) DEFAULT NULL, RequiredSIDs BINARY_MULTI_BLOB(68) DEFAULT NULL, DeletedCount LONG_INTEGER DEFAULT NULL, TransactionFlags LONG_INTEGER DEFAULT NULL, TransactionExtendedFlags LONG_INTEGER DEFAULT NULL, CrawlNumberCrawled LONG_INTEGER DEFAULT NULL, StartAddressIdentifier UNSIGNEDSHORT_INTEGER DEFAULT NULL, Priority UNSIGNEDBYTE_INTEGER DEFAULT NULL, RunTime UNSIGNEDLONG_INTEGER DEFAULT NULL, FailureUpdateAttempts UNSIGNEDBYTE_INTEGER DEFAULT NULL, ClientID UNSIGNEDLONG_INTEGER DEFAULT NULL, LastRequestedRunTime UNSIGNEDLONG_INTEGER DEFAULT NULL, StorageProviderId LONGTEXT_TEXT(130) DEFAULT NULL, CalculatedPropertyFlags UNSIGNEDLONG_INTEGER DEFAULT NULL, PRIMARY KEY (ScopeID ASC, FileName COLLATE "UNICODE_en-US_LINGUISTIC_IGNORECASE" ASC)) WITHOUT ROWID;
CREATE INDEX SystemIndex_Gthr_indexDocID ON SystemIndex_Gthr (DocumentID ASC);
CREATE TABLE SystemIndex_GthrPth (Scope UNSIGNEDLONG_INTEGER DEFAULT NULL, Parent UNSIGNEDLONG_INTEGER DEFAULT NULL, Name LONGTEXT_TEXT(1000) DEFAULT NULL, PRIMARY KEY (Scope ASC)) WITHOUT ROWID;
"""
)
gcon.executemany(
    "INSERT INTO SystemIndex_GthrPth VALUES (?, ?, ?)",
    [(2, 1, "file:"), (3, 2, "C:"), (4, 3, "/"), (5, 4, "Users/"), (6, 5, "alice/"),
     (7, 6, "Documents/"), (8, 1, "activityhistory:"), (9, 8, "//")],
)


def gthr(gcon, rows):
    gcon.executemany(
        "INSERT INTO SystemIndex_Gthr (ScopeID, FileName, DocumentID, SDID, LastModified, DeletedCount,"
        " TransactionFlags, CrawlNumberCrawled, StartAddressIdentifier, Priority) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        rows,
    )


# DocumentID 1: TransactionFlags with the top bit set, as Windows writes them
gthr(gcon, [(6, "Documents", 1, 11, le("2024-03-01T09:00:00.1234568Z"), None, 2151680358, 1, 1, None)])
gcon.commit()

# --- what only the logs hold -------------------------------------------------------------------
for c in (con, gcon):
    assert c.execute("PRAGMA journal_mode=WAL").fetchone()[0] == "wal"
    c.execute("PRAGMA wal_autocheckpoint=0")
put(con, LOGGED)
con.commit()
gthr(
    gcon,
    [
        (9, "{S-1-5-21-1000-2000-3000-1001}/notepad-notes", 2, 12, le("2024-03-02T10:30:00Z"), None, 16777568, 2, 3, None),
        (7, "report.txt", 4, 13, le("2024-03-03T11:00:00Z"), None, 2415919461, 2, 1, 40),
        # known to the gatherer only: removed before its properties were stored
        (7, "deleted.txt", 3, 13, le("2024-03-03T09:00:00Z"), 1, 16777568, None, 1, None),
    ],
)
gcon.commit()

for name in ("Windows.db", "Windows.db-wal", "Windows-gather.db", "Windows-gather.db-wal"):
    shutil.copyfile(work / name, out / name)
con.close()
gcon.close()
shutil.rmtree(work)
