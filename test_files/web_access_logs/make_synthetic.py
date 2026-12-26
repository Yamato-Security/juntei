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

"""Write the files in synthetic/: access logs with the variants, escapes and damage that the lab
servers did not write, rotated and compressed copies, and files that are not access logs, for
`parse-file web-access-logs`. Run it again to get the same bytes:

    python3 -I make_synthetic.py
"""

import gzip
from pathlib import Path

OUT = Path(__file__).resolve().parent / "synthetic"

UA = b'"Mozilla/5.0 (Windows NT 10.0; Win64; x64)"'


def lines(*items, end=b"\n", last=True):
    """Join lines with `end`; `last=False` leaves the last line without a line break."""
    data = end.join(items)
    return data + end if last else data


def gz(data):
    # mtime=0 keeps the bytes the same on every run.
    return gzip.compress(data, compresslevel=9, mtime=0)


# Apache combined, as Apache on Windows writes it (CR LF), with a byte order mark that an editor
# added, and the variants of each field.
APACHE = lines(
    # 1: a byte order mark before the first line.
    b"\xef\xbb\xbf203.0.113.10 - - [25/Dec/2026:23:59:59 +0900] \"GET / HTTP/1.1\" 200 45 \"-\" "
    + UA,
    # 2: a user name with a space.
    b"203.0.113.11 - Jane Analyst [26/Dec/2026:00:00:01 +0900] \"GET /private/ HTTP/1.1\" 200 120 "
    b"\"http://host01/\" " + UA,
    # 3: microseconds (%{usec_frac}t) and a response without a body.
    b"203.0.113.12 - - [26/Dec/2026:00:00:02.123456 +0900] \"GET /a.css HTTP/1.1\" 304 - "
    b"\"http://host01/\" " + UA,
    # 4: a lower-case month name and a half-hour offset.
    b"198.51.100.20 - - [26/dec/2026:05:30:03 +0530] \"HEAD /index.html HTTP/1.0\" 200 - \"-\" "
    b"\"curl/8.11.1\"",
    # 5: a negative half-hour offset whose UTC time is in the next year.
    b"198.51.100.21 - - [31/Dec/2026:15:00:00 -0930] \"GET /new-year.html HTTP/1.1\" 404 196 \"-\" "
    + UA,
    # 6: +13:45 (the Chatham Islands in summer).
    b"198.51.100.22 - - [01/Jan/2027:13:45:00 +1345] \"GET / HTTP/1.1\" 200 45 \"-\" " + UA,
    # 7: an HTTP/0.9 request line.
    b"198.51.100.23 - - [01/Jan/2027:00:00:07 +0000] \"GET /\" 200 45 \"-\" \"-\"",
    # 8: a connection that sent no request.
    b"198.51.100.24 - - [01/Jan/2027:00:00:08 +0000] \"-\" 408 - \"-\" \"-\"",
    # 9: WebDAV.
    b"198.51.100.25 - - [01/Jan/2027:00:00:09 +0000] \"PROPFIND /webdav/ HTTP/1.1\" 207 512 \"-\" "
    b"\"Microsoft-WebDAV-MiniRedir/10.0.26100\"",
    # 10: a request target of *.
    b"198.51.100.26 - - [01/Jan/2027:00:00:10 +0000] \"M-SEARCH * HTTP/1.1\" 400 226 \"-\" \"-\"",
    # 11: Apache's escapes of a quote, a backslash and UTF-8 bytes.
    b"203.0.113.13 - - [01/Jan/2027:00:00:11 +0000] \"GET /search.php?q=\\\"a\\\\b\\\" HTTP/1.1\" 200 "
    b"34 \"-\" \"Mozilla/5.0 \\\"quoted\\\" \\\\ agent caf\\xc3\\xa9\"",
    # 12: control characters, which stay escaped as \xhh.
    b"203.0.113.14 - - [01/Jan/2027:00:00:12 +0000] \"GET / HTTP/1.1\" 200 45 \"-\" "
    b"\"tab\\there\\nnewline\\x01\"",
    # 13: escaped bytes that are not UTF-8, which stay as they are.
    b"203.0.113.15 - - [01/Jan/2027:00:00:13 +0000] \"GET /%ff HTTP/1.1\" 404 196 \"-\" "
    b"\"agent \\xff\\xfe\"",
    # 14: an escape Apache does not write is kept.
    b"203.0.113.16 - - [01/Jan/2027:00:00:14 +0000] \"GET / HTTP/1.1\" 200 45 \"-\" "
    b"\"agent \\q end\"",
    # 15: combined followed by more fields (%D, a quoted header and %{UNIQUE_ID}e).
    b"203.0.113.17 - - [01/Jan/2027:00:00:15 +0000] \"GET / HTTP/1.1\" 200 45 \"-\" " + UA
    + b" 2716 \"-\" rid-01",
    # 16: an IPv6 client posting to a tunnel without a user agent.
    b"2001:db8::7 - - [01/Jan/2027:00:00:16 +0000] \"POST /tunnel.jsp?cmd=connect&target=192.0.2.5&port=3389 "
    b"HTTP/1.1\" 200 0 \"-\" \"-\"",
    # 17: an empty query.
    b"203.0.113.18 - - [01/Jan/2027:00:00:17 +0000] \"GET /index.php? HTTP/1.1\" 500 0 \"-\" " + UA,
    # 18: the last line has no line break.
    b"203.0.113.19 - - [01/Jan/2027:00:00:18 +0000] \"GET /shell.php?cmd=whoami HTTP/1.1\" 200 12 "
    b"\"-\" " + UA,
    end=b"\r\n",
    last=False,
)

