# Web server access log test files

A public Apache test log and a public Nginx log with their licenses beside them, access logs that
Apache httpd, Nginx and Apache Tomcat wrote for these tests and a set of unusual, damaged and
unrelated files written by `make_synthetic.py`. `tests/web_access_logs_cli.rs` checks
`parse-file web-access-logs` on all of them, and on plaso's log against plaso's own expected
values.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/apache_access.log`, commit 5db413214ba662a7ad73c3e5529b4d9a8ebf064c (last changed in 4356f3d7, 2022-09-10). Unmodified | Apache-2.0, `plaso/LICENSE` (plaso has no NOTICE file) | plaso's `tests/parsers/text_plugins/apache_access.py`: 14 entries, a warning for line 8 and the request, referer, user agent, status, size, client address, server name, port, user and time of the entries it checks |
| `museum/` | The [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)'s `Linux/GeminiIntrusion/apache/Nginx Access Logs` and `Linux/GeminiIntrusion/var/log/apache2/modsec_audit.log`, commit b26e860e0168a47870da9ce8e7681b87691c7ab7 (both last changed on 2026-05-11, in 135754b0 and 10dd2e9c). Unmodified. The scenario's README says that Gemini wrote these logs, so they are synthetic, not from a real server | MIT, `museum/LICENSE` | Five Nginx combined lines, read by eye; the ModSecurity audit log is not an access log |
| `lab/` | Written by the servers below for these tests, then sanitized (below) and put in the folders where the servers keep them on Windows | RPL-1.5, like Juntei | Each server's documented format and the independent reading below |
| `synthetic/` | Written by `python3 -I make_synthetic.py` (deterministic): the variants, escapes and damage the lab servers did not write, rotated and gzip copies and files that are not access logs | RPL-1.5, like Juntei | Its own values |

## How the `lab/` files were made

The servers ran unprivileged on aarch64 Linux, listening on 127.0.0.1 ports 18081 to 18084:

- Apache httpd 2.4.71 (Debian's `apache2-bin` 2.4.71-1, unpacked with `apt-get download` and
  `dpkg -x`), twice: once with `TZ=Asia/Tokyo` (+09:00) and once with `TZ=Asia/Kolkata` (+05:30).
- Nginx 1.30.6 (Debian's `nginx` 1.30.6-6, unpacked the same way) with `TZ=America/New_York`
  (-05:00).
- Apache Tomcat 10.1.63 (the Apache binary release, SHA-512 checked) on OpenJDK 25.0.5.1 with
  `-Duser.timezone=America/St_Johns` (-03:30) and a Japanese locale.

A Python script sent the same 29 requests to each server on raw sockets, one a second, followed by
the first bytes of a TLS handshake: an ordinary page, a HEAD request, a missing page, a range
request (206), a protected folder without, with a right and with a wrong password (user
`analyst`), sqlmap's SQL injection, a Nikto request for `/.git/config`, path traversal
(`../../../etc/passwd`, `/cgi-bin/../../../../windows/win.ini`, `/..%2f..%2fwinsxs/`), cross-site
scripting, template injection, a Java expression payload, `/aspnet_webadmin/`, the 8.3 name
`/WEB~1.CON`, a web shell (`shell.php?cmd=whoami`, `cmd=net+user` and a POST), a Windows path in a
parameter, a ReGeorg-style POST from 2001:db8::7 without a user agent or referer, a request line
with raw UTF-8, one with a quote and a backslash, a user agent with quotes, a backslash and UTF-8,
`OPTIONS *`, HTTP/1.0 without a Host header and a 2,000-character query. Each request carried its
client address in `X-Forwarded-For`, which mod_remoteip, Nginx's realip module and Tomcat's
`RemoteIpValve` (with `requestAttributesEnabled="true"` on the AccessLogValve) logged as the client.
The site had `index.html`, a protected `private/` folder and static placeholder files for the
attack targets, so that rules that ignore 404 responses see a success.

| File | Server and format |
| --- | --- |
| `lab/C/xampp/apache/logs/access.log` | Apache (+09:00), `combined` |
| `lab/C/Apache24/logs/access.log` | Apache (+09:00), `common` |
| `lab/C/Apache24/logs/extra_access.log` | Apache (+09:00), `common` followed by `%D "%{X-Request-Id}i"` |
| `lab/C/Apache24/logs/io_access.log` | Apache (+09:00), `combined` followed by mod_logio's `%I %O` |
| `lab/C/Program Files/Apache Software Foundation/Apache2.4/logs/access.log` | Apache (+05:30), `vhost_common` (`%v ...`) |
| `lab/C/Program Files/Apache Software Foundation/Apache2.4/logs/other_vhosts_access.log` | Apache (+05:30), Debian's `vhost_combined` (`%v:%p ... %O`) |
| `lab/C/nginx-1.30.6/logs/access.log` | Nginx (-05:00), the predefined `combined` |
| `lab/C/nginx-1.30.6/logs/main_access.log` | Nginx (-05:00), the `main` format of the Windows `nginx.conf` (`combined` and `"$http_x_forwarded_for"`) |
| `lab/C/Program Files/Apache Software Foundation/Tomcat 10.1/logs/localhost_access_log.2026-12-26.txt` | Tomcat (-03:30), the AccessLogValve pattern of the default `server.xml` (`%h %l %u %t "%r" %s %b`) |
| `lab/C/xampp/tomcat/logs/localhost_access_log.2026-12-26.txt` | Tomcat (-03:30), `pattern="combined"` (written as `combined_access_log.2026-12-26.txt` and renamed) |

What the servers wrote differently: Apache writes bytes as `\xhh` and quotes as `\"`; Nginx writes
`\xHH` for both (`\x22` for a quote, `\x5C` for a backslash); Tomcat writes `\"`, `\\` and
`\u00hh`, one per byte of the header, which it reads as ISO-8859-1. Tomcat refused the request
lines with raw UTF-8 and with a quote (`"GET - HTTP/1.1" 400`) and logged the TLS bytes as `"-"`.
Apache and Tomcat write `-` for the size of a HEAD response, Nginx `0`. Some lines were written
before the forwarded address was applied, so they hold the server's own address: the TLS bytes on
every server; Nginx's two traversal requests and `OPTIONS *`, answered with 400 before it read the
headers; and Tomcat's two refused request lines and `OPTIONS *`, which no web application
handles.

