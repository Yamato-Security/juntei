#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
#
# Unless explicitly acquired and licensed from Licensor under another license, the contents of this
# file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
# allowed by the RPL, and You may not copy or use this file in either source code or executable
# form, except in compliance with the terms and conditions of the RPL.
#
# All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
# OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
# INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
# PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
# and limitations under the RPL.

"""Write the synthetic thumbnail caches in synthetic/ (deterministic).

Run from this folder: python3 -I make_synthetic.py

Each format version Windows writes has a folder of cache files and a thumbcache_idx.db, laid out
as the published format descriptions say (libwtcdb's documentation, Thumbcache Viewer) and as the
caches Windows wrote on a lab VM showed: version 20 (Windows Vista, with the extension in each
entry and a FILETIME in each index slot), 21 (Windows 7), 30 (Windows 8, whose index header size is
not documented), 31 (Windows 8.1) and 32 (Windows 10 and 11). The images are small BMP and PNG
files drawn here and JPEG headers without scan data. The folders also hold entries without data,
a stale copy of an entry the index does not point to, an entry left in the free space, an index
slot of a cache file that is not there and one that points to an offset without its entry.
damaged/ holds damaged and foreign files.

expected.json lists what the script put in each entry and index slot, for tests/thumbcache_cli.rs.
"""

import hashlib
import json
import struct
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "synthetic"

POLY = 0x92C64265D32139A4
TABLE = []
for i in range(256):
    c = i
    for _ in range(8):
        c = (c >> 1) ^ POLY if c & 1 else c >> 1
    TABLE.append(c)


def crc64(data, crc):
    for b in data:
        crc = TABLE[(crc ^ b) & 0xFF] ^ (crc >> 8)
    return crc


def data_crc(data):
    if len(data) <= 1024:
        return crc64(data, 0)
    second = 0
    for at in range(1024, len(data), 400):
        second = crc64(data[at : at + 4], second)
    return crc64(data[:1024], 0) ^ second


CACHES = {
    20: ["32", "96", "256", "1024", "sr"],
    21: ["32", "96", "256", "1024", "sr"],
    30: ["16", "32", "48", "96", "256", "1024", "sr", "wide", "exif"],
    31: ["16", "32", "48", "96", "256", "1024", "1600", "sr", "wide", "exif", "wide_alternate"],
    32: ["16", "32", "48", "96", "256", "768", "1280", "1920", "2560", "sr", "wide", "exif",
         "wide_alternate", "custom_stream"],
}
WRITTEN_BY = {20: "Windows Vista", 21: "Windows 7", 30: "Windows 8", 31: "Windows 8.1",
              32: "Windows 10 or 11"}
SLOT = {20: 40, 21: 32, 30: 56, 31: 64, 32: 72}
INDEX_HEADER = {20: 24, 21: 24, 30: 64, 31: 120, 32: 144}


# --- images -------------------------------------------------------------------------------------

def bmp(width, height, color):
    row = bytes(color) * width
    row += b"\0" * ((4 - len(row) % 4) % 4)
    pixels = row * height
    header = struct.pack("<2sIHHI", b"BM", 54 + len(pixels), 0, 0, 54)
    info = struct.pack("<IiiHHIIiiII", 40, width, height, 1, 24, 0, len(pixels), 2835, 2835, 0, 0)
    return header + info + pixels


def bmp_top_down(width, height, color):
    data = bytearray(bmp(width, height, color))
    struct.pack_into("<i", data, 22, -height)
    return bytes(data)


def png(width, height, color):
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    raw = b"".join(b"\0" + bytes(color) * width for _ in range(height))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def jpeg(width, height, progressive=False):
    """A JPEG's markers up to its frame header (no tables or scan data): enough for its size."""
    app0 = b"\xff\xe0" + struct.pack(">H", 16) + b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"
    exif = b"\xff\xe1" + struct.pack(">H", 10) + b"Exif\0\0\0\0"
    sof = b"\xff" + (b"\xc2" if progressive else b"\xc0") + struct.pack(
        ">HBHHB", 17, 8, height, width, 3) + b"\x01\x22\x00\x02\x11\x01\x03\x11\x01"
    return b"\xff\xd8" + app0 + (exif if progressive else b"") + sof + b"\xff\xd9"


