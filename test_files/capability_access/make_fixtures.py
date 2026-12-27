#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
# SPDX-License-Identifier: RPL-1.5
"""Write the Capability Access Manager test databases of test_files/capability_access/.

The table definitions are the ones Windows 11 build 26300 writes (user_version 1538), copied from
a lab VM's CapabilityAccessManager.db and CapabilityConsentStorage.db, and the older ones without
Context, BinaryName and PackagedGlobalPromptHistory (user_version 1537). Run with Python 3 and
its sqlite3 module:

    python3 make_fixtures.py <output directory>

`vm/` holds the rows the lab VM wrote while a PowerShell script and a small test program asked
for the location (see README.md), with the VM's SID replaced; `synthetic/` holds invented rows.
The databases are copied, with their -wal files, before the connections close, so that the rows
written after the last checkpoint are only in the -wal file, as on a running system. gzip with
mtime=0 keeps the outputs reproducible; SQLite picks new random WAL salts on every run.
"""

import gzip
import shutil
import sqlite3
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

USAGE_SCHEMA = [
    "CREATE TABLE NonPackagedUsageHistory(ID INTEGER PRIMARY KEY NOT NULL,LastUsedTimeStart "
    "INTEGER NOT NULL,LastUsedTimeStop INTEGER NOT NULL,AccessBlocked INTEGER NOT NULL,Capability "
    "INTEGER NOT NULL,FileID INTEGER NOT NULL,ProgramID INTEGER NOT NULL,BinaryFullPath INTEGER "
    "NOT NULL,UserSid INTEGER NOT NULL,AppName INTEGER NOT NULL,ServiceName INTEGER NOT NULL "
    "DEFAULT '0',AccessGUID INTEGER NOT NULL,Label INTEGER NOT NULL,Context INTEGER NOT NULL "
    "DEFAULT '0')",
    "CREATE TABLE PackagedUsageHistory(ID INTEGER PRIMARY KEY NOT NULL,LastUsedTimeStart INTEGER "
    "NOT NULL,LastUsedTimeStop INTEGER NOT NULL,AccessBlocked INTEGER NOT NULL,Capability INTEGER "
    "NOT NULL,PackageFamilyName INTEGER NOT NULL,UserSid INTEGER NOT NULL,AccessGUID INTEGER NOT "
    "NULL,Label INTEGER NOT NULL,AppName INTEGER NOT NULL,Context INTEGER NOT NULL DEFAULT '0')",
    "CREATE TABLE NonPackagedIdentityRelationship(ID INTEGER PRIMARY KEY NOT NULL,BinaryFullPath "
    "INTEGER NOT NULL,FileID INTEGER NOT NULL,ProgramID INTEGER NOT NULL,LastObservedTime INTEGER "
    "NOT NULL)",
    "CREATE TABLE NonPackagedGlobalPromptHistory(ID INTEGER PRIMARY KEY NOT NULL,ShownTime INTEGER "
    "NOT NULL,Capability INTEGER NOT NULL,FileID INTEGER NOT NULL,ProgramID INTEGER NOT NULL,"
    "UserSid INTEGER NOT NULL,BinaryName INTEGER DEFAULT 0)",
    "CREATE TABLE PackagedGlobalPromptHistory(ID INTEGER PRIMARY KEY NOT NULL,Capability INTEGER "
    "NOT NULL,UserSid INTEGER NOT NULL,PackageFamilyName INTEGER NOT NULL)",
] + [
    f"CREATE TABLE {name}(ID INTEGER PRIMARY KEY NOT NULL,StringValue TEXT COLLATE NOCASE NOT NULL)"
    for name in ["Capabilities", "PackageFamilyNames", "BinaryFullPaths", "Users", "FileIDs",
                 "ProgramIDs", "AccessGUIDs", "AppNames", "ServiceNames", "BinaryNames"]
]

# user_version 1537: no Context columns, no BinaryName, no PackagedGlobalPromptHistory or
# BinaryNames table.
USAGE_SCHEMA_1537 = [
    USAGE_SCHEMA[0].replace(",Context INTEGER NOT NULL DEFAULT '0')", ")"),
    USAGE_SCHEMA[1].replace(",Context INTEGER NOT NULL DEFAULT '0')", ")"),
    USAGE_SCHEMA[2],
    USAGE_SCHEMA[3].replace(",BinaryName INTEGER DEFAULT 0)", ")"),
] + [sql for sql in USAGE_SCHEMA[5:] if "BinaryNames" not in sql]