Sanitizing: the server's own address 127.0.0.1, which those lines held, was replaced by
192.0.2.1 (one line in each Apache file and four in each Nginx and Tomcat file). The host name is
`host01` and every other address is from the documentation ranges, as sent.

## `synthetic/`

| File | What it holds |
| --- | --- |
| `C/Apache24/logs/access.log` | Apache combined with CR LF line breaks, a byte order mark, a user name with a space, microseconds, a lower-case month, offsets of +05:30, -09:30 (a UTC time in the next year) and +13:45, an HTTP/0.9 request, a `"-"` request, PROPFIND, `M-SEARCH *`, Apache's escapes (`\"`, `\\`, `\xhh`, `\t`, `\n`), escaped bytes that are not UTF-8, an escape Apache does not write (`\q`), fields after the user agent, an IPv6 client, an empty query and a last line without a line break |
| `C/Apache24/logs/access.log.1`, `access.log.2.gz`, `access.log.3.gz` | Rotated copies: plain, gzip and gzip with two members |
| `C/Apache24/logs/vhost_access.log` | `%v:%p` with a client address, `%v` with host names on both sides (HostnameLookups On), an IPv6 client and a user name with a space after a virtual host |
| `C/Apache24/logs/voted_access.log` | A line whose virtual host only the file's other lines tell (host names on both sides and an ident) |
| `C/Apache24/logs/malformed_access.log` | Nine lines, then lines that are not access log lines (a month, a day, an offset and a second that do not exist, no quotes, an unterminated request, a four-digit status, a size with a letter, too few fields, no time), an empty line and four lines that are read with a problem: a raw byte that is not UTF-8, a request with quotes that are not escaped, a user agent without its closing quote and text after a quoted field |
| `C/nginx/logs/access.log` | Nginx's escapes (`\x22`, `\x5C`, `\xC3\xA9`), TLS bytes, a user name with a quote, a HEAD request of size 0 and Nikto's user agent |
| `C/tomcat/logs/localhost_access_log.2026-12-25.txt` | Tomcat's escapes: `\u00hh` bytes of UTF-8, `\u20ac` and a surrogate pair in a user name, `\f`, `\u007f`, `GET -`, a `"-"` request and a lone surrogate |
| `C/sites/shop/web.log` | An access log under another name in a folder that names no server (found by its content) |
| `C/Apache24/logs/error.log`, `C/Windows/Logs/CBS/CBS.log`, `C/inetpub/logs/LogFiles/W3SVC1/u_ex261226.log`, `C/Users/analyst/notes/access_notes.txt`, `C/Users/analyst/empty.log` | Files that are not access logs: an Apache error log, a Windows servicing log, an IIS W3C log, notes with a bracketed date and an empty file |
| `other/requests.txt` | The renamed log under a name that directory input does not read (given with `-f`) |
| `other/corrupt_access.log.gz` | A gzip file cut off in the middle |

