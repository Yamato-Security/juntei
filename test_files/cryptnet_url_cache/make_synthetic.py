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

"""Write the synthetic CryptnetUrlCache test files.

The MetaData files have the layout Windows writes: a 116-byte header (its size, two constant
values, the URL's size, the last sync time, then CRYPTNET_URL_CACHE_PRE_FETCH_INFO,
CRYPTNET_URL_CACHE_FLUSH_INFO and CRYPTNET_URL_CACHE_RESPONSE_INFO with the ETag's size, and the
content size), the URL and the ETag in UTF-16LE with their NULs. Each file is named after the MD5
of its URL in UTF-16LE, an OCSP response's as `<hash>_<MD5>`. The content is made up: the
executable is only an `MZ` header with text, not a program.

Run from anywhere: python3 test_files/cryptnet_url_cache/make_synthetic.py
"""

import datetime
import hashlib
import os
import shutil
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "synthetic")
EPOCH = datetime.datetime(1601, 1, 1, tzinfo=datetime.timezone.utc)

USER = "C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache"
APP = (
    "C/Users/alice/AppData/Local/Packages/Microsoft.WindowsStore_8wekyb3d8bbwe"
    "/AC/Microsoft/CryptnetUrlCache"
)
SYSTEM = "C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache"
NETWORK = "C/Windows/ServiceProfiles/NetworkService/AppData/LocalLow/Microsoft/CryptnetUrlCache"
DAMAGED = "damaged/CryptnetUrlCache"


def ft(text):
    """A UTC time (`YYYY-MM-DD HH:MM:SS[.fffffff]`) as a FILETIME; 0 for an empty string."""
    if not text:
        return 0
    whole, _, fraction = text.partition(".")
    t = datetime.datetime.strptime(whole, "%Y-%m-%d %H:%M:%S").replace(
        tzinfo=datetime.timezone.utc
    )
    seconds = int((t - EPOCH).total_seconds())
    return seconds * 10_000_000 + int((fraction or "0").ljust(7, "0"))


def utf16z(text):
    return (text + "\0").encode("utf-16-le") if text else b""


def url_md5(url):
    return hashlib.md5(url.encode("utf-16-le")).hexdigest().upper()


def metadata(
    url,
    size,
    sync,
    object_type=0,
    error=0,
    this_update="",
    next_update="",
    publish="",
    exempt=0,
    response_type=1,
    validated=False,
    last_modified="",
    max_age=0,
    etag="",
    proxy_id=0,
    sizes=(112, 40, 16, 32),
):
    u, e = utf16z(url), utf16z(etag)
    flags = 0x8000 if validated else 0
    header = struct.pack(
        "<IIIIQ" "IIIIQQQ" "IIQ" "IHHQIIII" "I",
        sizes[0], 0x20020101, 1, len(u), ft(sync),
        sizes[1], object_type, error, 0, ft(this_update), ft(next_update), ft(publish),
        sizes[2], exempt, ft(next_update),
        sizes[3], response_type, flags, ft(last_modified), max_age, len(e), proxy_id, 0,
        size,
    )
    assert len(header) == 116
    return header + u + e


PE = (
    b"MZ\x90\x00\x03\x00\x00\x00\x04\x00\x00\x00\xff\xff\x00\x00"
    + b"Juntei test file: an MZ header only, not a program.\r\n".ljust(496, b"\0")
)
SCRIPT = b"Write-Output 'Juntei test file: not a real stage.'\r\n"
CERT = bytes([0x30, 0x82, 0x01, 0x00]) + bytes(range(256))  # one DER SEQUENCE
OCSP = bytes([0x30, 0x81, 0x90]) + bytes(0x90)
CRL = bytes([0x30, 0x82, 0x02, 0x00]) + bytes(512)
CAB = b"MSCF\0\0\0\0" + bytes(120)
ORPHAN = b"Juntei test file: a Content file without its MetaData file.\r\n"

# (cache folder, file name or None for the MD5 of the URL, MetaData bytes, Content bytes or None)
ENTRIES = []


def add(folder, url, content, name=None, **fields):
    data = metadata(url, len(content) if content is not None else fields.pop("size", 0), **fields)
    ENTRIES.append((folder, name or url_md5(url), data, content))


# alice: certutil -urlcache downloads, a certificate, an OCSP response and a quarantined payload.
add(
    USER, "http://198.51.100.23/tools/agent.exe", PE,
    sync="2024-03-05 09:14:22.1234567", last_modified="2024-03-04 22:01:13",
    etag='"5f2a-61c3b0e4d2a40"', proxy_id=0x5A3C19E2,
)
add(
    USER, "https://files.example.org/stage/run.ps1", SCRIPT,
    sync="2024-03-05 09:16:40.5", last_modified="2024-03-01 08:00:00",
)
add(
    USER, "http://pki.example.com/certs/ExampleCodeSigningCA2023.crt", CERT,
    sync="2024-03-01 12:00:05", last_modified="2023-04-11 05:48:17",
)
ocsp_url = (
    "http://ocsp.example.com/MFEwTzBNMEswSTAJBgUrDgMCGgUABBQSNFZ4mrze8BI0VniavN7wEjRWeAQUq83vASNFZ4"
    "mrze8BI0VniavN7wECEAq83vASNFZ4mrze8BI0VniQ%3D"
)
add(
    USER, ocsp_url, OCSP, name="1F2E3D4C5B6A79880102030405060708_" + url_md5(ocsp_url),
    sync="2024-03-05 08:59:01", object_type=3, error=50,
    this_update="2024-03-04 16:47:19", next_update="2024-03-11 16:47:19",
    response_type=0, max_age=3600,
)
add(
    USER, "http://198.51.100.23/tools/archive.zip", None, size=48213,
    sync="2024-03-05 09:15:03", last_modified="2024-03-04 22:05:40",
)

