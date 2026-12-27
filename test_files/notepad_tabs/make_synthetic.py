#!/usr/bin/env python3
"""Write the synthetic Notepad TabState and WindowState files of test_files/notepad_tabs/synthetic.

The layout follows the files Windows 11 Notepad writes: "NP", a sequence number and unsigned
LEB128 numbers, UTF-16LE text counted in characters, CRC32s stored big-endian. The text and paths
are made up. The tests in tests/notepad_tabs_cli.rs check the values written here.

Run from the repository root:  python3 test_files/notepad_tabs/make_synthetic.py
"""

import os
import shutil
import struct
import uuid
import zlib

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "synthetic")
PROFILE = os.path.join(
    ROOT, "Users", "sample", "AppData", "Local", "Packages",
    "Microsoft.WindowsNotepad_8wekyb3d8bbwe", "LocalState",
)
DAMAGED = os.path.join(ROOT, "damaged", "LocalState")
EXPORTED = os.path.join(ROOT, "exported")


def leb(value):
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        if value == 0:
            out.append(byte)
            return bytes(out)
        out.append(byte | 0x80)


def utf16(text):
    # surrogatepass: one test writes an unpaired surrogate.
    return text.encode("utf-16-le", "surrogatepass")


def units(text):
    return len(utf16(text)) // 2


def crc(data):
    return struct.pack(">I", zlib.crc32(data) & 0xFFFFFFFF)


def config(word_wrap=1, rtl=0, show_unicode=0, options=b"\x01\x01\x01"):
    return bytes([word_wrap, rtl, show_unicode]) + leb(len(options)) + options


def chunk(pos, deleted, added=""):
    body = leb(pos) + leb(deleted) + leb(units(added)) + utf16(added)
    return body + crc(body)


def untitled(text, chunks=(), selection=(0, 0), unsaved=1, cfg=None):
    body = leb(0) + b"\x01" + leb(selection[0]) + leb(selection[1])
    body += cfg if cfg is not None else config()
    body += leb(units(text)) + utf16(text) + bytes([unsaved])
    return b"NP" + leb(0) + body + crc(body) + b"".join(chunks)


def file_tab(path, text="", size=0, encoding=5, eol=1, filetime=0, sha256=bytes(32),
             chunks=(), selection=(0, 0), unsaved=0, cfg=None):
    body = leb(1) + leb(units(path)) + utf16(path) + leb(size)
    body += bytes([encoding, eol]) + leb(filetime) + sha256 + b"\x00\x01"
    body += leb(selection[0]) + leb(selection[1])
    body += cfg if cfg is not None else config()
    body += leb(units(text)) + utf16(text) + bytes([unsaved])
    return b"NP" + leb(0) + body + crc(body) + b"".join(chunks)


def state(sequence, tab_size, selection, cfg=None):
    values = b"\x00" + leb(tab_size) + leb(selection[0]) + leb(selection[1])
    values += cfg if cfg is not None else config()
    head = leb(sequence) + leb(len(values)) + values
    return b"NP" + head + crc(head)


def window(sequence, tabs, active, rect, slack=b""):
    values = b"\x00" + leb(len(tabs)) + b"".join(uuid.UUID(t).bytes_le for t in tabs)
    values += leb(active) + struct.pack("<6i", *rect) + b"\x00"
    head = leb(sequence) + leb(len(values)) + values
    return b"NP" + head + crc(head) + slack


def guid(prefix, n):
    return f"{prefix}-0000-4000-8000-{n:012x}"


def write(folder, name, data):
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, name), "wb") as f:
        f.write(data)


def damage_crc(data, offset_from_end):
    data = bytearray(data)
    data[len(data) - offset_from_end] ^= 0xFF
    return bytes(data)


# 2026-12-01T08:30:00.1234567Z as a FILETIME.
FILETIME = 134_405_874_001_234_567


