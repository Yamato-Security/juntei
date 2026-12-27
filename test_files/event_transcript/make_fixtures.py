#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
# SPDX-License-Identifier: RPL-1.5
"""Write the reduced and synthetic EventTranscript.db test databases of test_files/event_transcript/.

`vm/` is rebuilt from `vm-rows.json`: six events of a lab VM's EventTranscript.db with their
identifiers replaced (README.md lists them), the VM's table definitions (user_version 12) and its
provider_groups, producers and tag_descriptions rows. `synthetic/` holds invented events. Run with
Python 3 and its sqlite3 module:

    python3 make_fixtures.py <output directory>

The databases are copied, with their -wal files, before the connections close, so that the rows
written after the last checkpoint are only in the -wal file. gzip with mtime=0 keeps the outputs
reproducible; SQLite picks new random WAL salts on every run.
"""

import gzip
import json
import shutil
import sqlite3
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
COLUMNS = ("rowid, sid, timestamp, payload, full_event_name, full_event_name_hash, event_keywords, "
           "is_core, provider_group_id, logging_binary_name, friendly_logging_binary_name, "
           "compressed_payload_size, producer_id, extra1, extra2, extra3")
USER = "S-1-5-21-1000000001-1000000002-1000000003-1000"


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


def create(db, schema, user_version, wal=True):
    db.parent.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("PRAGMA page_size=4096")
    con.execute(f"PRAGMA user_version={user_version}")
    if wal:
        con.execute("PRAGMA journal_mode=WAL")
        con.execute("PRAGMA wal_autocheckpoint=0")
    con.execute("PRAGMA secure_delete=OFF")
    for sql in schema:
        con.execute(sql)
    return con


def insert(con, row):
    con.execute(f"INSERT INTO events_persisted ({COLUMNS}) VALUES "
                "(?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)", row)


def vm(work, out, data):
    """`vm/`: the first three events in the database file, the rest only in the -wal file."""
    db = work / "vm" / "EventTranscript.db"
    con = create(db, data["schema"], 12)
    con.executemany("INSERT INTO provider_groups VALUES (?, ?)", data["provider_groups"])
    con.executemany("INSERT INTO producers VALUES (?, ?)", data["producers"])
    con.executemany("INSERT INTO tag_descriptions VALUES (?, ?, ?, ?)", data["tag_descriptions"])
    con.executemany("INSERT INTO event_tags VALUES (?, ?)", data["tags"])
    rows = data["rows"]
    for row in rows[:3]:
        insert(con, row)
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    for row in rows[3:]:
        insert(con, row)
    snapshot(db, out / "vm")
    con.close()


# Invented values from here on
T0 = 134428000000000000  # 2026-12-26T23:06:40Z
SECOND = 10_000_000