# --- files --------------------------------------------------------------------------------------

def entry_header_size(version):
    return 48 if version == 21 else 56


def entry(version, cache_id, identifier, data=b"", *, extension="", width=0, height=0,
          padding=None, slack=0, bad_header=False, bad_data=False, size=None, id_size=None,
          data_size=None):
    """One cache entry; `slack` bytes after the data, damage by the keyword arguments."""
    ident = identifier.encode("utf-16-le")
    hsz = entry_header_size(version)
    if padding is None:
        padding = (-(hsz + len(ident))) % 8
    total = hsz + len(ident) + padding + len(data) + slack
    id_size = len(ident) if id_size is None else id_size
    data_size = len(data) if data_size is None else data_size
    dcrc = data_crc(data) ^ (1 if bad_data else 0)
    head = b"CMMM" + struct.pack("<IQ", total if size is None else size, cache_id)
    if version == 20:
        ext = extension.encode("utf-16-le")[:8].ljust(8, b"\0")
        head += ext + struct.pack("<IIII", id_size, padding, data_size, 0) + struct.pack("<Q", dcrc)
    elif version == 21:
        head += struct.pack("<IIIIQ", id_size, padding, data_size, 0, dcrc)
    else:
        head += struct.pack("<IIIIIIQ", id_size, padding, data_size, width, height, 0, dcrc)
    hcrc = crc64(head, 0xFFFFFFFFFFFFFFFF) ^ (1 if bad_header else 0)
    return head + struct.pack("<Q", hcrc) + ident + b"\0" * padding + data + b"\0" * slack


def free_entry(version, size):
    """The entry at the start of the free space, `size` bytes with its header."""
    hsz = entry_header_size(version)
    head = b"CMMM" + struct.pack("<IQ", size, 0)
    head += b"\0" * (hsz - 8 - len(head))
    return head + struct.pack("<Q", crc64(head, 0xFFFFFFFFFFFFFFFF))


def cache_file(version, cache_type, entries, free=0, free_content=b""):
    """A cache file: its header, `entries` (bytes) and `free` bytes of free space (with the free
    entry's header) holding `free_content` after that header. Returns the bytes and the offsets."""
    offsets = []
    body = b""
    for item in entries:
        offsets.append(24 + len(body))
        body += item
    available = 24 + len(body)
    if free:
        hsz = entry_header_size(version)
        tail = free_content.ljust(free - hsz, b"\0")
        body += free_entry(version, free) + tail
    if version in (20, 21):
        header = b"CMMM" + struct.pack("<IIIII", version, cache_type, 24, available, len(entries))
    else:
        header = b"CMMM" + struct.pack("<IIIII", version, cache_type, 0, 24, available)
    return header + body, offsets


def index_file(version, total, slots, used=None, extra=b""):
    """thumbcache_idx.db with `total` slots; `slots` are (cache ID, flags, {cache: offset},
    FILETIME), placed by cache ID modulo the slot count."""
    names = CACHES[version]
    table = [None] * total
    for slot in slots:
        at = slot[0] % total
        while table[at] is not None:
            at = (at + 1) % total
        table[at] = slot
    used = len(slots) if used is None else used
    if version in (20, 21):
        header = b"IMMM" + struct.pack("<IIIII", version, 0, used, total, 0)
    else:
        header = struct.pack("<I", 0x20300C) + b"IMMM" + struct.pack("<IQII", version, 0, used, total)
    header = header.ljust(INDEX_HEADER[version], b"\0")
    raw = b""
    placed = {}
    for n, slot in enumerate(table):
        if slot is None:
            raw += b"\0" * SLOT[version]
            continue
        cache_id, flags, where, filetime = slot
        placed[cache_id] = len(header) + n * SLOT[version]
        offsets = [where.get(name, 0xFFFFFFFF) for name in names]
        if version == 20:
            item = struct.pack("<QQI", cache_id, filetime, flags) + struct.pack("<5I", *offsets)
        elif version == 21:
            item = struct.pack("<QI", cache_id, flags) + struct.pack("<5I", *offsets)
        else:
            item = struct.pack("<QQ", cache_id, flags) + struct.pack(f"<{len(names)}I", *offsets)
        raw += item.ljust(SLOT[version], b"\0")
    return header + raw + extra, placed


