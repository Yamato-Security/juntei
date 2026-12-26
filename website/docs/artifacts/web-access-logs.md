# Web Access Logs

## What the logs record

Apache httpd, Nginx and Apache Tomcat write one line per request to their access logs. On Windows
they are installed with XAMPP or WampServer, from the Apache Lounge and nginx.org builds or as
part of Java applications that bundle Tomcat. Most installations keep the default formats, which are all
variants of the Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` in Apache and Tomcat): the client address, the ident (almost always `-`),
  the HTTP authentication user, the time with the server's UTC offset, the request line, the
  status and the size of the response body.
- **Combined** (`combined` in all three servers): the same, then the `Referer` and `User-Agent`
  headers in quotes.
- **Virtual host**: Apache's `vhost_common` and Debian's `vhost_combined` put the site name, or
  `name:port`, in front.
- **Extra fields**: anything a custom format adds after these fields. Examples are the time
  taken, mod_logio's byte counts and the forwarded address (`"$http_x_forwarded_for"`) that the
  `main` format of Nginx's Windows `nginx.conf` adds.

<span class="evidence-strength">Best conclusion:</span> a client at the logged address sent the
logged request line to the server at the logged time, and the server answered with the logged
status and size. The log does not show the request body or what the application did with the
request.

## Location and collection

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Administrators often move logs to another drive or name them after the site, so Juntei recognizes
access logs by their content. Directory input and `auto-parse` read the first 16 KiB of every
file whose name looks like a log: a `.log` file and its rotated copies (`access.log.1`,
`access.log.2.gz`), or a file with `access` in its name that has no extension, a `.txt` extension
or a rotation number or date (`access_log`, `ssl_access_log-20261226`,
`localhost_access_log.2026-12-26.txt`). The file is read when at least one of its first 16 lines
is an access log line and no fewer than half of them are, so error logs, IIS logs and other
`.log` files are left alone. Gzip-compressed copies are read the same way. Use `-f` for a log with
any other name.

The server is taken from the file name (`nginx_access.log`, `tomcat_access.log`, Tomcat's
`<prefix>_access_log.<date>.txt`) or from the nearest of the four folders above it that names one
(`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`,
`/var/log/nginx`, `/var/log/httpd`). A log under another name in another folder is still read,
with an empty `Server`.

Collect the whole `logs` folder, including the rotated and compressed copies. Disk-image staging
copies the files with `access` in their names from server folders, and any other file with one of
the names above whose start is an access log.

Dated rotations such as `access.log-20261226.gz` are checked too. When the first request is longer
than the part of the file Juntei reads to recognize a log, only its start is checked there, and the
whole line is checked when the file is parsed.

## Analyst cautions

- **The client address is the connection's.** Behind a reverse proxy or load balancer it is the
  proxy's, unless the server was set up to log the forwarded address (mod_remoteip, Nginx's
  realip module or Tomcat's `RemoteIpValve`). A forwarded address comes from a header that any
  client can send.
- **Times are request times, not write times.** Apache and Tomcat log the time the request
  arrived, Nginx the time it finished. Each line is written when the request finishes, so a slow
  request can follow later requests with an earlier time. Sort by `Timestamp`, not by line, when
  you build a sequence.
- **The user name is what the client sent.** `User` is the HTTP authentication user. With a `401`
  status it is the name the client tried, not a verified account.
- **The log has no request bodies.** A POST to a web shell shows only its path and query. Look for
  the files themselves and for process creation by the server's account.
- **Status and size describe the response.** A `404` or `400` means the attack did not reach a
  page, not that nothing happened. `BytesSent` is the body size in `common` and `combined`
  (`-` for none), and the size with headers when the format logs `%O`.
- **Escapes are decoded.** The servers write quotes, backslashes and bytes that are not printable
  ASCII as escapes: Apache `\"`, `\\` and `\xhh`, Nginx `\xHH` (`\x22` for a quote), Tomcat `\"`,
  `\\` and `\uXXXX`. Juntei decodes them: escaped bytes that form UTF-8 become characters, and
  control characters and bytes that are not UTF-8 are written as `\xhh`. Because of that, `\x41`
  in a value can be text the client sent or a decoded byte. `Raw` keeps the line as logged.
- **Binary request lines are not HTTP.** A request line such as `\x16\x03\x01...` is a TLS
  handshake sent to a plain HTTP port: a scanner or a misconfigured client.
- **The server name comes from file and folder names.** It decides which server-specific Sigma
  rules apply. Check `Server` for logs that were renamed or moved.

## Parse with Juntei

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei writes `WebAccessLogs-Requests` and, with `--sigma` or `--sigma-rules`, `WebAccessLogs-SigmaAlerts`
to the output directory, as CSV by default or JSON or JSONL with `-t`. Add `-C` to replace
existing tables. The output is never written over an input file, even with `-C`. The summary
counts the logs by server, the requests, the lines that are not access log lines and, with a
scan, the rules and their matches.

Each line becomes one row, file by file in path order and line by line. A file's first 64 lines
decide whether its lines start with a virtual host when a line alone cannot tell, for example
when both the site and the client are host names. A line that is not an access log line keeps
its row with an empty time, `Raw` and the reason in `Problems`. Lines that are read with a
problem, such as a request with quotes the server did not escape or a user agent without its
closing quote, keep what was read and say what was wrong. Lines longer than 1 MiB are reported,
not read. A damaged gzip file keeps the lines before the damage, and the run ends with an error.

## Sigma rules

