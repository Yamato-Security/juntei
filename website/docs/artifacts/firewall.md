# Windows Firewall Logs

## What the log records

When logging is on, Windows Firewall writes a text log: one line for each connection it allowed or
packet it dropped. Each line gives the protocol, the source and destination addresses and ports,
the direction, the packet's size and TCP or ICMP details. Recent Windows 11 versions add the ID of
the process that owns the socket. The log is independent of the Security and Sysmon event logs, so
it can show network activity on a computer where those were off, cleared or never collected.

The log starts with a W3C-style header, and the `#Fields` line names the fields of every line
after it:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista to Windows 10 write the same list without `pid`. Juntei reads each line by the
`#Fields` line above it, so it reads both layouts, a field list in another order and fields Windows
doesn't write.

- **`ALLOW`**: the firewall allowed a connection. Windows logs it once, when the connection is
  set up, not each packet. `SEND` is outbound, `RECEIVE` inbound.
- **`DROP`**: the firewall dropped a packet, such as an inbound connection attempt a rule blocked.
- **`INFO-EVENTS-LOST`**: Windows could not write every line. `Info` is how many lines were lost.

<span class="evidence-strength">Best conclusion:</span> the computer's firewall allowed a connection
between these addresses and ports, or dropped a packet, at the logged time. The log does not say
whether the connection then worked, which user was behind it or what was sent.

## Location and collection

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

Logging is off by default. It is set for each profile (Domain, Private and Public), separately for
allowed connections and dropped packets, and only a profile whose firewall is on writes lines. An
administrator or a Group Policy can set another path and file name, and each profile can have its
own log. When the log reaches its maximum size (4,096 KB by default, at most 32,767 KB), Windows
renames it to `pfirewall.log.old`, replacing the previous `.old` file, and starts a new log. A busy
computer can fill both files in hours.

The settings are in the `SYSTEM` hive, under
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` and `LogSuccessfulConnections`; the profiles are
`DomainProfile`, `StandardProfile` for Private and `PublicProfile`), and Group Policy writes them
under `SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Check
them to know whether a missing log, or missing allowed connections, means logging was off. On a
live computer, `Get-NetFirewallProfile` shows them.

Collect the `Firewall` folder and any log at a path the settings name. Directory input and
`auto-parse` read every `pfirewall.log` and `pfirewall.log.old`, and any other `.log` or `.old`
file that starts with the firewall's header (`#Software: Microsoft Windows Firewall`), such as
`domainfw.log` at a path a policy set.

## Analyst cautions

- **Times are local.** Windows writes the computer's local time without an offset, and the header
  says `#Time Format: Local`. `TimeZone` is `Local`, or `UTC` when the header says so, or
  `Unknown` when the header doesn't say or the log has no header. Juntei keeps the time as written. Find the
  computer's time zone with `parse-registry system-info` and give its offset to `super-timeline`
  with `--assume-offset`. Across a change to or from daylight saving time, one offset is wrong for
  part of the log.
- **Only what was configured is logged.** Without dropped-packet logging there are no `DROP`
  lines, and without allowed-connection logging no `ALLOW` lines. A profile with its firewall off
  logs nothing. In tests on Windows 11, connection attempts to a port where no program was
  listening left no line at all, while attempts to a listening port that a rule blocked were
  logged as `DROP`. A port scan can leave far fewer lines than it sent packets.
- **An `ALLOW` line is not a successful session.** The firewall allowed the connection to be set
  up. The service could still refuse it, and the log has no length of the session or bytes sent.
  `Size` is the size of a dropped packet; Windows writes 0 for allowed connections.
- **Direction is the computer's.** For `SEND`, the source is the computer itself; for `RECEIVE`,
  the destination is. A computer with several addresses can appear under each of them.
- **The process ID names a process, not a program or user.** `ProcessID` is only in logs that have
  the `pid` field. Process IDs are reused, so match them with process creation events from the
  same time (Security 4688 or Sysmon 1). Process ID 4 is the System process: the kernel's SMB
  server, HTTP.sys (which serves WinRM and IIS) and ICMP are logged with it.
- **Lines can be out of order and lost.** Windows writes the log in batches. An `INFO-EVENTS-LOST`
  line carries the time Windows wrote it, which can be later than the lines after it, and the lost
  lines are gone.
- **The log can be changed.** It is a text file: anyone with administrator rights can turn logging
  off, change it or delete it. A gap is not proof of tampering, but check the settings and the
  `$MFT` and USN Journal for the files.

## Parse with Juntei

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the logs and their header versions,
records by action and direction, the first and last time as written, the lines Windows could not
log, the sources of dropped packets and the allowed inbound connections by protocol and local
port. Add `-C` to overwrite an existing output. The output is never written over one of the input
files, even with `-C`.

