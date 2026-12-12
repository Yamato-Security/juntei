# IIS rule sources and validation

Juntei runs these rules locally with Yamato Security's [sigma-rust](https://github.com/Yamato-Security/sigma-rust/tree/v0.7.4), which also evaluates Sigma correlation rules. The collecting server does not need an Internet connection. Rule IDs, authors and source links appear in the alert output. The upstream rules retain their respective licenses, included in this directory.

| Source | Included | Adaptation |
|---|---:|---|
| [SigmaHQ generic webserver directory](https://github.com/SigmaHQ/sigma/tree/97a340da810a1dc0a0f937caf462c912a9923528/rules/web/webserver_generic) | 13 | Original YAML, Detection Rule License 1.1. Fieldless keyword lists search the raw W3C row by substring. Named selectors retain their original modifiers. |
| [NemesIIS detection kit](https://github.com/BLuef0x27/IIS2Bleed-Nemesiis-detection-kit/blob/c3092750cd02a2e7207a2312aff2008522d62ddf/detections/siem-edr/sigma-nemesiis-exploit.yml) | 1 | Apache 2.0. Adapted the URI rule. Limit punctuation indicators to the path, quote a YAML metadata scalar, and set severity to medium for a single indicator. The original rule flagged ordinary typographic quotes in two benign queries. The kit's other two rules require Windows event telemetry. |
| [OffSeq offline log hunter](https://github.com/offseq/nemesiis-check/blob/bffb494ed23cdb03e9acdf19071d47d9f28be6c2/hunt_iis_logs.py) | 2 | MIT. Translated the Corelight Suspicious_Path and Code_Injection_Path predicates from Python to Sigma. The high rule requires the path indicators together with a Unicode line separator and a code marker. These are two checks from the hunter. Its HTTPERR, proxy, Azure WAF and client-correlation logic are outside this rule pack. |
| [Lars Ostmann's detections](https://github.com/uniqu3-us3r/Detections/tree/5e3da77cf50477ed003e4a4429e71fe3d7650a4b/Vulnerabilities/CVE-2026-142748%20%28NemesIIS%29) | 2 | MIT. Included both single-request rules. The compilation-path rule can also match decoded or reversibly repaired path text. Adapted rules have new IDs and reference the originals. The process and cross-event correlation rules require different evidence. |

## Investigating an alert

The default IIS site location is `%SystemDrive%\inetpub\logs\LogFiles\W3SVC<site-id>`. Directory and image scans also read relocated IIS logs with standard names such as `u_ex261210.log`, even after a long preamble. For custom filenames outside an IIS site directory, discovery looks for a W3C `#Fields` declaration in the first 4 KiB. Pass any explicitly named W3C file with `-f`. The parser follows in-file field declarations and log rotation. It reads UTF-8 and uses `--code-page` for ANSI input (Windows-1252 by default). Columns depend on the site's logging configuration.

Keep site directories and W3C headers with the evidence. The parser uses the recorded service and protocol to distinguish web traffic from FTP, SMTP and NNTP. In relocated logs with limited fields, command names provide a fallback. A `POST` record alone can represent HTTP or NNTP and is retained as a potential web request if its origin cannot be determined. IIS web sites can also use [custom W3C fields](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/customfields/).

- In `auto-parse --sigma` CSV output, open `<host>/NetworkActivity/IIS-SigmaAlerts.csv`. Join an alert to `IIS-Requests.csv` on `SourceFile` and `SourceLine`. Several rules may match the same request.
- `Timestamp` combines the W3C UTC date and time. A request without a usable timestamp remains in the artifact table. `Comp` uses the logged server name or the supplied computer identity in the standalone command. Automatic analysis assigns the collection host to `Comp`. The original logged server name is also available in `ServerComputer`.
- `URIStem` and `URIQuery` preserve the logged text. `Fields` retains the other W3C fields. `Status`, `Substatus` and `Win32Status` describe different layers of the response. `ClientIP` can identify a proxy. `BytesSent` and `TimeTaken` describe the response when IIS recorded them.
- Use `--sigma-rules <file-or-dir>` to add local, single-event Sigma rules for the webserver category. The engine receives typed status, port and timing values, plus the original URI fields, joined `c-uri`, decoded `IISDecodedPath`, and `IISRawRequest`. HTTPERR, FTP and event-correlation rules require other data or parsers.
- To view all rule license texts in an offline binary, run `juntei parse-file iis --rule-notices`.

## Repeating the offline check

Place the following four files in one directory. They are read as text. The regression test checks their SHA-256 hashes before scanning and checks original line numbers after scanning.

| File | Provenance | Expected result |
|---|---|---|
| [w3c_lab.log](https://github.com/offseq/nemesiis-check/blob/bffb494ed23cdb03e9acdf19071d47d9f28be6c2/tests/hunter/fixtures/w3c_lab.log) | OffSeq lab capture, 31 requests | All eight lines rated high by the pinned OffSeq hunter produce high or critical alerts: 21, 22, 23, 29, 30, 31, 32, 33. Line 29 also matches the ported Code_Injection_Path check. Other medium indicators can match additional rows. |
| [benign.log](https://github.com/offseq/nemesiis-check/blob/bffb494ed23cdb03e9acdf19071d47d9f28be6c2/tests/hunter/fixtures/benign.log) | OffSeq negative controls, 16 requests | Zero alerts across the bundled pack. |
| [ansi_cp1252.log](https://github.com/offseq/nemesiis-check/blob/bffb494ed23cdb03e9acdf19071d47d9f28be6c2/tests/hunter/fixtures/ansi_cp1252.log) | OffSeq legacy Windows-1252 fixture, two requests | The structural rule flags line 2 and leaves the ordinary internationalized request unflagged. |
| [w3svc.log](https://github.com/swiru95/nemesiis-scan/blob/b64769ddd6ce28f2102488e343d6e17fbe634280/examples/w3svc.log) | Independently published example, 55 requests | Each of the five NemesIIS rules matches at least one request. |

```sh
JUNTEI_IIS_FIXTURES=/path/to/downloaded/logs cargo test --test iis_cli independently_labelled_public_logs -- --ignored
```

The reference hunter and Juntei read the same offline capture. Additional encoding, reordered-header, central-logging and [synthetic W3C fixtures](https://github.com/Pretera/nemesiis-toolkit/tree/82199075b3c06c88b159a17b5614bd1a3852684b/testdata) were also checked. These examples test observable request indicators. Establishing successful code execution requires corroboration such as worker-process telemetry. The 16 negative controls do not estimate a production false-positive rate.