def write(path, data):
    path = OUT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def image_facts(data):
    if data[:2] == b"BM":
        width, height = struct.unpack_from("<ii", data, 18)
        return "BMP", width, abs(height)
    if data[:8] == b"\x89PNG\r\n\x1a\n":
        width, height = struct.unpack_from(">II", data, 16)
        return "PNG", width, height
    if data[:3] == b"\xff\xd8\xff":
        at = data.index(b"\xff\xc0") if b"\xff\xc0" in data else data.index(b"\xff\xc2")
        height, width = struct.unpack_from(">HH", data, at + 5)
        return "JPEG", width, height
    if data:
        return "unknown", None, None
    return None, None, None


EXPECTED = []


def record(source, version, cache, cache_id, identifier, data, offset, *, in_index, index_caches=(),
           flags=None, modified=None, extension=None, stored=None, header_ok=True, data_ok=True,
           carved=False, problems=0):
    kind, width, height = image_facts(data)
    EXPECTED.append({
        "SourceFile": source,
        "Cache": cache,
        "CacheID": f"{cache_id:016X}",
        "Identifier": identifier,
        "ImageType": kind,
        "Width": width,
        "Height": height,
        "DataSize": len(data),
        "SHA256": hashlib.sha256(data).hexdigest() if data else None,
        "FileModified": modified,
        "InIndex": in_index,
        "IndexCaches": list(index_caches),
        "IndexFlags": flags,
        "HeaderChecksum": None if header_ok is None else ("valid" if header_ok else "invalid"),
        "DataChecksum": None if data_ok is None else ("valid" if data_ok else "invalid"),
        "Extension": extension,
        "StoredWidth": None if stored is None else stored[0],
        "StoredHeight": None if stored is None else stored[1],
        "FormatVersion": version,
        "WrittenBy": WRITTEN_BY[version],
        "Offset": offset,
        "Carved": carved,
        "Problems": problems,
    })


def filetime(text):
    """2025-03-04T05:06:07Z as a FILETIME."""
    import datetime

    when = datetime.datetime.strptime(text, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc)
    epoch = datetime.datetime(1601, 1, 1, tzinfo=datetime.timezone.utc)
    return int((when - epoch).total_seconds()) * 10_000_000


RED, GREEN, BLUE, TEAL = (0, 0, 255), (0, 160, 0), (255, 0, 0), (128, 128, 0)
RECYCLE_BIN = "::{645FF040-5081-101B-9F08-00AA002F954E}"