CONSENT_SCHEMA = [
    "CREATE TABLE MigratedUsers(User TEXT COLLATE NOCASE NOT NULL,Value INTEGER NOT NULL,"
    "PRIMARY KEY(User))",
    "CREATE TABLE SystemGlobal(Capability TEXT COLLATE NOCASE NOT NULL,Value INTEGER NOT NULL,"
    "PRIMARY KEY(Capability))",
    "CREATE TABLE UserGlobal(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT COLLATE NOCASE NOT "
    "NULL,Value INTEGER NOT NULL,PRIMARY KEY(Capability, User))",
    "CREATE TABLE ClassicGlobal(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT COLLATE NOCASE "
    "NOT NULL,Value INTEGER NOT NULL,PRIMARY KEY(Capability, User))",
    "CREATE TABLE App(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT COLLATE NOCASE NOT NULL,"
    "PackageFamily TEXT COLLATE NOCASE NOT NULL,Value INTEGER NOT NULL,PRIMARY KEY(Capability, "
    "User, PackageFamily))",
    "CREATE TABLE UserGlobalWithConsentID(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT "
    "COLLATE NOCASE NOT NULL,ConsentID TEXT COLLATE NOCASE NOT NULL,Value INTEGER NOT NULL,"
    "PRIMARY KEY(Capability, User, ConsentID))",
    "CREATE TABLE ClassicGlobalWithConsentID(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT "
    "COLLATE NOCASE NOT NULL,ConsentID TEXT COLLATE NOCASE NOT NULL,Value INTEGER NOT NULL,"
    "PRIMARY KEY(Capability, User, ConsentID))",
    "CREATE TABLE AppWithConsentID(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT COLLATE "
    "NOCASE NOT NULL,PackageFamily TEXT COLLATE NOCASE NOT NULL,ConsentID TEXT COLLATE NOCASE NOT "
    "NULL,Value INTEGER NOT NULL,PRIMARY KEY(Capability, User, PackageFamily, ConsentID))",
    "CREATE TABLE ShowGlobalPrompts(Capability TEXT COLLATE NOCASE NOT NULL,User TEXT COLLATE "
    "NOCASE NOT NULL,Value INTEGER NOT NULL,PRIMARY KEY(User, Capability))",
]

# The lab VM's user, with the machine part of its SID replaced
USER = "S-1-5-21-1000000001-1000000002-1000000003-1000"
POWERSHELL = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
PROBE = r"C:\Temp\cam-claude\camprobe.exe"
EPOCH = datetime(1601, 1, 1, tzinfo=timezone.utc)


def filetime(text):
    """A FILETIME from an ISO 8601 UTC time with up to 7 fractional digits."""
    whole, _, fraction = text.rstrip("Z").partition(".")
    seconds = datetime.fromisoformat(whole).replace(tzinfo=timezone.utc)
    ticks = int((seconds - EPOCH).total_seconds()) * 10_000_000
    return ticks + int((fraction + "0000000")[:7])