# Rotated copies: plain, gzip and gzip with two members (as `cat a.gz b.gz` makes).
ROTATED = [
    lines(
        b"203.0.113.20 - - [24/Dec/2026:10:00:00 +0900] \"GET / HTTP/1.1\" 200 45",
        b"203.0.113.20 - - [24/Dec/2026:10:00:01 +0900] \"GET /favicon.ico HTTP/1.1\" 404 196",
    ),
    lines(
        b"203.0.113.21 - - [23/Dec/2026:10:00:00 +0900] \"GET / HTTP/1.1\" 200 45",
        b"203.0.113.21 - - [23/Dec/2026:10:00:01 +0900] \"GET /download.php?file=../../../etc/passwd HTTP/1.1\" 200 1024",
    ),
]
MULTI_MEMBER = gz(
    lines(b"203.0.113.22 - - [22/Dec/2026:10:00:00 +0900] \"GET / HTTP/1.1\" 200 45")
) + gz(
    lines(
        b"203.0.113.22 - - [22/Dec/2026:10:00:01 +0900] \"GET /about.html HTTP/1.1\" 200 80",
        b"203.0.113.22 - - [22/Dec/2026:10:00:02 +0900] \"GET /contact.html HTTP/1.1\" 200 81",
    )
)

# Nginx combined, with Nginx's escapes (\x22 for a quote, \x5C for a backslash, upper-case hex).
NGINX = lines(
    b"203.0.113.30 - - [26/Dec/2026:09:00:00 -0500] \"GET /search.php?q=\\x22a\\x5Cb\\x22 HTTP/1.1\" 200 34 "
    b"\"-\" \"Mozilla/5.0 \\x22quoted\\x22 \\x5C agent caf\\xC3\\xA9\"",
    b"192.0.2.1 - - [26/Dec/2026:09:00:01 -0500] \"\\x16\\x03\\x01\\x02\\x00\\x01\\x00\\x00\\x01\\xFC\\x03\\x03\" "
    b"400 157 \"-\" \"-\"",
    b"203.0.113.31 - ad\\x22min [26/Dec/2026:09:00:02 -0500] \"GET /private/ HTTP/1.1\" 401 179 \"-\" "
    b"\"curl/8.11.1\"",
    b"203.0.113.32 - - [26/Dec/2026:09:00:03 -0500] \"HEAD / HTTP/1.1\" 200 0 \"-\" \"curl/8.11.1\"",
    b"203.0.113.33 - - [26/Dec/2026:09:00:04 -0500] \"GET /.git/config HTTP/1.1\" 404 153 \"-\" "
    b"\"Mozilla/5.00 (Nikto/2.5.0) (Evasions:None) (Test:000001)\"",
)