def folder(version, base, items, slots_total, extra_slots=(), stale=None, remnant=None,
           missing=(), header_only=(), wrong_offset=None):
    """Write one folder: `items` are (cache ID, identifier, extension, flags, modified, {cache:
    data}); every cache of the version gets a file unless it is in `missing`."""
    names = CACHES[version]
    per_cache = {name: [] for name in names}
    for item in items:
        for cache, data in item[5].items():
            per_cache[cache].append((item, data))
    where = {item[0]: {} for item in items}
    files = {}
    for type_number, name in enumerate(names):
        if name in missing:
            continue
        built = []
        facts = []
        for item, data in per_cache[name]:
            cache_id, identifier, extension, _, _, _ = item
            kind, width, height = image_facts(data)
            stored = None if version in (20, 21) else ((width or 0), (height or 0))
            built.append(entry(version, cache_id, identifier, data, extension=extension,
                               width=stored[0] if stored else 0,
                               height=stored[1] if stored else 0))
            facts.append((item, data, stored))
        if stale is not None and stale[0] == name:
            cache_id, identifier, data = stale[1:]
            built.append(entry(version, cache_id, identifier, data))
            facts.append((("stale", cache_id, identifier), data, None if version in (20, 21) else (0, 0)))
        free_content = b""
        if remnant is not None and remnant[0] == name:
            cache_id, identifier, data = remnant[1:]
            kind, width, height = image_facts(data)
            free_content = b"\0" * 24 + entry(version, cache_id, identifier, data, width=width or 0,
                                               height=height or 0)
        raw, offsets = cache_file(version, type_number, built,
                                  free=0 if name in header_only else 512 + len(free_content),
                                  free_content=free_content)
        files[name] = (raw, offsets, facts, free_content)
        for (item, data, stored), offset in zip(facts, offsets):
            if item[0] != "stale":
                where[item[0]][name] = offset
    slots = []
    for item in items:
        offsets = dict(where[item[0]])
        for cache in missing:
            if cache in item[5]:
                offsets[cache] = 4096
        if wrong_offset is not None and wrong_offset[0] == item[0]:
            offsets[wrong_offset[1]] = wrong_offset[2]
        slots.append((item[0], item[3], offsets, filetime(item[4]) if item[4] else 0))
    slots.extend(extra_slots)
    index, placed = index_file(version, slots_total, slots)
    write(f"{base}/thumbcache_idx.db", index)
    by_id = {s[0]: s for s in slots}
    for name, (raw, offsets, facts, free_content) in files.items():
        write(f"{base}/thumbcache_{name}.db", raw)
        source = f"{base}/thumbcache_{name}.db"
        for (item, data, stored), offset in zip(facts, offsets):
            if item[0] == "stale":
                cache_id, identifier = item[1], item[2]
                extension = "" if version == 20 else None
            else:
                cache_id, identifier, extension = item[0], item[1], item[2]
                extension = extension if version == 20 else None
            slot = by_id.get(cache_id)
            caches = [n for n in names if slot and n in slot[2]]
            record(source, version, name, cache_id, identifier, data, offset,
                   in_index=bool(slot) and slot[2].get(name) == offset,
                   index_caches=caches,
                   flags=None if not slot else (f"0x{slot[1]:08X}" if version in (20, 21) else f"0x{slot[1]:016X}"),
                   modified=next((i[4] for i in items if i[0] == cache_id and i[4]), None),
                   extension=extension, stored=stored)
        if free_content:
            cache_id, identifier, data = remnant[1:]
            kind, width, height = image_facts(data)
            offset = len(raw) - (512 + len(free_content)) + entry_header_size(version) + 24
            slot = by_id.get(cache_id)
            record(source, version, name, cache_id, identifier, data, offset,
                   in_index=False, index_caches=[n for n in names if slot and n in slot[2]],
                   flags=None, extension="" if version == 20 else None,
                   stored=None if version in (20, 21) else (width or 0, height or 0), carved=True)
    return placed


# --- the five versions --------------------------------------------------------------------------

def vista():
    items = [
        (0x1A2B3C4D5E6F7081, "d1f2e3a4b5c6d7e8", "jpg", 0, "2025-03-04T05:06:07Z",
         {"32": bmp(32, 24, RED), "96": bmp(96, 72, RED), "256": jpeg(256, 192)}),
        (0x2B3C4D5E6F708192, "a1b2c3d4e5f60718", "png", 0, "2024-11-30T23:59:58Z",
         {"32": bmp(32, 32, TEAL), "96": png(96, 96, TEAL)}),
        (0x3C4D5E6F708192A3, RECYCLE_BIN, "", 1, None, {"96": b"", "256": b""}),
    ]
    folder(20, "vista", items, 16, header_only=("1024", "sr"))


