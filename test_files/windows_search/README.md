# Windows Search index test databases

Kept gzipped; the tests decompress them. Every downloaded file is unmodified and carries its license beside it; the synthetic files are made by `synthetic/gen.py`.

| File | Source | Windows | What Juntei reads |
| --- | --- | --- | --- |
| `plaso/Windows.edb.gz` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/Windows.edb` (added in baf54908), Apache-2.0 (`plaso/LICENSE`) | Windows 7 (`SystemIndex_0A` schema, ESE format revision 17, dirty shutdown; host `STUDENT-PC1`) | 339 items: 322 with properties, 17 known to the gatherer only; 81 summaries in the Windows 7 string encoding |
| `museum/Win10-Windows.edb.gz` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s `Windows/WindowsSearchDB/Win10/APTSimulatorVM/Dirty/Windows.edb` (tree b26e860), MIT (`museum/LICENSE`) | Windows 10 (`SystemIndex_PropertyStore`, revision 110, dirty shutdown; host `DESKTOP-TMKU40H`) | 935 items: 930 with properties (230 of them in leaf pages that only the sibling chain reaches), 5 gatherer only |
| `museum/Win11-Windows.edb.gz` | The same repository's `Windows/WindowsSearchDB/Win11/RathbunVM/Windows.edb`, MIT | Windows 11 before 22H2 (`SystemIndex_PropertyStore`, ESE format revision 200, dirty shutdown; host `GOLDPAPERW11`) | 855 items: 825 with properties, 27 gatherer only, 3 property store only |
| `museum/Win11-22H2-Windows.db.gz`, `museum/Win11-22H2-Windows-gather.db.gz` | The same repository's `Windows/WindowsSearchDB/Win11/RathbunVM2/preBrowsing/`, MIT | Windows 11 22H2 and later (SQLite; host `DESKTOP-ES1MAT7`) | `parse-sqlite windows-search`: 572 items, 568 in both databases and 4 known to the gatherer only; 20,646 property values (227 of them in interior cells of the `WITHOUT ROWID` b-tree) |
| `synthetic/Windows.db.gz`, `synthetic/Windows.db-wal.gz`, `synthetic/Windows-gather.db.gz`, `synthetic/Windows-gather.db-wal.gz` | Made by `synthetic/gen.py` with Python's `sqlite3`: Windows' own `CREATE TABLE` statements, made-up values | Windows 11 22H2 and later (SQLite, with write-ahead logs) | 4 items: 1 in the database files, 2 in the logs only (an activity with its start and end, and a file with a big-endian time, a 3-byte time and a value without a metadata row), 1 gatherer-only removed file in the log |

SHA-256 of the uncompressed files:

```
e96837a0ad37be5a55222fa98991bec6b5c5ba956610f9d241aa8c65f2e0714c  plaso/Windows.edb
ff024095f2880817e64e0413d8b5760965bd8e5247ad163045426354aa589b5b  museum/Win10-Windows.edb
35ca37a022869e9311defe4211253948b68f55599f79258c16390ee4aa14dbf9  museum/Win11-Windows.edb
97eb1c6176cc039eea42148f5a436fbfd02e0b3124f96a72c6ad760c23219f5d  museum/Win11-22H2-Windows.db
7805ba163294f81118d818f8e63f7e7705ee7c23e6a18c05716bed03d6e5653a  museum/Win11-22H2-Windows-gather.db
577cf81c15787721df53a1aa30f24bb836cf0b1bd425e1a5f2449e9e822a57b9  synthetic/Windows.db
d3a3f6ff381f1459543a12ef8891691226379869f32b3e76d70ef5b2d6d2931d  synthetic/Windows.db-wal
aea46d9b99bb0ea24cffbc65f58fed9c58e759edc79e7ccf576d0076a812b61c  synthetic/Windows-gather.db
04f709114a71c544780465580f1664d3910dc111b2a27dbcb915421a8dbf3500  synthetic/Windows-gather.db-wal
```

Running `gen.py` again gives other bytes (SQLite writes random salts into a log), the same
content.

Independent expected results, checked by `tests/windows_search_cli.rs`:

- libesedb's `esedbexport` (20240420), which identifies all three ESE files as Windows Search
  databases and decodes the Windows 7 strings and times: 322, 930 and 828 property-store rows, 339,
  935 and 852 gatherer rows. Every path, owner, type, computer name, size and time of the Windows 7
  and Windows 11 property stores compared equal (6,691 Windows 11 values; the Windows 7 summaries
  including the run-length and 8-bit encodings).
- Strozfriedberg's SIDR (0.9.2) for the Windows 10 database: 6,332 path, time, type, owner, size,
  summary and computer-name values of its 930 file records compared equal. SIDR's own ESE library
  cannot open the revision-200 Windows 11 file and reads no Windows 7 table.

Two values differ from those readings on purpose:

- `Priority` (and `TransactionExtendedFlags` on Windows 8 and later) is empty for most gatherer
  rows: ESE marks the columns NULL in the record's fixed-column NULL bitmap, which Juntei's ESE
  reader honours as ESE itself does (`ErrRECIFixedColumnInRecord` in Microsoft's published
  source). `esedbexport` and SIDR read the fixed columns without the bitmap and print the bytes
  still in the record, the priority of the item's last crawl (45 for the Windows 7 item 3).
- The Windows 7 items 149 and 314, the roots of two users' browser history, hold one FILETIME tick
  in their four time properties. `esedbexport` prints them as `Jan 01, 1601 00:00:00.000000100`;
  Juntei keeps the number and no time, with a note in `Problems`.

The SQLite pair, checked by `tests/windows_search_sqlite_cli.rs`:

- Python's `sqlite3` module (SQLite 3.54.1), reading both databases with the collation
  `UNICODE_en-US_LINGUISTIC_IGNORECASE` registered, and an independent decoding of every value by
  the variant type its `SystemIndex_1_PropertyStore_Metadata` row names: all 572 items, every one
  of the 13,536 non-empty CSV values (paths, names, types, owners, sizes, attributes, the nine
  times, users, scopes, flags, property counts) and all 20,646 property values and 5,308
  gatherer values of the JSON compared equal; the 75 CSV and 71 JSON values of the synthetic pair
  as well, read by SQLite with their logs.
- dissect.target's `search` plugin (3.25.1), which reads `Windows.db` only: 3,736 paths, sizes,
  types, summaries and the four times of its 567 file records compared equal (its times are
  converted through floating point and differ by up to 2 microseconds). Its SQLite reader skips
  the 227 values stored in interior b-tree cells, so 45 of its values are missing where Juntei
  and SQLite have one; the `winrt` root gives it no record.

What the SQLite index stores differently from the ESE index:

- FILETIMEs are little-endian everywhere, in the gatherer's `LastModified` too (big-endian in
  `Windows.edb`). `System_ActivityHistory_StartTime` and `EndTime` are typed as 64-bit integers
  and hold FILETIMEs, which are read as times, as in the ESE index.
- The gatherer's `LONG_INTEGER` columns are ESE's signed 32-bit `Long` under its old name. SQLite
  stores `TransactionFlags` as the unsigned number (2,151,680,374 for item 1), which Juntei reads
  signed (-2,143,286,922) as in the ESE index: item 1 of the Windows 11 ESE index has the same
  flags.
- Each value is decoded by its variant type, so 64-bit integers that the ESE reader keeps as
  8 bytes in hexadecimal (`System_ThumbnailCacheId`, `System_FileFRN`) are numbers here.

