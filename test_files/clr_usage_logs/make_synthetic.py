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

"""Write the synthetic CLR usage logs in synthetic/.

Run from this folder: python3 -I make_synthetic.py

Each file is a damaged or unusual variant of a log the .NET Framework 4 runtime wrote on the
Windows 11 lab VM (windows11/), or a layout the runtime uses that the VM runs did not produce.
It writes next to itself and prints each file's SHA-256.
"""

import hashlib
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "synthetic"
PROFILE = OUT / "C" / "Users" / "analyst" / "AppData" / "Local"
LOGS = PROFILE / "Microsoft" / "CLR_v4.0" / "UsageLogs"
PACKAGE = PROFILE / "Packages" / "Example.Ledger_1a2b3c4d5e6f7" / "AC" / "Microsoft" / "CLR_v4.0" / "UsageLogs"

NI = r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64"
HEAD = ['1,"fusion","GAC",0', '1,"WinRT","NotApp",1']
SYSTEM = (
    '3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089",'
    rf'"{NI}\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0'
)
CORE = (
    '3,"System.Core, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089",'
    rf'"{NI}\System.Core\afaaed68267a163290455d148a5fdf28\System.Core.ni.dll",0'
)
XML = (
    '3,"System.Xml, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089",'
    rf'"{NI}\System.Xml\6e72ce0c54e49e4de9f5d31a5e86833d\System.Xml.ni.dll",0'
)
GOOD = HEAD + [SYSTEM, CORE, XML]


def crlf(lines):
    return "".join(line + "\r\n" for line in lines).encode("utf-8")


def files():
    good = crlf(GOOD)
    yield LOGS / "empty.exe.log", b""
    yield LOGS / "nul-filled.exe.log", b"\0" * 4096
    # Cut in the middle of the last line, as a copy that stopped early would be.
    yield LOGS / "truncated.exe.log", good[: len(good) - 40]
    # A good log followed by the NUL bytes of a cluster that was never written.
    yield LOGS / "nul-padded.exe.log", good + b"\0" * 1000
    # Bytes that are not UTF-8 in an assembly name.
    yield LOGS / "non-utf8.exe.log", crlf(HEAD) + (
        b'2,"Ledger\xff\xfeTools, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null",0\r\n'
    ) + crlf([SYSTEM])
    # A copy saved by another tool: UTF-16LE with a byte order mark, and UTF-8 with one.
    yield LOGS / "utf16le-bom.exe.log", b"\xff\xfe" + "".join(
        line + "\r\n" for line in GOOD
    ).encode("utf-16-le")
    yield LOGS / "utf8-bom.exe.log", b"\xef\xbb\xbf" + good
    yield LOGS / "lf-only.exe.log", "".join(line + "\n" for line in GOOD).encode()
    # One very long assembly name (60,000 characters) between two good lines.
    long_name = "Ledger" + "X" * 60000
    yield LOGS / "long-line.exe.log", crlf(
        HEAD + [SYSTEM, f'2,"{long_name}, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null",0', CORE]
    )
    # Lines the runtime doesn't write: an unknown type, bad quoting, a bad context number, an
    # undeclared context, a blank line, a type 2 line with two values and a type 3 line with one.
    yield LOGS / "malformed.exe.log", crlf(
        HEAD
        + [
            SYSTEM,
            '7,"Unknown.Type",0',
            "2,Unquoted.Name,0",
            '2,"Ledger.Core, Version=1.0.0.0",zero',
            '2,"Ledger.Data, Version=1.0.0.0",5',
            "",
            '2,"Two","Values",0',
            '3,"One.Value",0',
            "not a usage log line",
            CORE,
        ]
    )
    # x86 native images in the x64 runtime's folder.
    yield LOGS / "mixed-architecture.exe.log", crlf(
        HEAD + [SYSTEM, CORE.replace("NativeImages_v4.0.30319_64", "NativeImages_v4.0.30319_32")]
    )
    # A packaged app's log, below its package's AC folder.
    yield PACKAGE / "Ledger.exe.log", good
    # The NGen service's own log beside UsageLogs: not a usage log, and not selected.
    yield LOGS.parent / "ngen.log", b"Synthetic NGen service log line\r\n"
    # A log outside a CLR_* folder: read only with -f.
    yield OUT / "loose" / "UsageLogs" / "Loose.exe.log", good


def main():
    for path, data in files():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        print(hashlib.sha256(data).hexdigest(), path.relative_to(HERE).as_posix())


if __name__ == "__main__":
    main()
