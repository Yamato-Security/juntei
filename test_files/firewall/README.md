# Windows Firewall log test files

`tests/firewall_cli.rs` checks `parse-file firewall` on these logs: plaso's public test log, logs
Windows 11 wrote on a lab VM for these tests (with every address replaced) and synthetic logs.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/windows_firewall.log`, commit 5db413214ba662a7ad73c3e5529b4d9a8ebf064c, unmodified (LF line breaks). A log in the 17-field layout with `OPEN` and `CLOSE` actions from Windows XP, the same layout Windows Vista to Windows 10 write | Apache-2.0, `plaso/LICENSE` and `plaso/NOTICE` | plaso's `winfirewall` text plugin (`tests/parsers/text_plugins/winfirewall.py`): 15 entries without warnings, and the values of entry 7 |
| `windows11/` | Windows 11 (version 26H2, build 26300.10251, ARM64) in a lab VM: `pfirewall.log` and the `pfirewall.log.old` Windows rotated it to, as Windows wrote them in `Windows\System32\LogFiles\Firewall`. 18 fields (`pid` added), CRLF, and one real `INFO-EVENTS-LOST` line that Windows writes with 17 fields | RPL-1.5, like Juntei | Their own lines |
| `windows11-padded/` | The same VM's first rotated log, which has 212 NUL bytes between the header and the first record | RPL-1.5 | Its own lines |
| `synthetic/` | Written by `python3 -I make_synthetic.py` (deterministic): the Vista to Windows 10 layout with every action, direction and protocol kind, logs at a configured path under another name, a header repeated with Windows 11's field list, another field order with a field Windows doesn't write, a byte order mark with LF and lower-case directives, every `#Time Format`, a log whose header was cut off, damaged lines, a log with only its header, an empty log and an IIS log that is not a firewall log | RPL-1.5 | Their own values |

## The lab VM's logs

Firewall logging was turned on for the active (Private) profile with
`Set-NetFirewallProfile -Name Private -Enabled True -LogAllowed True -LogBlocked True
-LogMaxSizeKilobytes 16`, with a temporary rule that allowed SMB from the analysis computer, and
every setting was restored afterwards. The traffic: outbound TCP to an open and a closed port,
HTTP over IPv4 and IPv6, ping over IPv4 and IPv6, DNS and UDP datagrams from the VM; inbound ping,
TCP connect scans, UDP datagrams and WinRM sessions from the analysis computer; and a burst of 3,000
short UDP flows, which made Windows rotate the 16 KB log several times and write the
`INFO-EVENTS-LOST` line (495 lines lost). The times are the VM's local time (Tokyo Standard Time,
UTC+09:00): a connection the VM opened at 22:54:59.12+09:00 by its own clock is logged at
`2026-12-26 22:54:59`, and a ping the analysis computer sent at 13:55:14 UTC at
`2026-12-26 22:55:14`. Connection attempts to ports without a listening program were not logged;
attempts to ports with one, which the firewall blocked, were logged as `DROP`.

The logs were copied without changes and then sanitized: every unicast address was replaced with
one from the documentation ranges, the same address always with the same replacement (the lab's
IPv4 subnet became 192.0.2.0/24 with each host keeping its number; IPv6 addresses became
2001:db8::/32 addresses; link-local addresses keep `fe80::` with a new interface ID; the
solicited-node multicast addresses follow the address they belong to). Multicast, loopback and
broadcast addresses (224.0.0.251, 239.255.255.250, ff02::fb, 127.0.0.1, ::1) were kept. Ports,
protocols, process IDs, times, line breaks and NUL bytes are unchanged, and every line has the same
fields as before. The logs hold no computer or user names.

## Validation

An independent Python reading of the logs, written for the comparison and sharing no code with
Juntei, finds the same values in every field of all 530 records of the 16 files above (11,660
fields), in CSV, JSON and JSONL alike, and the same number of problems for each record. The IIS log
is not read by either (Juntei refuses it). On plaso's log, Juntei gives plaso's 15 entries and all
10 values plaso's test checks for entry 7 (`2005-04-11 08:06:26`, `123.45.78.90:80` to
`123.156.78.90:1774`, size 576, flags `A`, sequence number 123456789, acknowledgment number
987654321, window 12345). The tests also compare each record of the Windows 11 logs with the
fields of its line.

SHA-256:

```
186f62517ea40367d77e1c7d4a8111271939123dd5592cb576f75c9241f25600  plaso/windows_firewall.log
9749ef888140d2a631918d580a23335490c1b3cd85951185f0c98cf09af3bab9  windows11/pfirewall.log
dfb52265d3eec3ff97dc562fed4ae341308ea55021c18f67a4538696b5ce0120  windows11/pfirewall.log.old
e0e6d199600e69a2c782d994f0e54ba5564ccddce631334f4f02b165180b2138  windows11-padded/pfirewall.log.old
79c4a3323214539c91096f6a0d2a2058da3354463a7cb29118d00a25f87cb84d  synthetic/custom-fields.log
d7824c75f5cfff9c8e601f1640f54c837ecab0c01ceb568d53aea985a59f09c1  synthetic/custom-path/domainfw.log
9dffc6c29920cce4c559feecf87af872b09258d21a435db03676e4cb1860e558  synthetic/custom-path/domainfw.log.old
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/empty/pfirewall.log
23f95e129d4134265e79976160327a1aa6a4d17e08c286b579c3af1a5359dd17  synthetic/headerless/pfirewall.log
d065954619cbdc28e04101aa4f9f01c2d67f089e6226997fda94c6c07056a70d  synthetic/header-only.log
00886109dcff9c45f299a72c01f2c7cabe8a731661525cf70ac80b53bb105a8e  synthetic/header-repeated.log
88d19fcf483b0073c1652fbbf3c23609a451d3ef718e62a8f84b1bf2e3ebb83f  synthetic/malformed.log
54acb7e0d6dd2e1a8ad50ac4f65dbcf81c667803eb606e57443c3f747523ec33  synthetic/not-firewall/u_ex261204.log
1f82c6c2c9b4c5ca2f227f3f4a333a5e9cf54884613df41ab14305cc03f75c80  synthetic/odd-header.log
db6f2d1255a83d12a7b727908d5baea4ad4826048724e3b1bc2cac81eb83aba3  synthetic/time-formats.log
92f160d589be69ea9c02669ad46ae64f6ffcee46d54e9878491b74ffd9810928  synthetic/vista-to-10/pfirewall.log
```