A line longer than 1 MiB is written by the test itself.

## Independent checks

An independent reading written in Python for the comparison (it shares no code or logic with
Juntei) matches each line with regular expressions built from the servers' documented formats,
decodes the escapes with the rules of the server that wrote the file (from Apache's
`ap_escape_logitem`, Nginx's `ngx_http_log_escape` and Tomcat 10.1.63's
`AbstractAccessLogValve.escapeAndAppend`) and reads the times with Python's `datetime`; it is told
each file's server and virtual host lines instead of guessing them. On the 23 access logs of all
four folders, 391 lines, it finds the same 11 lines that are not access log lines and the same 18
values in each of the other 380 lines (6,840 values), and the CSV output holds the same values as
the JSONL (9,384 cells), which is the same as the JSON.

plaso's expected values: the 14 entries plaso reads have the values its tests check. plaso does
not read line 8, whose user agent has no closing quote; Juntei keeps that line as a common line
and reports the rest in `Problems`. plaso keeps `\"` in values as logged, where Juntei decodes it.

Sigma: the requests of every file, as the independent reading has them, were written into an IIS
W3C log with the same fields (spaces written as `+`, as IIS does) and scanned with
`parse-file iis --sigma`. The 20 bundled detection rules without a service apply to both, and they
gave the same 148 alerts on the same 362 requests. The IIS scan also gave 127 alerts from the
rules for the IIS service, which an access log scan leaves out.

On 3,000 copies of these files with random bytes changed, inserted or cut off (one in ten
compressed, half of those cut short), Juntei read every file without stopping.

SHA-256:

```
f3bf2489e6db9127d1a9e7d6985ea69b4324269b618eb9106797d9898cbe43e4  lab/C/Apache24/logs/access.log
1dd2d9834c6f6a950c854936d22db9fd4353f9118f73b2cdd5d69a236015168b  lab/C/Apache24/logs/extra_access.log
725e4ae9fff11dae50da623a7e752334235aa15ab5075fad51b35272e8551785  lab/C/Apache24/logs/io_access.log
b897a6a5a918bda9c19c26482fce1333e80e9c2615b3754ac54b84b91a8025bf  lab/C/nginx-1.30.6/logs/access.log
05e28ca11559ff69409c3bb5488ea8790b77fed0c891aa55304178f82835a17d  lab/C/nginx-1.30.6/logs/main_access.log
058aff2865d8790f70bcb476bfa379f26cd0b84e32d57460977a707081e0e4fb  lab/C/Program Files/Apache Software Foundation/Apache2.4/logs/access.log
e4d960908a3da7f51332c117995eb2fd1f95741ecf41e0ea7b22a109d87087a1  lab/C/Program Files/Apache Software Foundation/Apache2.4/logs/other_vhosts_access.log
249459215f2f2582990989bec64ce8fd67caaba68187293a018e418cc5cde01b  lab/C/Program Files/Apache Software Foundation/Tomcat 10.1/logs/localhost_access_log.2026-12-26.txt
af9fd07bf6d22cd71a59ea52d5acd8e41ad1175eb25e577f03338ec612236290  lab/C/xampp/apache/logs/access.log
88f2617fd539faeff48dea9546b7b3f249fc501244f6debf749920e418779854  lab/C/xampp/tomcat/logs/localhost_access_log.2026-12-26.txt
41aaa7bec9ddee674344bc6cad6ac40d2fe48cef6de8287d32ea6b35520dacd1  museum/LICENSE
968b1e450adc5638f9f1475a4057839ea6cd4b8daf6df301cba1fe4d931545f6  museum/Linux/GeminiIntrusion/apache/Nginx Access Logs
c3e62f33e72c825964233e0f7d203d1819464bbc7a9d74e1740c7342f90fc082  museum/Linux/GeminiIntrusion/var/log/apache2/modsec_audit.log
62ba15cfe14ccef60ee370837e5c695a045da1edd08c59304de2533389aab079  plaso/apache_access.log
cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30  plaso/LICENSE
```

The `synthetic/` files are written again, byte for byte, by `python3 -I make_synthetic.py`.
