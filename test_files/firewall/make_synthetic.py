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

"""Write the synthetic Windows Firewall logs in synthetic/ (deterministic).

Run from this folder: python3 -I make_synthetic.py

The files cover the field list of Windows Vista to Windows 10 and Windows 11's (with pid), logs
at a configured path, a header repeated with another field list, other field orders and unknown
fields, unusual headers, every time format, a log whose header was cut off, damaged lines, a log
with only its header, an empty log and an IIS log that must not be taken for a firewall log.
Addresses are from the documentation ranges.
"""

from pathlib import Path

OUT = Path(__file__).resolve().parent / "synthetic"

CLASSIC = (
    "date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack "
    "tcpwin icmptype icmpcode info path"
)
WIN11 = CLASSIC + " pid"


def header(fields, time_format="Local", version="1.5"):
    lines = [f"#Version: {version}", "#Software: Microsoft Windows Firewall"]
    if time_format is not None:
        lines.append(f"#Time Format: {time_format}")
    lines.append(f"#Fields: {fields}")
    # Windows ends the header with an empty line.
    return "\r\n".join(lines) + "\r\n\r\n"


def crlf(lines):
    return "".join(line + "\r\n" for line in lines)


def write(name, data):
    path = OUT / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(data, str):
        data = data.encode("ascii")
    path.write_bytes(data)


# Windows Vista to Windows 10: 17 fields, no pid.
write(
    "vista-to-10/pfirewall.log",
    header(CLASSIC)
    + crlf(
        [
            "2019-03-04 09:15:01 ALLOW TCP 192.0.2.10 198.51.100.20 49701 443 0 - 0 0 0 - - - SEND",
            "2019-03-04 09:15:07 ALLOW TCP 203.0.113.5 192.0.2.10 51000 3389 0 - 0 0 0 - - - RECEIVE",
            "2019-03-04 09:15:09 DROP TCP 203.0.113.66 192.0.2.10 40000 445 52 S 1751392066 0 64240 - - - RECEIVE",
            "2019-03-04 09:15:10 DROP UDP 203.0.113.66 192.0.2.10 5353 137 78 - - - - - - - RECEIVE",
            "2019-03-04 09:15:11 ALLOW UDP 192.0.2.10 192.0.2.1 53001 53 0 - - - - - - - SEND",
            "2019-03-04 09:15:12 DROP ICMP 203.0.113.66 192.0.2.10 - - 60 - - - - 8 0 - RECEIVE",
            "2019-03-04 09:15:13 ALLOW ICMP 2001:db8::10:1 ff02::1:ff08:1 - - 0 - - - - 135 0 - SEND",
            "2019-03-04 09:15:14 ALLOW 2 192.0.2.10 224.0.0.22 - - 0 - - - - - - - SEND",
            "2019-03-04 09:15:20 DROP TCP 192.0.2.10 198.51.100.99 49802 4444 52 S 3054720394 0 65535 - - - SEND",
            "2019-03-04 09:15:21 ALLOW TCP 192.0.2.50 198.51.100.20 50112 80 0 - 0 0 0 - - - FORWARD",
            "2019-03-04 09:15:22 DROP UDP 2001:db8::8:2 2001:db8::10:1 5000 5000 45 - - - - - - - RECEIVE",
            "2019-03-04 09:15:30 INFO-EVENTS-LOST - - - - - - - - - - - - 23 -",
            "2019-03-04 23:59:59 ALLOW TCP 192.0.2.10 198.51.100.20 49999 443 0 - 0 0 0 - - - SEND",
        ]
    ),
)