`--sigma` scans each request with the bundled [webserver rules](https://github.com/Yamato-Security/iis-sigma-rules)
that are not IIS-only: rules without a `service`, or whose service is `apache`, `nginx` or
`tomcat` for a log of that server. 21 of the bundled rules apply (20 detections and one
correlation): SigmaHQ's generic webserver rules (SQL injection, cross-site scripting, template
injection, path traversal, Java and JNDI payloads, web shell and ReGeorg strings, Windows paths,
source code and short-name enumeration, recon tool user agents and the F5 iControl endpoint) and
the community NemesIIS and IIS2Bleed path rules. The rules for the IIS service, such as Yamato
Security's IIS path traversal, forced browsing and password guessing rules, are left out. Three
rules read `sc-win32-status`, which access logs do not have, so they never match here and the
IIS2Bleed correlation built on one of them never fires.

Each request is matched under the IIS W3C field names the rules use: `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` and `sc-bytes`. Lines with a
virtual host add `s-sitename` and `s-port`; combined lines add `cs(Referer)` and
`cs(User-Agent)`. A logged `-` is a null value; a field the format does not have is missing. The decoded
URI views of `parse-file iis` are added, so the rules see the same values for the same request in
either log. `--sigma-rules` adds your own rules and correlations; rules for another server are
not applied, and rules for IIS only are an error. Correlations group requests by computer,
server, virtual host and port, or by log folder when there is no virtual host.

`--rule-notices` prints the credits and license texts of the bundled rules, as in
`parse-file iis`.

In `auto-parse`, the IIS logs and the access logs are scanned with the same custom rules. Rules for
IIS only are then not an error: this command prints a notice and runs only its bundled rules.

## Output fields

`WebAccessLogs-Requests`:

| Field | Interpretation |
|---|---|
| `Comp` | The computer name given with `--computer` (set by `auto-parse`). |
| `Timestamp` | The logged time converted to UTC (RFC 3339). Empty for a line that is not an access log line. |
| `TimeZoneOffset` | The server's UTC offset as logged, such as `+09:00`. |
| `SourceFile`, `SourceLine` | The log, relative to the input directory, and the line number in it (after decompression). |
| `Server` | `Apache`, `Nginx` or `Tomcat`, from the file or folder name. Empty when the names do not show it. |
| `Site` | The virtual host, without its port. |
| `ClientIP` | The client address or host name as logged. |
| `Method`, `URIStem`, `URIQuery` | The request line's method, its path and its query (after the first `?`), with their URL encoding as logged. Empty when the request line could not be split. |
| `Status` | The HTTP status. |
| `ServerPort` | The port from `name:port` in front of the line. |
| `BytesSent` | The logged size. Empty for `-`. |
| `User`, `Ident` | The HTTP authentication user and the ident field. |
| `UserAgent`, `Referer` | The headers of a combined line. |
| `HTTPVersion` | The protocol, such as `HTTP/1.1`. Empty for an HTTP/0.9 request. |
| `RequestLine` | The whole request line, decoded. |
| `LogFormat` | `common`, `combined`, `vhost_common` or `vhost_combined`. |
| `ExtraFields` | The fields after the common or combined ones, decoded and without their quotes. |
| `Problems` | Why a line is not an access log line, or what was wrong with one that was read. Do not suppress. |
| `Raw` | The line as logged. |

`WebAccessLogs-SigmaAlerts` has one row per rule match: `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` and
`Status` of the request, then `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` and `RuleSource`.

JSON and JSONL keep the same fields: `SourceLine` is a number, `ExtraFields` and `Problems` are
lists and empty values are `null`. In CSV, `Problems` is joined with `; ` and `ExtraFields` is
written as a JSON list, because the fields can hold any text.

## Timeline behavior

`auto-parse` saves the tables as `NetworkActivity/WebAccessLogs-Requests.csv` and
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (or `.json`/`.jsonl`), and adds them to the
combined `-j` timeline. Its `--sigma` and `--sigma-rules` options scan these logs as well as IIS
logs. `super-timeline` adds each Sigma match at its request time, with the rule title as the
timestamp type. A busy server logs millions of requests, so the requests themselves are added
only with `--include-web-requests`, as `Apache HTTP request`, `Nginx HTTP request` or
`Tomcat HTTP request`.

## Investigation strategy

1. Run with `--sigma` and start from the alerts: group them by `ClientIP` and rule, then read
   every request from those addresses around the first alert.
2. Look for successful requests (`200`) to script files in upload folders and to unfamiliar
   pages, and for one path requested again and again with a different query each time: the signs
   of a web shell in use.
3. Filter `Problems` and the request lines that are not HTTP: scanners and exploits often send
   lines that the server could not read.
4. Compare the times with the creation of files in the web root (`$MFT` and USN Journal) and with
   processes started by the server's account.

## Tested versions

The tests use Apache httpd 2.4.71, Nginx 1.30.6 and Apache Tomcat 10.1.63 logs written for these
tests in every default format, Apache's `vhost_common`, Debian's `vhost_combined` and logs with extra
fields, plaso's public Apache test log, a public Nginx log from the DFIR Artifact Museum and
synthetic logs with rare variants, damaged lines, rotated and compressed copies and files that
are not access logs. An independent Python reading and plaso's expected values agree with
Juntei, and the same requests written as an IIS W3C log give the same alerts in
`parse-file iis --sigma`. See [Parser Validation](../resources/validation.md).

## Further Details

- [IIS W3C and HTTPERR logs](../commands/execution.md#parse-file-iis): the same request columns
  and rules for IIS
- [Super Timeline](../commands/super-timeline.md): adding the requests with `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) and
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
