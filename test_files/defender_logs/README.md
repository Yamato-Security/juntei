# Defender protection and detection log test files

Public Microsoft Defender protection logs (`MPLog-*.log`) and detection logs (`MPDetection-*.log`),
unmodified, with their license beside them, and one log written for these tests.
`tests/defender_logs_cli.rs` checks `parse-file defender-logs` against what the log lines say and
against the entries Intrinsec's `mplog_parser` reads from the same files.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `museum/apt-simulator-vm/Support/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), commit 7d16ff39c9efc0ddd7307fcb3d30ff5c6e8d99f3, `Windows/WindowsDefender/APTSimulatorVM/Windows Defender/APTSimulatorVM_WindowsDefenderArtifacts.zip`, `Support/`: Windows 10 after an APT Simulator run. The detection log holds its byte order mark only | MIT, `museum/LICENSE` | The lines themselves: 20 `DETECTIONEVENT` lines (4 `MPSOURCE_SYSTEM`), 22 `DETECTION_ADD#n` lines, 15 unsuccessful scans, 10 blocked files, 2 EMS scans, 27 behavior monitoring blocks, 44 resource scans and 12 threat action blocks. Intrinsec's `mplog_parser` reads the same numbers of the other kinds; of the detections it reads the 4 `MPSOURCE_SYSTEM` events and 4 of the 22 additions |
| `museum/belkasoft-ctf/` | The same repository, `BelkasoftCTF_InsiderThreat/` | MIT, `museum/LICENSE` | The lines themselves: 138 estimated impact lines, 301 original file names, 4 behavior monitoring blocks, 46 real-time protection logs, 132 unsuccessful scans and 44 EMS scans. Intrinsec reads the same, apart from 10 of the 132 unsuccessful scans and the 44 EMS scans (`EMS scan for process: lsass pid: 632, …`), none of which it reads |
| `museum/server2022-apt-simulator-vm/` | The same repository, `Server2022/APTSimulatorVM/`: Windows Server 2022 | MIT, `museum/LICENSE` | The lines themselves: 5 detection events (none `MPSOURCE_SYSTEM`), 6 `DETECTION_ADD#n` lines, 8 behavior monitoring blocks, 9 resource scans and 1 threat action block. Intrinsec reads the same numbers, apart from the detection events and 4 of the 6 additions |
| `written/` | Written for [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)'s tests (`tests/oracle/gen_mplog.py`) in the line shapes CrowdStrike, Intrinsec and artefacts.help document, with made-up names, paths and hashes: the entries the museum's logs lack (an EMS detection, a path exclusion, verdict caching disabled) | RPL-1.5, like Juntei | The lines themselves |

SHA-256:

```
b3d510ef04275ca8e698e5b3cbb0ece3949ef9252f0cdc839e9ee347409a2209  museum/apt-simulator-vm/Support/MPDetection-20220310-113238.log
b303433ae20181fa10f3027ed611e0ca27e628bf5736985129af1d63d0b1b947  museum/apt-simulator-vm/Support/MPLog-20220310-113238.log
88bd85d04650b7c3db23118bfa0c9e00fa643961d9be809529c8a79d4e6bb46d  museum/belkasoft-ctf/MPDetection-20210213-115635.log
0a9029a100b8d536cfa47022a2e9c61ea30ceb920c1b72f3f9c6a004ad732603  museum/belkasoft-ctf/MPLog-20200801-144809.log
7a1529a65ec67bb2f8b349edcd44307af4ced54ed02e1c802987c6e247f8133c  museum/server2022-apt-simulator-vm/MPLog-20231017-224350.log
6b833cd14d5f1192d88b7f7f358229d7956d853da2df8c8e809448b6a7e811c2  written/MPLog-20231219-093000.log
```