# The Microsoft Store app's AppContainer cache.
app_ocsp = (
    "http://ocsp.example.net/ocsp/MFQwUjBQME4wTDAJBgUrDgMCGgUABBTe3q2+796tvu/erb7v3q2+796tvgQUESIzRF"
    "Vmd4iZqrvM3e7/ABEiM0QCEzMAAAAAAAAAAAAAAAAAAAAAAAE%3D"
)
add(
    APP, app_ocsp, OCSP, name="A0B1C2D3E4F5061728394A5B6C7D8E9F_" + url_md5(app_ocsp),
    sync="2024-03-04 11:08:37", object_type=3, error=50,
    this_update="2024-03-03 23:15:50", next_update="2024-03-10 23:15:50",
    response_type=0, last_modified="2024-03-03 23:15:50", max_age=600,
)

# SYSTEM: a CRL and two of Windows Update's certificate trust list CABs.
add(
    SYSTEM, "http://crl.example.com/ExampleRootCA.crl", CRL,
    sync="2024-03-02 13:26:58", object_type=2, error=4304,
    this_update="2024-02-28 09:03:31", next_update="2024-03-20 09:03:31",
    validated=True, last_modified="2024-02-28 10:11:06", max_age=1800, etag='"3e1f-60f2a9b7c4d10"',
)
add(
    SYSTEM,
    "http://ctldl.windowsupdate.com/msdownload/update/v3/static/trustedr/en/disallowedcertstl.cab?f07d8f8e8f6dc1a0",
    b"", sync="2023-11-20 14:37:52", object_type=6,
    this_update="2024-03-05 04:51:36", next_update="2024-03-05 20:51:36",
    publish="2024-03-05 18:51:36", exempt=0xFFFFFFFF, response_type=0,
)
add(
    SYSTEM,
    "http://ctldl.windowsupdate.com/msdownload/update/v3/static/trustedr/en/pinrulesstl.cab?4b7cd9e0a91fe2f8",
    CAB, sync="2024-03-05 04:52:09", object_type=7,
    this_update="2024-03-05 02:29:44", next_update="2024-03-05 18:29:44",
    publish="2024-03-05 16:29:44", exempt=0xFFFFFFFF, validated=True,
    last_modified="2022-09-13 08:24:30", max_age=3600, etag='"c0ffee12ab34cd5:0"', proxy_id=0x47D10B6E,
)

# NetworkService: an OCSP response waiting for its pre-fetch.
ns_ocsp = (
    "http://ocsp.example.org/MFQwUjBQME4wTDAJBgUrDgMCGgUABBRVVVVVVVVVVVVVVVVVVVVVVVVVVQQUZmZmZmZmZmZm"
    "ZmZmZmZmZmZmZmYCEwd3d3d3d3d3d3d3d3d3d3d3d3c%3D"
)
add(
    NETWORK, ns_ocsp, OCSP, name="9C8B7A6F5E4D3C2B1A09F8E7D6C5B4A3_" + url_md5(ns_ocsp),
    sync="2024-03-05 05:44:26", object_type=3,
    this_update="2024-03-05 05:12:08", next_update="2024-03-12 04:12:08",
    response_type=0, last_modified="2024-03-05 05:12:08", max_age=86400, proxy_id=0x1B6F93C4,
)

# Damaged files, in a cache folder of their own.
good = metadata("http://198.51.100.40/x.bin", 16, "2024-03-06 10:00:00")
ENTRIES.append((DAMAGED, "0123456789ABCDEF0123456789ABCDEF", good[:60], None))
past = bytearray(metadata("http://198.51.100.40/long.bin", 0, "2024-03-06 10:00:01"))
struct.pack_into("<I", past, 0x0C, 4096)
ENTRIES.append((DAMAGED, url_md5("http://198.51.100.40/long.bin"), bytes(past), None))
other = metadata(
    "http://198.51.100.40/layout.bin", 0, "2024-03-06 10:00:02", sizes=(112, 48, 16, 32)
)
ENTRIES.append((DAMAGED, url_md5("http://198.51.100.40/layout.bin"), other, b""))
renamed = metadata("http://198.51.100.40/renamed.exe", 600, "2024-03-06 10:00:03")
ENTRIES.append((DAMAGED, "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF", renamed, PE))


def main():
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    for folder, name, data, content in ENTRIES:
        meta = os.path.join(OUT, folder, "MetaData")
        os.makedirs(meta, exist_ok=True)
        with open(os.path.join(meta, name), "wb") as f:
            f.write(data)
        if content is not None:
            cont = os.path.join(OUT, folder, "Content")
            os.makedirs(cont, exist_ok=True)
            with open(os.path.join(cont, name), "wb") as f:
                f.write(content)
    cont = os.path.join(OUT, USER, "Content")
    with open(os.path.join(cont, "0F1E2D3C4B5A69788796A5B4C3D2E1F0"), "wb") as f:
        f.write(ORPHAN)


if __name__ == "__main__":
    main()