def windows7():
    items = [
        (0x44E1F2A3B4C5D6E7, "44e1f2a3b4c5d6e7", "", 0x80000000, None,
         {"32": bmp(32, 21, GREEN), "96": bmp(96, 64, GREEN), "256": jpeg(256, 171)}),
        (0x0000ABCDEF012345, "abcdef012345", "", 0x80000002, None, {"256": b""}),
        (0x55F2A3B4C5D6E7F8, "55f2a3b4c5d6e7f8", "", 0, None,
         {"96": bmp(24, 24, BLUE), "1024": jpeg(1024, 768, progressive=True)}),
    ]
    folder(21, "win7", items, 32, stale=("256", 0x0000ABCDEF012345, "abcdef012345", b""),
           header_only=("sr",))


def windows8():
    items = [
        (0x6603B4C5D6E7F809, "6603b4c5d6e7f809", "", 0x0001E01E, None,
         {"16": bmp(16, 16, RED), "32": bmp(32, 32, RED), "48": bmp(48, 48, RED),
          "96": bmp(96, 96, RED), "256": png(256, 64, RED), "1024": jpeg(1024, 256)}),
        (0x7714C5D6E7F8091A, "?2f0a1b2c?100000000abcd", "", 0, None, {"sr": b"", "wide": b""}),
    ]
    folder(30, "win8", items, 8, header_only=("exif",))


def windows81():
    items = [
        (0x0825D6E7F8091A2B, "825d6e7f8091a2b", "", 0x00060060, None,
         {"16": bmp_top_down(16, 9, BLUE), "96": bmp(96, 54, BLUE), "1600": jpeg(1600, 900),
          "wide_alternate": png(80, 45, BLUE)}),
        (0x1936E7F8091A2B3C, "C:\\", "", 0, None, {"16": b"", "32": b""}),
    ]
    folder(31, "win81", items, 12, header_only=("48", "256", "1024", "sr", "wide", "exif"))


def windows10():
    odd = bytes(range(256)) * 5 + b"\x01\x02\x03\x04\x05\x06"  # 1,286 bytes: a 2-byte last chunk
    odd = b"GIF89a" + odd[6:]
    items = [
        (0xA096407DB2E5BE98, "a096407db2e5be98", "", 0x00320320, None,
         {"16": bmp(16, 16, RED), "32": bmp(32, 32, RED), "48": bmp(48, 48, RED),
          "96": bmp(96, 96, RED), "256": jpeg(256, 256), "768": jpeg(768, 768),
          "1280": jpeg(800, 800), "1920": jpeg(800, 800), "2560": jpeg(800, 800)}),
        (0x3CD57199718B4B03, "3cd57199718b4b03", "", 0x00160258, None,
         {"16": bmp(16, 4, TEAL), "256": png(256, 64, TEAL), "wide": png(320, 80, TEAL),
          "custom_stream": odd}),
        (0x0924BC51F9B84EE8, RECYCLE_BIN, "", 0x8000000000000000, None, {"256": b""}),
        # A thumbnail of the exif cache, which is not in the folder.
        (0x0C06A2253E13F4A9, "c06a2253e13f4a9", "", 0x00200200, None,
         {"96": bmp(96, 96, GREEN), "exif": jpeg(160, 120)}),
        (0x6CE706B325B326C1, "6ce706b325b326c1", "", 0x006403E8, None,
         {"sr": png(64, 40, BLUE), "48": bmp(48, 30, BLUE)}),
    ]
    extra = [
        # A slot of the index alone: its caches were not written.
        (0x00000000DEADBEEF, 0x80000000, {}, 0),
    ]
    folder(32, "win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer", items, 24,
           extra_slots=extra,
           remnant=("1920", 0x7FA8B33DB896C1D9, "7fa8b33db896c1d9", jpeg(600, 900)),
           missing=("exif",), header_only=("wide_alternate",),
           wrong_offset=(0x6CE706B325B326C1, "48", 8))


# --- damaged and foreign files ------------------------------------------------------------------