# A log at a configured path, under a name of the administrator's choice, and its rotated copy.
write(
    "custom-path/domainfw.log.old",
    header(WIN11)
    + crlf(
        [
            "2026-11-30 08:00:01 ALLOW TCP 192.0.2.10 198.51.100.7 52001 445 0 - 0 0 0 - - - SEND 4",
            "2026-11-30 08:00:02 DROP TCP 198.51.100.7 192.0.2.10 49152 5985 52 S 120 0 8192 - - - RECEIVE 4",
        ]
    ),
)
write(
    "custom-path/domainfw.log",
    header(WIN11)
    + crlf(
        [
            "2026-11-30 08:05:00 ALLOW TCP 198.51.100.7 192.0.2.10 49160 3389 0 - 0 0 0 - - - RECEIVE 1288",
            "2026-11-30 08:05:03 ALLOW UDP 192.0.2.10 198.51.100.53 61000 53 0 - - - - - - - SEND 2140",
            "2026-11-30 08:05:09 DROP ICMP 198.51.100.7 192.0.2.10 - - 84 - - - - 8 0 - RECEIVE 4",
        ]
    ),
)

# The header written again later with another field list: the lines after it use the new list.
write(
    "header-repeated.log",
    header(CLASSIC)
    + crlf(
        [
            "2025-06-01 12:00:00 ALLOW TCP 192.0.2.10 198.51.100.20 50000 443 0 - 0 0 0 - - - SEND",
            "2025-06-01 12:00:05 INFO-EVENTS-LOST - - - - - - - - - - - - 4 -",
        ]
    )
    + header(WIN11)
    + crlf(
        [
            "2025-06-01 12:10:00 ALLOW TCP 192.0.2.10 198.51.100.20 50010 443 0 - 0 0 0 - - - SEND 7720",
            "2025-06-01 12:10:05 INFO-EVENTS-LOST - - - - - - - - - - - - 2 -",
            "2025-06-01 12:10:09 DROP UDP 198.51.100.9 192.0.2.10 500 500 120 - - - - - - - RECEIVE 3236",
        ]
    ),
)

# Another field order and fields Windows doesn't write: read by name, unknown ones kept.
write(
    "custom-fields.log",
    "#Version: 1.5\r\n#Software: Microsoft Windows Firewall\r\n#Time Format: Local\r\n"
    "#Fields: time date action protocol src-ip src-port dst-ip dst-port path pid rule-id size info\r\n"
    + crlf(
        [
            "10:00:00 2026-01-02 ALLOW TCP 192.0.2.10 50001 198.51.100.20 443 SEND 5000 {0E2A}-out 0 -",
            "10:00:01 2026-01-02 DROP TCP 203.0.113.9 41000 192.0.2.10 22 RECEIVE 4 - 60 -",
            "10:00:02 2026-01-02 DROP UDP 203.0.113.9 41001 192.0.2.10 161 RECEIVE 4 {77AB}-in 40 -",
        ]
    ),
)

# Unusual but readable: a byte order mark, LF line breaks, directives in lower case, values
# separated by several spaces and tabs, an unknown directive and UTC times.
write(
    "odd-header.log",
    b"\xef\xbb\xbf"
    + (
        "#version: 1.5\n#software: Microsoft Windows Firewall\n#time format: UTC\n"
        "#Remark: copied by a collection tool\n"
        "#fields:   date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid\n"
        "2026-12-01  03:04:05\tALLOW TCP 192.0.2.10 198.51.100.20 50020 443 0 - 0 0 0 - - - SEND 3104\n"
        "\n"
        "   2026-12-01 03:04:06 DROP TCP 203.0.113.70 192.0.2.10 33000 135 52 S 99 0 1024 - - - RECEIVE 1096   \n"
    ).encode("ascii"),
)

# Every time format: none (unknown zone), one this command doesn't know, UTC and Local.
write(
    "time-formats.log",
    "#Version: 2.0\r\n#Software: Microsoft Windows Firewall\r\n#Fields: date time action info\r\n"
    + crlf(["2026-12-02 01:00:00 ALLOW none"])
    + "#Time Format: Solar\r\n"
    + crlf(["2026-12-02 01:00:01 ALLOW solar"])
    + "#Time Format: UTC\r\n"
    + crlf(["2026-12-02 01:00:02 ALLOW utc"])
    + "#Time Format: Local\r\n"
    + crlf(["2026-12-02 01:00:03 ALLOW local"]),
)