def gz(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    with open(source, "rb") as src, open(target, "wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as out:
            shutil.copyfileobj(src, out)


def snapshot(db, out):
    """Copy the database and its -wal file while the connection is still open."""
    for suffix in ["", "-wal"]:
        path = Path(str(db) + suffix)
        if path.exists() and (suffix == "" or path.stat().st_size > 0):
            gz(path, out / (path.name + ".gz"))


def create(db, schema, user_version):
    db.parent.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(db, isolation_level=None)
    con.executescript(f"""
        PRAGMA page_size=4096;
        PRAGMA user_version={user_version};
        PRAGMA journal_mode=WAL;
        PRAGMA wal_autocheckpoint=0;
        PRAGMA secure_delete=OFF;
    """)
    for sql in schema:
        con.execute(sql)
    return con


def strings(con, table, rows):
    con.executemany(f"INSERT INTO {table}(ID, StringValue) VALUES (?, ?)", rows)


def usage(con, row_id, start, stop, capability, binary, user, app, file_id=0, program=0,
          blocked=0, service=0, guid=0, label=0, context=0):
    con.execute(
        "INSERT INTO NonPackagedUsageHistory VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (row_id, start, stop, blocked, capability, file_id, program, binary, user, app, service,
         guid, label, context),
    )


def packaged(con, row_id, start, stop, capability, package, user, app, blocked=0, guid=0,
             label=0, context=0):
    con.execute(
        "INSERT INTO PackagedUsageHistory VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (row_id, start, stop, blocked, capability, package, user, guid, label, app, context),
    )


def vm(work, out):
    """`vm/`: what the lab VM wrote, in the order it wrote it (one transaction per event)."""
    db = work / "vm" / "CapabilityAccessManager.db"
    con = create(db, USAGE_SCHEMA, 1538)
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    # A location request while the location service was off: no use, a prompt row with
    # ShownTime 0 (no prompt shown). BinaryNames 1 and 2 were rows written before the test.
    con.execute("BEGIN")
    strings(con, "Capabilities", [(1, "location")])
    strings(con, "Users", [(1, USER)])
    strings(con, "FileIDs", [(1, "0000d908027157e7e52f13c784d1ac5905731fb42bab")])
    strings(con, "ProgramIDs", [(1, "000613f3d64372a89910e87831d5cfdea0d700000904")])
    strings(con, "BinaryNames", [(3, "powershell.exe")])
    con.execute("INSERT INTO NonPackagedGlobalPromptHistory VALUES (1, 0, 1, 1, 1, 1, 3)")
    con.execute("COMMIT")
    # Location on: Geolocator.GetGeopositionAsync() in PowerShell (a 5-second session)
    con.execute("BEGIN")
    strings(con, "BinaryFullPaths", [(1, POWERSHELL)])
    strings(con, "AppNames", [(1, "Windows PowerShell 5.1")])
    usage(con, 1, 134428363756192148, 134428363806378236, 1, 1, 1, 1)
    con.execute("COMMIT")
    # GeoCoordinateWatcher started and stopped 25 seconds later
    usage(con, 2, 134428364604948073, 134428364857201861, 1, 1, 1, 1)
    # The test program for 8 seconds as the user, then for 6 seconds as SYSTEM (UserSid 0)
    con.execute("BEGIN")
    strings(con, "BinaryFullPaths", [(2, PROBE)])
    strings(con, "AppNames", [(2, "Juntei capability probe")])
    usage(con, 3, 134428365421498162, 134428365500754862, 1, 2, 1, 2)
    con.execute("COMMIT")
    usage(con, 4, 134428365541581040, 134428365600937713, 1, 2, 0, 2)
    # The test program while desktop programs were denied the location: no use, no prompt row
    con.execute("BEGIN")
    strings(con, "FileIDs", [(2, "0000dffd5253c70e948374df78ea517b97e085c6ae3f")])
    strings(con, "ProgramIDs", [(2, "0006b7bc45fc9dc2cb619de74a7cc19270e300000000")])
    strings(con, "BinaryNames", [(4, "camprobe.exe")])
    con.execute("COMMIT")
    snapshot(db, out / "vm")
    con.close()

    # The privacy settings of the same capabilities and apps, reduced to those rows
    db = work / "vm" / "CapabilityConsentStorage.db"
    con = create(db, CONSENT_SCHEMA, 257)
    con.executemany("INSERT INTO MigratedUsers VALUES (?, 1)", [("system",), (USER,)])
    con.executemany("INSERT INTO SystemGlobal VALUES (?, ?)", [
        ("location", 2), ("humanPresence", 2), ("microphone", 1), ("webcam", 1),
    ])
    con.executemany("INSERT INTO UserGlobal VALUES (?, ?, 1)", [
        ("webcam", USER), ("microphone", USER),
    ])
    con.executemany("INSERT INTO ClassicGlobal VALUES (?, ?, 1)", [
        ("location", USER), ("webcam", USER), ("microphone", USER),
    ])
    con.executemany("INSERT INTO App VALUES (?, ?, ?, ?)", [
        ("microphone", USER, "Microsoft.WindowsCamera_8wekyb3d8bbwe", 3),
        ("webcam", USER, "Microsoft.WindowsCamera_8wekyb3d8bbwe", 3),
        ("location", USER, "Microsoft.WindowsCamera_8wekyb3d8bbwe", 3),
        ("microphone", USER, "Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe", 3),
        ("systemAIModels", USER, "Microsoft.WindowsNotepad_8wekyb3d8bbwe", 1),
    ])
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    # Turning the location on wrote the user's row (Deny), the test set it to Allow, and
    # restoring the settings deleted it: it is left in free space of the -wal file's page.
    con.execute("INSERT INTO UserGlobal VALUES ('location', ?, 2)", (USER,))
    con.execute("UPDATE UserGlobal SET Value = 1 WHERE Capability = 'location'")
    con.execute("DELETE FROM UserGlobal WHERE Capability = 'location'")
    snapshot(db, out / "vm")
    con.close()


# Invented values from here on
T0 = filetime("2026-11-20T08:30:00.1234567Z")
MINUTE = 60 * 10_000_000
CAMERA = "Microsoft.WindowsCamera_8wekyb3d8bbwe"
RECORDER = "Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe"
MEETING = r"C:\Program Files\Contoso\Meeting\meeting.exe"
SVCHOST = r"C:\Windows\System32\svchost.exe"
ANALYST = "S-1-5-21-1000000001-1000000002-1000000003-1001"


def windows11(work, out):
    """`synthetic/windows11/`: every table, every reference, deleted and uncommitted rows."""
    db = work / "w11" / "CapabilityAccessManager.db"
    con = create(db, USAGE_SCHEMA + ["CREATE TABLE Filler(Value BLOB)"], 1538)
    con.execute("PRAGMA cache_size=2")
    con.execute("PRAGMA cache_spill=1")
    strings(con, "Capabilities", [(1, "webcam"), (2, "microphone"), (3, "location")])
    strings(con, "PackageFamilyNames", [(1, CAMERA), (2, RECORDER)])
    strings(con, "BinaryFullPaths", [(1, MEETING), (2, SVCHOST)])
    strings(con, "Users", [(1, USER), (2, "S-1-5-18"), (3, ANALYST)])
    strings(con, "FileIDs", [(1, "0000" + "ab" * 20)])
    strings(con, "ProgramIDs", [(1, "0000" + "cd" * 18 + "0000ffff")])
    strings(con, "AccessGUIDs", [(1, "{0A1B2C3D-0000-1111-2222-333344445555}")])
    strings(con, "AppNames", [(1, "Camera"), (2, "Sound Recorder"), (3, "Contoso Meeting"),
                              (4, "Host Process for Windows Services")])
    strings(con, "ServiceNames", [(1, "ContosoSensorSvc_1a2b3")])
    strings(con, "BinaryNames", [(1, "meeting.exe")])
    packaged(con, 1, T0, T0 + 2 * MINUTE, 1, 1, 1, 1, label=2)
    packaged(con, 2, T0 + 3 * MINUTE, T0 + 3 * MINUTE + 5_000_000, 2, 2, 1, 2, label=2)
    usage(con, 1, T0 + 10 * MINUTE, T0 + 55 * MINUTE, 2, 1, 1, 3, file_id=1, program=1,
          label=2, context=1)
    usage(con, 2, T0 + 11 * MINUTE, T0 + 54 * MINUTE, 1, 1, 1, 3, file_id=1, program=1,
          guid=1, label=2)
    # A use the location setting blocked: Windows writes only the stop time
    usage(con, 3, 0, T0 + 60 * MINUTE, 3, 1, 1, 3, file_id=1, program=1, blocked=1)
    # A service's use as SYSTEM
    usage(con, 4, T0 + 61 * MINUTE, T0 + 62 * MINUTE, 3, 2, 2, 4, service=1)
    con.execute("INSERT INTO NonPackagedIdentityRelationship VALUES (1, 1, 1, 1, ?)",
                (T0 + 9 * MINUTE,))
    con.execute("INSERT INTO NonPackagedGlobalPromptHistory VALUES (1, ?, 3, 1, 1, 1, 1)",
                (T0 + 59 * MINUTE,))
    con.execute("INSERT INTO PackagedGlobalPromptHistory VALUES (1, 3, 1, 1)")
    # Uses older than the history keeps, pruned: in free space only
    for row_id in (5, 6):
        usage(con, row_id, T0 - (row_id * 1440) * MINUTE, T0 - (row_id * 1440 - 3) * MINUTE,
              2, 1, 3, 3, file_id=1, program=1)
    con.execute("DELETE FROM NonPackagedUsageHistory WHERE ID IN (5, 6)")
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    # Only in the -wal file: the analyst's use, one with a reference to a missing row and
    # damaged times, and one deleted again
    usage(con, 7, T0 + 70 * MINUTE, T0 + 72 * MINUTE, 2, 1, 3, 3, file_id=1, program=1)
    usage(con, 8, T0 + 75 * MINUTE, T0 + 74 * MINUTE, 9, 1, 3, 7)
    usage(con, 9, T0 + 80 * MINUTE, T0 + 81 * MINUTE, 1, 1, 3, 3)
    con.execute("DELETE FROM NonPackagedUsageHistory WHERE ID = 9")
    usage(con, 10, "soon", T0 + 85 * MINUTE, 2, 1, 3, 3)
    # A transaction copied after a cache spill and before it committed
    con.execute("BEGIN")
    packaged(con, 3, T0 + 90 * MINUTE, T0 + 91 * MINUTE, 1, 1, 3, 1)
    con.executemany("INSERT INTO Filler VALUES (zeroblob(?))", [(1024,)] * 32)
    reader = sqlite3.connect(db)
    assert reader.execute("SELECT count(*) FROM PackagedUsageHistory").fetchone()[0] == 2
    reader.close()
    snapshot(db, out / "synthetic" / "windows11")
    con.rollback()
    con.close()

    db = work / "w11" / "CapabilityConsentStorage.db"
    con = create(db, CONSENT_SCHEMA, 257)
    con.executemany("INSERT INTO SystemGlobal VALUES (?, ?)", [("webcam", 1), ("location", 1)])
    con.executemany("INSERT INTO UserGlobal VALUES (?, ?, ?)", [
        ("webcam", USER, 1), ("location", "S-1-5-18", 2),
    ])
    con.execute("INSERT INTO ClassicGlobal VALUES ('microphone', ?, 2)", (ANALYST,))
    con.executemany("INSERT INTO App VALUES (?, ?, ?, ?)", [
        ("webcam", USER, CAMERA, 1), ("microphone", USER, RECORDER, 0),
    ])
    con.execute("INSERT INTO UserGlobalWithConsentID VALUES ('systemAIModels', ?, "
                "'{11111111-2222-3333-4444-555555555555}', 1)", (USER,))
    con.execute("INSERT INTO AppWithConsentID VALUES ('systemAIModels', ?, ?, "
                "'{11111111-2222-3333-4444-555555555555}', 2)", (USER, CAMERA))
    con.execute("INSERT INTO ShowGlobalPrompts VALUES ('location', ?, 1)", (USER,))
    con.close()
    gz(db, out / "synthetic" / "windows11" / "CapabilityConsentStorage.db.gz")


def windows11_1537(work, out):
    """`synthetic/windows11-1537/`: the older schema, without Context and BinaryName."""
    db = work / "w1537" / "CapabilityAccessManager.db"
    db.parent.mkdir(parents=True)
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("PRAGMA page_size=4096")
    con.execute("PRAGMA user_version=1537")
    for sql in USAGE_SCHEMA_1537:
        con.execute(sql)
    strings(con, "Capabilities", [(1, "microphone")])
    strings(con, "PackageFamilyNames", [(1, RECORDER)])
    strings(con, "BinaryFullPaths", [(1, MEETING)])
    strings(con, "Users", [(1, USER)])
    strings(con, "AppNames", [(1, "Sound Recorder"), (2, "Contoso Meeting")])
    con.execute("INSERT INTO NonPackagedUsageHistory VALUES "
                "(1, ?, ?, 0, 1, 0, 0, 1, 1, 2, 0, 0, 2)", (T0, T0 + MINUTE))
    con.execute("INSERT INTO PackagedUsageHistory VALUES (1, ?, ?, 0, 1, 1, 1, 0, 2, 1)",
                (T0 + 2 * MINUTE, T0 + 3 * MINUTE))
    con.execute("INSERT INTO NonPackagedGlobalPromptHistory VALUES (1, 0, 1, 0, 0, 1)")
    con.close()
    gz(db, out / "synthetic" / "windows11-1537" / "CapabilityAccessManager.db.gz")


def reused_ids(work, out):
    """A deleted usage and a live one reference the same numbers in different dictionaries."""
    db = work / "reuse" / "CapabilityAccessManager.db"
    con = create(db, USAGE_SCHEMA, 1538)
    strings(con, "ServiceNames", [(1, "StableService")])
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    for n, (app, capability) in enumerate([("First", "microphone"), ("Second", "location")], 1):
        con.execute("BEGIN")
        if n == 2:
            for table in ["NonPackagedUsageHistory", "AppNames", "BinaryFullPaths", "Capabilities", "Users"]:
                con.execute(f"DELETE FROM {table}")
            con.commit()
            con.execute("BEGIN")
        strings(con, "AppNames", [(1, app)])
        strings(con, "BinaryFullPaths", [(1, f"C:\\Test\\{app}.exe")])
        strings(con, "Users", [(1, USER[:-1] + str(n))])
        strings(con, "Capabilities", [(1, capability)])
        usage(con, n, T0 + n * MINUTE, T0 + n * MINUTE + 10, 1, 1, 1, 1, service=1)
        con.commit()
    snapshot(db, out / "synthetic" / "reused-ids")
    con.close()


def foreign(work, out):
    """`synthetic/not-cam/`: another program's SQLite database under the same name."""
    db = work / "other" / "CapabilityAccessManager.db"
    db.parent.mkdir(parents=True)
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)")
    con.execute("INSERT INTO notes (body) VALUES ('not a Capability Access Manager database')")
    con.close()
    gz(db, out / "synthetic" / "not-cam" / "CapabilityAccessManager.db.gz")


def main():
    out = Path(sys.argv[1])
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        vm(work, out)
        windows11(work, out)
        windows11_1537(work, out)
        reused_ids(work, out)
        foreign(work, out)


if __name__ == "__main__":
    main()