Juntei writes one record per line, log by log in path order, and reads each log a line at a time.
With `-f`, any file name is read if the file starts with the firewall's header. A log whose header
is missing, for example because the start of the file was cut off, is read only under Windows'
names (`pfirewall.log` and `pfirewall.log.old`), in Windows' field order, and `Problems` says so.
Damage does not stop the run: a line that is cut short, has values after its last field, has a
value that is not what its field holds, holds NUL bytes or is longer than 8,192 bytes keeps what
could be read, and `Problems` says what was wrong.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | The line's `date` and `time` as written (`YYYY-MM-DD HH:MM:SS`), or with a `Z` when the header says the log is in UTC. Empty when the line has no valid date or time. |
| `TimeZone` | `Local`, `UTC` or `Unknown`, from the log's `#Time Format` line. See the cautions above. |
| `Action` | `ALLOW`, `DROP` or `INFO-EVENTS-LOST`. Any other action is kept as written. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (ICMPv6 too) or a protocol number, such as `2` for IGMP. |
| `SourceIP`, `SourcePort` | Where the connection or packet came from. |
| `DestinationIP`, `DestinationPort` | Where it went. |
| `Direction` | The `path` field: `SEND` (outbound), `RECEIVE` (inbound), `FORWARD` or `UNKNOWN`. |
| `ProcessID` | The process that owns the socket (`pid`, in recent Windows 11 versions only). |
| `Size` | The packet's size in bytes. 0 for allowed connections. |
| `TcpFlags` | A dropped TCP packet's flags: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) and `U` (URG). |
| `TcpSyn`, `TcpAck` | The TCP sequence and acknowledgment numbers. |
| `TcpWin` | The TCP window size. |
| `IcmpType`, `IcmpCode` | An ICMP packet's type and code. |
| `Info` | For `INFO-EVENTS-LOST`, how many lines were lost. |
| `Details` | Fields Windows doesn't write and values after the last field (`Extra1`, `Extra2` and so on), as `name: value` pairs. |
| `SourceFile` | The log, relative to the input directory. |
| `Line` | The line number in the log. |
| `LinePart` | The part's number, from 1, when NUL bytes split the line into several parts. Empty when the line was not split. |
| `Problems` | A line that is cut short or damaged, a value that is not what its field holds, a log without a header or a header without a time format. Do not suppress. |

Each `-` in the log is an empty value. JSON and JSONL keep the same fields: `Line` is a number,
`Details` an object, `Problems` a list and empty values are `null`. The log names no computer or
user: the computer is the one whose disk held the log.

## Timeline behavior

`auto-parse` saves the records as `NetworkActivity/FirewallLogs.csv` (or `.json`/`.jsonl`) and
adds them to the combined `-j` timeline. With `-Z`, UTC times are shown in that offset; local and
unknown times are left as they are. `super-timeline` makes one event from each line's `Time`:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` or
`Windows Firewall could not log every event`, with `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` as the
path (an IPv6 address in brackets). A local time becomes an event only with `--assume-offset`.

Every line is included. Windows keeps at most two files of up to 32 MB each, a few hundred
thousand lines in each, and blocked scans and unexpected connections are what an investigator looks
for in a timeline.

## Investigation strategy

1. Read the summary: the sources of dropped packets and the allowed inbound connections by local
   port show scans and exposed services at a glance.
2. Look for inbound connections to remote access ports (RDP 3389, SMB 445, WinRM 5985 and 5986,
   SSH 22) from unexpected addresses, and for outbound connections to unfamiliar addresses,
   especially from a process ID that matches a suspicious process.
3. Check the logging settings and `INFO-EVENTS-LOST` lines before concluding that a connection did
   not happen.
4. Convert the times with the computer's offset, then compare them with logon events (Security
   4624 with logon type 3 or 10), process creation events, [SRUM](srum.md) network usage and the
   logs of the remote computer. Where Filtering Platform Connection auditing was on, Security
   events 5156 (allowed) and 5157 (blocked) record the same decisions with the program's path.

## Tested versions

The tests use logs Windows 11 version 26H2 (build 26300) wrote on a lab VM, with allowed and
dropped TCP, UDP and ICMP traffic over IPv4 and IPv6, a rotation to `pfirewall.log.old`, NUL
padding Windows wrote after the header and a real `INFO-EVENTS-LOST` line. The addresses were
replaced with documentation addresses. Plaso's public test log and synthetic logs cover the
17-field layout of Windows Vista to Windows 10, and synthetic logs also cover logs at another path,
repeated headers, other field orders and time formats, missing headers and damaged lines. Juntei gives the
values plaso's own test expects, and a separate Python reader gives the same value in every field
of every line. See [Validation](../resources/validation.md#windows-firewall-logs).

## Further Details

- [Security Settings](security-settings.md): whether the firewall profiles are on
- [System Information](system-info.md): the computer's time zone, for `--assume-offset`
- [SRUM](srum.md): network usage by application
- [Microsoft: Configure Windows Firewall logging](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso's Windows Firewall parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