def damaged():
    # Checksums that do not match.
    good = entry(32, 0x1111111111111111, "1111111111111111", bmp(32, 32, RED), width=32, height=32)
    bad_header = entry(32, 0x2222222222222222, "2222222222222222", bmp(32, 32, GREEN), width=32,
                       height=32, bad_header=True)
    bad_data = entry(32, 0x3333333333333333, "3333333333333333", bmp(32, 32, BLUE), width=32,
                     height=32, bad_data=True)
    raw, _ = cache_file(32, 1, [good, bad_header, bad_data], free=128)
    write("damaged/checksums/thumbcache_32.db", raw)
    # An entry that claims more bytes than the file has (cut off while copying).
    first = entry(21, 0x4444444444444444, "4444444444444444", bmp(96, 64, RED))
    second = entry(21, 0x5555555555555555, "5555555555555555", jpeg(256, 171), slack=4000)
    raw, _ = cache_file(21, 2, [first, second])
    write("damaged/truncated/thumbcache_256.db", raw[:-3000])
    # Bytes that are not an entry between two entries: the second is found by searching.
    first = entry(31, 0x6666666666666666, "6666666666666666", bmp(96, 96, TEAL), width=96, height=96)
    second = entry(31, 0x7777777777777777, "7777777777777777", bmp(96, 54, TEAL), width=96, height=54)
    raw, _ = cache_file(31, 3, [first, b"not an entry, 32 bytes long....!", second], free=256)
    write("damaged/garbage/thumbcache_96.db", raw)
    # An identifier longer than its entry, and image data past the end of an entry.
    long_id = entry(30, 0x8888888888888888, "8888888888888888", bmp(16, 16, RED), width=16,
                    height=16, id_size=4000)
    long_data = entry(30, 0x9999999999999999, "9999999999999999", bmp(16, 16, BLUE), width=16,
                      height=16, data_size=0xFFFFFFF0)
    raw, _ = cache_file(30, 0, [long_id, long_data], free=96)
    write("damaged/sizes/thumbcache_16.db", raw)
    # A header whose first entry offset is past the end of the file.
    raw, _ = cache_file(32, 2, [entry(32, 0xAAAAAAAAAAAAAAAA, "aaaaaaaaaaaaaaaa", bmp(48, 48, RED),
                                      width=48, height=48)], free=96)
    raw = raw[:16] + struct.pack("<I", 0x7FFFFFF0) + raw[20:]
    write("damaged/first-offset/thumbcache_48.db", raw)
    # An entry smaller than its own header: the walk stops and the rest is searched.
    small = entry(32, 0xBBBBBBBBBBBBBBBB, "bbbbbbbbbbbbbbbb", b"", size=20)
    after = entry(32, 0xCCCCCCCCCCCCCCCC, "cccccccccccccccc", png(40, 40, GREEN), width=40, height=40)
    raw, _ = cache_file(32, 3, [small + b"\0" * 36, after], free=96)
    write("damaged/small-entry/thumbcache_96.db", raw)
    # Files that cannot be read.
    write("damaged/short/thumbcache_32.db", b"CMMM" + struct.pack("<II", 32, 1))
    raw, _ = cache_file(32, 1, [good], free=64)
    write("damaged/prerelease/thumbcache_32.db", raw[:4] + struct.pack("<I", 26) + raw[8:])
    write("damaged/not-a-cache/thumbcache_notes.db", b"These are notes, not a thumbnail cache.\r\n")
    write("damaged/empty/thumbcache_96.db", b"")
    # An index that counts more slots than it has room for, and more used slots than it holds.
    index, _ = index_file(32, 6, [(0x1111111111111111, 0, {"32": 24}, 0)], used=3)
    write("damaged/index/thumbcache_idx.db", index[: 144 + 4 * 72])
    write("damaged/index/thumbcache_32.db", cache_file(32, 1, [good], free=64)[0])


def main():
    vista()
    windows7()
    windows8()
    windows81()
    windows10()
    damaged()
    EXPECTED.sort(key=lambda r: (r["SourceFile"], r["Offset"]))
    (OUT / "expected.json").write_text(json.dumps(EXPECTED, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