# Tomcat combined (AccessLogValve pattern="combined"), with Tomcat's escapes: \" and \\, \f, and
# \uXXXX for other characters, of which those up to \u00ff are request bytes read as ISO-8859-1.
TOMCAT = lines(
    b"203.0.113.40 - - [25/Dec/2026:10:00:00 -0330] \"GET /index.html HTTP/1.1\" 200 42 \"-\" "
    b"\"Mozilla/5.0 \\\"quoted\\\" \\\\ agent caf\\u00c3\\u00a9\"",
    # A name from a Principal can hold any character, including a surrogate pair.
    b"203.0.113.41 - \\u20acuro\\ud83d\\ude00 [25/Dec/2026:10:00:01 -0330] \"GET /manager/html HTTP/1.1\" "
    b"200 2473 \"-\" \"curl/8.11.1\"",
    b"203.0.113.42 - - [25/Dec/2026:10:00:02 -0330] \"GET / HTTP/1.1\" 200 42 \"-\" "
    b"\"form\\ffeed del\\u007f\"",
    # Tomcat writes - for a request target it rejected, and for a connection without a request.
    b"192.0.2.1 - - [25/Dec/2026:10:00:03 -0330] \"GET - HTTP/1.1\" 400 2285 \"-\" \"-\"",
    b"192.0.2.1 - - [25/Dec/2026:10:00:04 -0330] \"-\" 400 - \"-\" \"-\"",
    # A lone surrogate is kept as written.
    b"203.0.113.43 - - [25/Dec/2026:10:00:05 -0330] \"GET / HTTP/1.1\" 200 42 \"-\" \"lone \\ud800 end\"",
)

# Virtual hosts: %v:%p with an IP client, %v with host names (HostnameLookups On) and an IPv6
# client without a port.
VHOSTS = lines(
    b"host01:443 203.0.113.50 - - [26/Dec/2026:12:00:00 +0000] \"GET / HTTP/1.1\" 200 45 \"-\" " + UA,
    b"www.example.com host02.example.org - - [26/Dec/2026:12:00:01 +0000] \"GET / HTTP/1.1\" 200 45 "
    b"\"-\" " + UA,
    b"host01 2001:db8::8 - - [26/Dec/2026:12:00:02 +0000] \"GET /index.html HTTP/1.1\" 200 45",
    b"www.example.com host02.example.org - Jane Analyst [26/Dec/2026:12:00:03 +0000] \"GET /private/ "
    b"HTTP/1.1\" 200 120 \"-\" " + UA,
)

# Host names on both sides without an ident dash to go by: the file's other lines decide.
VOTED = lines(
    b"www.example.com 203.0.113.51 - - [26/Dec/2026:12:30:00 +0000] \"GET / HTTP/1.1\" 200 45",
    b"www.example.com 203.0.113.51 - - [26/Dec/2026:12:30:01 +0000] \"GET /a HTTP/1.1\" 200 45",
    b"www.example.com host03.example.org ident analyst [26/Dec/2026:12:30:02 +0000] \"GET /b HTTP/1.1\" 200 45",
)

# A log under another name, in a folder that names no server: found by its content.
RENAMED = lines(
    b"203.0.113.60 - - [26/Dec/2026:13:00:00 +0000] \"GET /index.php HTTP/1.1\" 200 512 \"-\" " + UA,
    b"203.0.113.60 - - [26/Dec/2026:13:00:01 +0000] \"GET /index.php?id=1%27%20UNION%20SELECT%20username,password%20FROM%20users-- "
    b"HTTP/1.1\" 200 512 \"-\" \"sqlmap/1.9.12#stable (https://sqlmap.org)\"",
)