def profile():
    tabs = os.path.join(PROFILE, "TabState")
    windows = os.path.join(PROFILE, "WindowState")

    # 1: an untitled tab typed while Notepad ran: "Shopping list" typed, a typo erased with
    # Backspace, a word erased with Delete, a word typed over, and an emoji (two UTF-16 code
    # units) and a Japanese word added.
    t1 = guid("11111111", 1)
    chunks = [chunk(i, 0, c) for i, c in enumerate("Shopping lisst")]
    chunks += [chunk(13, 1), chunk(12, 1), chunk(12, 0, "t")]          # "lisst" -> "list"
    chunks += [chunk(13, 0, ": milk, eggs, bread")]
    chunks += [chunk(21, 1), chunk(21, 1), chunk(21, 1), chunk(21, 1), chunk(21, 1),
               chunk(21, 1)]                                             # Delete: "eggs, "
    chunks += [chunk(21, 5, "rice")]                                     # "bread" typed over
    chunks += [chunk(25, 0, " \U0001F35A"), chunk(28, 0, "\r牛乳")]
    write(tabs, f"{t1}.bin", untitled("", chunks, unsaved=0))

    # 2: an older file tab (two option bytes) that keeps its text, size, time and SHA-256, in
    # UTF-16BE with CR line endings and right-to-left reading order.
    t2 = guid("11111111", 2)
    text = "Plain notes\rSecond line"
    sha = bytes(range(32))
    write(tabs, f"{t2}.bin", file_tab(
        "C:\\Users\\sample\\Documents\\notes-be.txt", text=text, size=48, encoding=3, eol=2,
        filetime=FILETIME, sha256=sha, selection=(5, 11), cfg=config(1, 1, 0, b"\x01\x01")))

    # 3: a modified file tab with two state files: .1.bin has the higher sequence number but
    # a damaged CRC32, so the selection of .0.bin is used.
    t3 = guid("11111111", 3)
    tab3 = file_tab("C:\\Users\\sample\\Documents\\todo.txt", text="call back\rpay rent",
                    size=17, encoding=4, eol=3, filetime=FILETIME + 10_000_000, unsaved=1,
                    selection=(0, 0))
    write(tabs, f"{t3}.bin", tab3)
    write(tabs, f"{t3}.0.bin", state(2, len(tab3), (9, 9), config(0, 0, 1)))
    write(tabs, f"{t3}.1.bin", damage_crc(state(3, len(tab3), (4, 4)), 1))

    # 4: a state file without its tab file.
    t4 = guid("11111111", 4)
    write(tabs, f"{t4}.0.bin", state(1, 200, (7, 7)))
    write(tabs, f"{t4}.1.bin", b"")

    # 5: a state file that describes a tab file of another size: the tab's own values are shown.
    t5 = guid("11111111", 5)
    tab5 = untitled("Draft", selection=(5, 5))
    write(tabs, f"{t5}.bin", tab5)
    write(tabs, f"{t5}.0.bin", state(0, len(tab5) + 10, (1, 2)))

    # The window: .0.bin is current (sequence 7) and lists a tab without a tab file; slack
    # after its CRC32 keeps part of an older tab list. .1.bin is the state before.
    w1 = guid("22222222", 1)
    missing = guid("11111111", 0x99)
    slack = uuid.UUID(missing).bytes_le + b"\x00\x00\x00\x00"
    write(windows, f"{w1}.0.bin",
          window(7, [t1, t2, t3, t4, t5, missing], 1, (-8, 20, 1272, 700, 1280, 680), slack))
    write(windows, f"{w1}.1.bin", window(6, [t1, t2], 0, (0, 0, 800, 600, 800, 600)))


def damaged():
    tabs = os.path.join(DAMAGED, "TabState")
    windows = os.path.join(DAMAGED, "WindowState")
    whole = untitled("Text that is long enough to cut", [chunk(31, 0, " here")])
    path = "C:\\Users\\sample\\Desktop\\cut.txt"
    file_whole = file_tab(path, text="abc", size=3, filetime=FILETIME, unsaved=1)

    cases = {
        # The file ends after the path: the path is kept.
        1: file_whole[:2 + 1 + 1 + 1 + units(path) * 2],
        # The file ends inside the text: the characters read are kept.
        2: whole[:30],
        # The tab's CRC32 does not match (the chunk after it still does).
        3: damage_crc(whole, 4 + len(chunk(31, 0, " here"))),
        # The second of three edit chunks fails its CRC32 check.
        4: untitled("", [chunk(0, 0, "ab"), damage_crc(chunk(2, 0, "cd"), 1), chunk(4, 0, "e")]),
        # An edit chunk points past the end of the text.
        5: untitled("short", [chunk(40, 3, "!")]),
        # An unknown tab type.
        6: b"NP" + leb(0) + leb(7) + bytes(20),
        # Not a Notepad file at all.
        7: b"PK\x03\x04" + bytes(28),
        # Empty.
        8: b"",
        # A path length with too many LEB128 bytes.
        9: b"NP" + leb(0) + leb(1) + b"\x80" * 11 + b"\x00",
        # The last edit chunk is cut inside its text.
        10: untitled("x", [chunk(1, 0, "yz"), chunk(3, 0, "longer")])[:-6],
        # An unpaired UTF-16 surrogate in the text.
        11: untitled("ok \ud800 bad"),
        # A file time past the year 9999.
        12: file_tab(path, text="abc", size=3, filetime=0x7FFF_FFFF_FFFF_FFFF, unsaved=1),
    }
    for n, data in cases.items():
        write(tabs, f"{guid('33333333', n)}.bin", data)

    w = guid("44444444", 1)
    tab = guid("33333333", 4)
    whole_window = window(4, [tab, guid("33333333", 5)], 0, (0, 0, 640, 480, 640, 480))
    # .0.bin ends inside its second tab ID; .1.bin (newer) fails its CRC32 check and has an
    # active tab index past its list.
    write(windows, f"{w}.0.bin", whole_window[:2 + 1 + 1 + 1 + 1 + 16 + 8])
    write(windows, f"{w}.1.bin", damage_crc(window(5, [tab], 3, (0, 0, 640, 480, 640, 480)), 1))


def exported():
    # Copies under other names, for -f: Notepad's files are recognized by their content.
    t = guid("55555555", 1)
    tab = untitled("Exported tab", selection=(3, 3))
    write(EXPORTED, "tab-copy.dat", tab)
    write(EXPORTED, "window-copy.dat",
          window(2, [t], 0, (10, 10, 410, 310, 400, 300)))
    write(EXPORTED, "state-copy.dat", state(4, len(tab), (8, 8)))


def main():
    shutil.rmtree(ROOT, ignore_errors=True)
    profile()
    damaged()
    exported()


if __name__ == "__main__":
    main()