def event(rowid, name, seconds, sid="", data=None, group=1, producer=1, binary="explorer.exe",
          friendly=None, payload=None, timestamp=None, extra=("", "", "")):
    when = T0 + seconds * SECOND
    if payload is None:
        whole, ticks = divmod(when - 116444736000000000, SECOND)
        stamp = datetime.fromtimestamp(whole, timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
        payload = json.dumps({
            "ver": "4.0", "name": name, "time": f"{stamp}.{ticks:07d}Z",
            "iKey": "o:0a89d516ae714e01ae89c96d185e9ae3",
            "ext": {"utc": {"seq": rowid}, "device": {"localId": "s:00000000-0000-4000-8000-0000000000D1"}},
            "data": data or {},
        }, separators=(",", ":"))
    return (rowid, sid, when if timestamp is None else timestamp, payload, name,
            1000 + rowid, 0x800000000000, 0, group, binary, friendly or binary, 100 + rowid,
            producer, *extra)


def windows11(work, out, data):
    """`synthetic/windows11/`: tags in two languages, categories, unusual values, deleted and
    uncommitted events."""
    db = work / "w11" / "EventTranscript.db"
    con = create(db, data["schema"] + ["CREATE TABLE Filler(Value BLOB)"], 12)
    con.execute("PRAGMA cache_size=2")
    con.execute("PRAGMA cache_spill=1")
    con.executemany("INSERT INTO provider_groups VALUES (?, ?)", data["provider_groups"])
    con.executemany("INSERT INTO producers VALUES (?, ?)", data["producers"])
    con.executemany("INSERT INTO tag_descriptions VALUES (?, ?, ?, ?)", [
        (24, "ja-JP", "製品とサービスのパフォーマンス", "説明"),
        *data["tag_descriptions"],
    ])
    con.executemany("INSERT INTO categories (category_id, category_id_text, producer_id) "
                    "VALUES (?, ?, 1)", [(1, "Contoso Category")])
    events = [
        # A system event: no SID, a logging binary ending in NUL
        event(1, "Contoso.Telemetry.ServiceStarted", 0, binary="svchost_?contoso.dll?",
              friendly="Contoso Telemetry Service\x00", data={"Reason": 1}),
        # A user's event with two tags and a category
        event(2, "Contoso.App.DocumentOpened", 5, sid=USER, binary="contoso.exe",
              data={"DocumentType": "txt", "AggregationStartTime": "2026-12-26T23:00:00.0000000Z"}),
        # An event of the system account, from Microsoft Edge's producer and provider group
        event(3, "Aria.0123.Contoso.Browser.Ping", 10, sid="S-1-5-18", group=5, producer=1000,
              binary="msedge.exe"),
        # A tag ID without a description, an unknown producer and provider group, extra columns
        event(4, "Contoso.Unknown.Ids", 15, sid=USER, group=99, producer=77,
              extra=("x1", "", "")),
        # A payload that is not JSON, one that is JSON but not an object
        event(5, "Contoso.Broken.Payload", 20, payload="{\"ver\":\"4.0\",\"name\":"),
        event(6, "Contoso.Array.Payload", 25, payload="[1,2,3]"),
        # No time, and a time that is text
        event(7, "Contoso.No.Time", 30, timestamp=0),
        event(8, "Contoso.Text.Time", 35, timestamp="yesterday"),
        # A payload longer than 1 MiB
        event(9, "Contoso.Huge.Payload", 40,
              payload=json.dumps({"ver": "4.0", "data": {"Blob": "A" * (1024 * 1024 + 10)}})),
    ]
    for row in events:
        insert(con, row)
    con.executemany("INSERT INTO event_tags VALUES (?, ?)", [
        (1001, 24), (1002, 25), (1002, 1), (1004, 99), (1003, 11), (1002, 25),
    ])
    con.execute("INSERT INTO event_categories VALUES (1002, 1)")
    # Events older than the history keeps, pruned: in free space only
    for rowid in (10, 11):
        insert(con, event(rowid, "Contoso.Old.Event", -86400 * rowid, sid=USER))
    con.execute("DELETE FROM events_persisted WHERE rowid IN (10, 11)")
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    # Only in the -wal file: a new event, and one deleted again
    insert(con, event(12, "Contoso.App.DocumentClosed", 60, sid=USER, binary="contoso.exe"))
    insert(con, event(13, "Contoso.Pruned.Event", 65, sid=USER))
    con.execute("DELETE FROM events_persisted WHERE rowid = 13")
    # A transaction copied after a cache spill and before it committed
    con.execute("BEGIN")
    insert(con, event(14, "Contoso.Never.Committed", 70, sid=USER))
    con.executemany("INSERT INTO Filler VALUES (zeroblob(?))", [(1024,)] * 32)
    reader = sqlite3.connect(db)
    assert reader.execute("SELECT count(*) FROM events_persisted").fetchone()[0] == 10
    reader.close()
    snapshot(db, out / "synthetic" / "windows11")
    con.rollback()
    con.close()


def events_only(work, out, data):
    """`synthetic/events-only/`: user_version 11's events table alone, no lookup tables."""
    db = work / "only" / "EventTranscript.db"
    con = create(db, [data["schema"][0]], 11, wal=False)
    insert(con, event(1, "Contoso.Lonely.Event", 0, sid=USER))
    con.close()
    gz(db, out / "synthetic" / "events-only" / "EventTranscript.db.gz")


def reused_ids(work, out, data):
    """The same producer and group numbers name different sources in successive commits."""
    db = work / "reuse" / "EventTranscript.db"
    con = create(db, data["schema"], 12)
    con.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchall()
    for n, name in enumerate(["First", "Second"], 1):
        con.execute("BEGIN")
        if n == 2:
            for table in ["events_persisted", "producers", "provider_groups"]:
                con.execute(f"DELETE FROM {table}")
            con.commit()
            con.execute("BEGIN")
        con.execute("INSERT INTO producers VALUES (1, ?)", (name,))
        con.execute("INSERT INTO provider_groups VALUES (1, ?)",
                    (f"00000000-0000-4000-8000-00000000000{n}",))
        insert(con, event(n, name + ".Event", n))
        con.commit()
    snapshot(db, out / "synthetic" / "reused-ids")
    con.close()


def foreign(work, out):
    """`synthetic/not-transcript/`: another program's SQLite database under the same name."""
    db = work / "other" / "EventTranscript.db"
    db.parent.mkdir(parents=True)
    con = sqlite3.connect(db, isolation_level=None)
    con.execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)")
    con.execute("INSERT INTO notes (body) VALUES ('not a diagnostic data database')")
    con.close()
    gz(db, out / "synthetic" / "not-transcript" / "EventTranscript.db.gz")


def main():
    out = Path(sys.argv[1])
    data = json.loads((HERE / "vm-rows.json").read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        vm(work, out, data)
        windows11(work, out, data)
        events_only(work, out, data)
        reused_ids(work, out, data)
        foreign(work, out)


if __name__ == "__main__":
    main()