# Valid lines first, so that the file is recognized, then lines that are not access log lines
# and lines that are, with problems.
MALFORMED = lines(
    *[
        b"203.0.113.70 - - [26/Dec/2026:14:00:%02d +0000] \"GET /page%d.html HTTP/1.1\" 200 100"
        % (i, i)
        for i in range(9)
    ],
    b"203.0.113.71 - - [26/Foo/2026:14:00:10 +0000] \"GET / HTTP/1.1\" 200 1",
    b"203.0.113.71 - - [31/Feb/2026:14:00:11 +0000] \"GET / HTTP/1.1\" 200 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:12 +2400] \"GET / HTTP/1.1\" 200 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:13 +0960] \"GET / HTTP/1.1\" 200 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:60 +0000] \"GET / HTTP/1.1\" 200 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:15 +0000] GET / HTTP/1.1 200 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:16 +0000] \"GET / HTTP/1.1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:17 +0000] \"GET / HTTP/1.1\" 2000 1",
    b"203.0.113.71 - - [26/Dec/2026:14:00:18 +0000] \"GET / HTTP/1.1\" 200 12a",
    b"203.0.113.71 - [26/Dec/2026:14:00:19 +0000] \"GET / HTTP/1.1\" 200 1",
    b"a line without a time",
    b"",
    # Read, with a problem each: a raw byte that is not UTF-8, a quote that is not escaped in
    # the request, and a user agent without its closing quote.
    b"203.0.113.72 - - [26/Dec/2026:14:00:20 +0000] \"GET /caf\xe9 HTTP/1.1\" 404 196",
    b"203.0.113.72 - - [26/Dec/2026:14:00:21 +0000] \"GET /a?b=\"c\" HTTP/1.1\" 404 196",
    b"203.0.113.72 - - [26/Dec/2026:14:00:22 +0000] \"GET / HTTP/1.1\" 200 45 \"-\" \"cut off",
    b"203.0.113.72 - - [26/Dec/2026:14:00:23 +0000] \"GET / HTTP/1.1\" 200 45 \"-\"x",
)

FILES = {
    "C/Apache24/logs/access.log": APACHE,
    "C/Apache24/logs/access.log.1": ROTATED[0],
    "C/Apache24/logs/access.log.2.gz": gz(ROTATED[1]),
    "C/Apache24/logs/access.log.3.gz": MULTI_MEMBER,
    "C/Apache24/logs/vhost_access.log": VHOSTS,
    "C/Apache24/logs/voted_access.log": VOTED,
    "C/Apache24/logs/malformed_access.log": MALFORMED,
    "C/nginx/logs/access.log": NGINX,
    "C/tomcat/logs/localhost_access_log.2026-12-25.txt": TOMCAT,
    "C/sites/shop/web.log": RENAMED,
    # Not access logs.
    "C/Apache24/logs/error.log": lines(
        b"[Sat Dec 26 10:00:00.123456 2026] [core:error] [pid 1234:tid 5678] [client 203.0.113.60:50000] "
        b"AH00126: Invalid URI in request GET /..%2f..%2f HTTP/1.1",
        b"[Sat Dec 26 10:00:01.000001 2026] [mpm_winnt:notice] [pid 1234:tid 400] AH00354: Child: Starting 150 worker threads.",
    ),
    "C/Windows/Logs/CBS/CBS.log": lines(
        b"2026-12-26 10:00:00, Info                  CBS    TI: --- Initializing Trusted Installer ---",
        b"2026-12-26 10:00:00, Info                  CBS    Starting TrustedInstaller initialization.",
        end=b"\r\n",
    ),
    "C/inetpub/logs/LogFiles/W3SVC1/u_ex261226.log": lines(
        b"#Software: Microsoft Internet Information Services 10.0",
        b"#Version: 1.0",
        b"#Date: 2026-12-26 10:00:00",
        b"#Fields: date time s-ip cs-method cs-uri-stem cs-uri-query s-port cs-username c-ip cs(User-Agent) cs(Referer) sc-status sc-substatus sc-win32-status time-taken",
        b"2026-12-26 10:00:00 192.0.2.10 GET / - 80 - 203.0.113.80 Mozilla/5.0 - 200 0 0 15",
        end=b"\r\n",
    ),
    "C/Users/analyst/notes/access_notes.txt": lines(
        b"Remote access notes for host01 [26/Dec/2026]",
        b"Ask about the VPN account.",
    ),
    "C/Users/analyst/empty.log": b"",
    # Under a name that directory input does not read (given with -f).
    "other/requests.txt": RENAMED,
    # A gzip file cut off in its second half.
    "other/corrupt_access.log.gz": gz(
        b"".join(
            b"203.0.113.90 - - [26/Dec/2026:15:%02d:%02d +0000] \"GET /item/%04d HTTP/1.1\" 200 %d\n"
            % (i // 60, i % 60, i, 1000 + i * 7)
            for i in range(400)
        )
    )[:1500],
}


def main():
    for name, data in FILES.items():
        path = OUT / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


if __name__ == "__main__":
    main()