# The header was cut off: read in Windows' default field order, by name only.
write(
    "headerless/pfirewall.log",
    crlf(
        [
            "2026-12-03 07:00:00 ALLOW TCP 192.0.2.10 198.51.100.20 50030 443 0 - 0 0 0 - - - SEND",
            "2026-12-03 07:00:01 ALLOW TCP 192.0.2.10 198.51.100.20 50031 443 0 - 0 0 0 - - - SEND 6100",
        ]
    ),
)

# Damaged lines, each a record that keeps what it can and says what is wrong.
malformed = header(WIN11).encode("ascii")
malformed += crlf(
    [
        "2026-02-30 10:00:00 DROP TCP 203.0.113.1 192.0.2.10 1 2 40 S 1 0 1 - - - RECEIVE 4",
        "2026-12-04 24:00:00 DROP TCP 203.0.113.1 192.0.2.10 1 2 40 S 1 0 1 - - - RECEIVE 4",
        "2026-12-04 23:59:60 DROP TCP 203.0.113.1 192.0.2.10 1 2 40 S 1 0 1 - - - RECEIVE 4",
        "26-12-04 10:00:00 ALLOW TCP 203.0.113.1 192.0.2.10 1 2 0 - 0 0 0 - - - RECEIVE 4",
        "2026-12-04 10:00:01 ALLOW TCP 203.0.113.1",
        "2026-12-04 10:00:02 ALLOW TCP 192.0.2.10 198.51.100.20 50040 443 0 - 0 0 0 - - - SEND 4 surplus more",
        "2026-12-04 10:00:03 DROP TCP 203.0.113.999 example.test 65536 -5 big S2 x y z 300 256 - RECEIVE pid",
        "- - DROP UDP 203.0.113.1 192.0.2.10 53 53 60 - - - - - - - RECEIVE 4",
        "garbage",
    ]
).encode("ascii")
malformed += b"2026-12-04 10:00:04 ALLOW TCP 192.0.2.10 198.51.100.20 50041 443 0 - 0 0 0 - - - SEND \xe9\xff\r\n"
malformed += b"2026-12-04 10:00:05 ALLOW TCP 192.0.2.10 198.51.100.20 50042 443 0 - 0 0 0 - - - SEND 4"
malformed += b"\x00" * 16
malformed += b"2026-12-04 10:00:06 DROP TCP 203.0.113.1 192.0.2.10 1 2 40 S 1 0 1 - - - RECEIVE 4\r\n"
malformed += b"2026-12-04 10:00:07 ALLOW " + b"X" * 9000 + b"\r\n"
malformed += b"#Fields: date time action action\r\n"
malformed += b"2026-12-04 10:00:08 ALLOW DROP\r\n"
malformed += b"#Fields: action info\r\n"
malformed += b"ALLOW no-time\r\n"
malformed += b"#Fields: " + WIN11.encode("ascii") + b"\r\n"
malformed += b"2026-12-04 10:00:09 ALLOW TCP 192.0.2.10 198.51.100.20 500"
write("malformed.log", malformed)

# A log with only its header, as Windows leaves it after starting a new log.
write("header-only.log", header(WIN11))

# An empty log.
write("empty/pfirewall.log", b"")

# An IIS log: a W3C header too, but not the firewall's.
write(
    "not-firewall/u_ex261204.log",
    crlf(
        [
            "#Software: Microsoft Internet Information Services 10.0",
            "#Version: 1.0",
            "#Date: 2026-12-04 00:00:00",
            "#Fields: date time s-ip cs-method cs-uri-stem cs-uri-query s-port cs-username c-ip cs(User-Agent) cs(Referer) sc-status sc-substatus sc-win32-status time-taken",
            "2026-12-04 00:00:01 192.0.2.10 GET / - 80 - 203.0.113.5 Mozilla/5.0 - 200 0 0 15",
        ]
    ),
)
