# Remote access tool log test files

Public AnyDesk, TeamViewer and Splashtop logs, unmodified, each set with its license beside it, and
RustDesk, Atera and ScreenConnect files written for these tests from published examples, as no
licensed real ones were found. `tests/remote_access_cli.rs` checks `parse-file remote-access`
against what other tools read from the same files, and against the other logs of the same
sessions.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `dleapp/` | [DLEAPP](https://github.com/abrignoni/DLEAPP), commit cacafaefff40f33ab5043a6cbca7fe003028d60e, `admin/test/cases/data/anyDesk/` (the AnyDesk test cases' ZIP files, extracted): AnyDesk 9.8.3 on Windows 11 and AnyDesk 8.1.0 on Ubuntu, connected to each other, with the IDs and the public address replaced | MIT, `dleapp/LICENSE` | DLEAPP's expected results for these files (`admin/test/results/anyDesk/`): the Windows lists in UTF-16LE without a byte order mark and in UTC, the Linux lists in UTF-8 and local time, the traces in UTC; the connection and transfer rows; the trace events with their line numbers |
| `museum/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), commit b26e860e0168a47870da9ce8e7681b87691c7ab7, `Windows/AnyDesk/` and `Windows/Splashtop/` (excerpts of Synacktiv's lab logs, with the public addresses masked) | MIT, `museum/LICENSE` | [Synacktiv's article](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects): the two AnyDesk connections and the IDs and addresses of each, the Splashtop client's name, address and uploaded file |
| `plaso/TeamViewer/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/teamviewer/`, commit 34d63daad1beee52006f93de75ff17934700e3af: TeamViewer 15.50.5 on Windows 10 | Apache-2.0, `plaso/LICENSE` | plaso's TeamViewer parsers (`tests/parsers/text_plugins/teamviewer.py`): the incoming and the outgoing connection with their UTC times, and 1,013 log entries. The log's `Start:` lines write UTC−8, and its session lines, at UTC, are the times of the incoming connection |
| `synthetic/RustDesk/` | Written for these tests in RustDesk's log format (flexi_logger's `opt_format`, as RustDesk's `hbb_common` sets it) with messages of RustDesk's `src/server/connection.rs` | RPL-1.5, like Juntei | Its own times: a written offset of +09:00 |
| `synthetic/atera-day-first/`, `synthetic/atera-year-first/` | Written for these tests: Atera's `AgentPackageRunCommandInteractive\log.txt` with the lines published by Synacktiv (a French computer: `01/09/2022 11:27:48 Command: whoami`) and by JPCERT/CC and Trend Micro at JSAC 2023 (a Japanese computer: `2022/12/27 16:21:30 Command: whoami`, the output in `ReadStreamOutputAndWrite Message:` lines) | RPL-1.5, like Juntei | The published lines: the agent writes the computer's local time in its regional date format, so the day-first file needs a day after the 12th to be read |
| `synthetic/ProgramData/ScreenConnect Client (0123456789abcdef)/` | Written for these tests: a ScreenConnect client's `user.config` in .NET's settings format, with the `HostToAddressMap` and `SendFilesDirectory` settings incident reports name (a relay host with the address it resolved to) | RPL-1.5, like Juntei | Its own values; no public `user.config` was found to compare with |

The same sessions are also checked across logs: AnyDesk's connection list and its traces (an
accepted request at 03:25 UTC, `Authenticated by local user` at 03:25:09; a rejected one at 03:31,
`desk_rt_rejected` at 03:31:20), and TeamViewer's incoming connection (14:16:32 to 14:18:36 UTC)
and its log (the incoming session at 06:16:32.444 UTC−8, the other side removed at 06:18:36.100).

SHA-256:

```
b06a819817c119603a135d9f8c40d02142987153be580dc72b28293f2dd17765  dleapp/LICENSE
3a183f98a652671f3cd03d37a10077eec6f2cb430316018e52ca4c509fc022d5  dleapp/linux_root/etc/anydesk/connection_trace.txt
224b651450261fd493192824f5a1d96d697add34b74edd12d90297fe80da609a  dleapp/linux_root/etc/anydesk/file_transfer_trace.txt
db837172b531b9d5835f5a8f29f814000337a61840e148a77eddbadfe7fe0421  dleapp/windows_c/ProgramData/AnyDesk/ad_svc.trace
8172a6e1c12a7a2c2a89811a9b399af2fea78084c5868777875a5421bbd72582  dleapp/windows_c/ProgramData/AnyDesk/connection_trace.txt
3bbbdef23c4744e0cc3c0f4553fef8e0a2282ddf363a7bb2bb83016bd853f78d  dleapp/windows_c/ProgramData/AnyDesk/file_transfer_trace.txt
9bf465a01bfca7cf5e43bb3e90d2cbadbe7cefd4b1d3ca040b0b50c9c562e98b  dleapp/windows_c/Users/labuser/AppData/Roaming/AnyDesk/ad.trace
a33d99d7d3f27386e501da5e16e5ce5aa47be6f11978039488432b8435d469a4  museum/AnyDesk/ad.trace
d110289f73cd35995458693669ac5cc166a8bae3e8acf5f3cbb873cd2864fdbf  museum/AnyDesk/ad_svc.trace
f2a839685304a2e843909a331f77b41df271a95ab8a84e3a266abab96e27c3f8  museum/AnyDesk/connection_trace.txt
41aaa7bec9ddee674344bc6cad6ac40d2fe48cef6de8287d32ea6b35520dacd1  museum/LICENSE
bd0986d2ef0a2320257d578cef61ffe15bffe9faea14f1ea425a092fecd131fd  museum/Splashtop/FTCLog.txt
5e6da9e6f70ef934131bbf976e2c4f7501d04f026d51fb6217959010711ad562  museum/Splashtop/SPLog.txt
cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30  plaso/LICENSE
5ccd255377d2d440bb1cd71dd5e352ac08f012e541f57691545cbea7173a5595  plaso/TeamViewer/Connections.txt
7f982f46753070dd78bee9f61d99c1e230e1a03d39c90b6b683a4c08089392cf  plaso/TeamViewer/TeamViewer15_Logfile.log
efba1216907ce20e5fb21284deb418a8cde2c33b45d359bf1c09cae93a7ede7d  plaso/TeamViewer/connections_incoming.txt
9636a5b71e7aae8b5727b201558eccc37544786b3e8b2099340b7e49cefbb719  synthetic/ProgramData/ScreenConnect Client (0123456789abcdef)/user.config
8118166dc56608b5eddb2018aa43b0d4d18b2ed33aea5fb990b2fac7aecf6921  synthetic/RustDesk/log/server/RustDesk_rCURRENT.log
1fa9dcada4ec958a0ac8f7daeaffeabca9994b38a9cfb84ed93682bbbd750dd8  synthetic/atera-day-first/ATERA Networks/AteraAgent/Packages/AgentPackageRunCommandInteractive/log.txt
7ce3ad222f6a8b695c890bb55862fd3913d28d45e04a0a9a9cd460c944312dc3  synthetic/atera-year-first/ATERA Networks/AteraAgent/Packages/AgentPackageRunCommandInteractive/log.txt
```
