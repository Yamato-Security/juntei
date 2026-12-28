# Acknowledgements

Juntei exists because the DFIR and open-source communities published parsers, format research,
reference output, specifications, and test evidence. The projects below informed implementation,
validation, field naming, or expected analyst output. Being listed does not mean their code is
embedded in Juntei; consult each project for its license.

## Parser foundations maintained by Yamato Security

| Juntei area | Maintained parser | Upstream/foundation |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` crate) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` crate) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Directory indexes (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate, `i30` module) | Index-slack research credited below |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` and `secure` crates) | Microsoft's MS-DTYP and the NTFS research credited below |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) and [ese](https://github.com/Sootmark/ese) |
| Web browsers / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) and [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell compound-file and Jump List work |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX disk images (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) and [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), served with [fuser](https://github.com/cberner/fuser) | Microsoft's MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registry | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Registry-format and recovery research credited below |

## Reference tools and independent validation

- [WMI Repository](artifacts/wmi-repository.md) — The format descriptions and independent reference results informed the offline decoder and its tests. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper), by Hexastrike,
  supplied the persistence check catalogue, default allowlist, LOLBAS snapshot, and reference
  behavior for the native Rust `persistence-hunter` command. Its MIT license and copyright notice
  are retained in `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. The original
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) inspired the Python project;
  see the [persistence acknowledgements](persistence-hunter/acknowledgements.md) for the full lineage.

- [**Boreal**](https://github.com/vthib/boreal), by Vincent Thiberville, is the YARA-compatible Rust engine compiled into the
  `yara-scan` command (MIT or Apache-2.0; its notice is in `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), maintained by Florian Roth under YARAHQ, curates the
  Core, Extended and Full rule packages that `yara-scan` downloads on request. The rules remain the
  work of their individual authors under their own licenses; Juntei saves the downloaded source
  with each result set.
- [**Sigma**](https://github.com/SigmaHQ/sigma), created by Florian Roth and Thomas Patzke and
  maintained by the SigmaHQ community, is the rule format of `parse-file iis --sigma` and
  `auto-parse --sigma`. The bundled [IIS rules](https://github.com/Yamato-Security/iis-sigma-rules),
  shared with Kumade, include SigmaHQ webserver rules and work adapted from BLuef0x27, OffSeq,
  Lars Ostmann and Axon Consulting Services. The
  [IIS rule sources](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md)
  credit each one. Yamato Security's [fork](https://github.com/Yamato-Security/sigma-rust) of
  Johannes Pohl's [**sigma-rust**](https://github.com/jopohl/sigma-rust) evaluates them, including
  correlation rules.
- Omer Ben-Amram's [**evtx**](https://github.com/omerbenamram/evtx) reads the event logs behind
  `persistence-hunter` change times and the records in the chunks that `carve-evtx` recovers.

- Maxim Suhanov's **regf specification** and **yarp** informed registry structures, transaction-log
  replay, and deleted-record recovery; his **dfir_ntfs** was the reference for INDX records and
  index-slack carving.
- Harel Segev's **INDXRipper** is a further reference for carving file names from index slack.
- **dfir_ntfs**, Joakim Schicht's **LogFileParser**, and Stroz Friedberg's **ntfs-linker** informed
  `$LogFile` validation and interpretation; Velocidex's **go-ntfs** supplied public NTFS test evidence.
- Joachim Metz / libyal projects **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb**
  and **libpff** provide detailed format research and independent parsing references.
- Fox-IT's **dissect.esedb**, **dissect.ntfs** and **dissect.target** provided independent SRUM, UAL,
  `$Secure:$SDS`, SAM, and Defender interpretations used during validation.
- Stroz Friedberg's **SIDR** and libyal's `esedbexport` were the independent readings of the
  Windows Search index, with libyal's **esedb-kb** notes on its tables and Microsoft's published
  **Extensible Storage Engine** source for the record format. Python's **sqlite3** module and
  Fox-IT's **dissect.target** `search` plugin were the independent readings of its SQLite form.
- **The Sleuth Kit**'s `fsstat` was the reference for NTFS boot sectors of volumes made with
  `mkntfs`.
- Some of Eric Zimmerman's tools established field names and examiner expectations used for comparisons.
- **regipy**, **python-registry**, **Notatin**, and **artemis** provided registry implementations,
  tests, or sample interpretations.
- **LnkParse3**, AbdulRhmanAlfaifi's **lnk_parser** and **jumplist_parser**, and JLECmd provided
  independent LNK/Jump List behavior and public test cases.
- Security Ronin's **prefetch-forensic** and the **forensicnomicon** project informed Juntei's
  high-value Prefetch/Amcache/ShimCache observations.
- **defender-dump** and dissect.target provide separate implementations for understanding Defender
  quarantine structures and safe extraction behavior.
- Orange Cyberdefense's **wddh-parser** laid out the Defender detection history format, and its
  samples come with the values WMI reported for them. Plaso's `windefender_history` parser and
  Velociraptor's `Windows.Applications.DefenderHistory` artifact were independent references.
- Intrinsec's **mplog_parser** was the reference for Defender's protection logs, with
  **CrowdStrike**'s and **artefacts.help**'s descriptions of their entries; the DFIR Artifact Museum
  supplied public logs.
- **Plaso**, **Chainsaw**, and **Velociraptor** supplied parser comparisons, test evidence, or
  collection-oriented reference behavior across several artifacts.
- Obsidian Forensics' **Hindsight** and Velocidex's **SQLiteHunter** definitions were references
  for browser history, downloads, cookies and form history.
- **Plaso**'s `windows_timeline` parser, Velocidex's **SQLiteHunter** ActivitiesCache definition and
  **dissect.target**'s activitiescache plugin were references for the Windows Timeline database,
  with Plaso and dissect.database as independent readings; the DFIR Artifact Museum supplied its
  public test databases.
- **dissect.target**'s `cam` plugin and its test database were references for the Capability
  Access Manager's databases.
- **Plaso**'s EventTranscript parser and its test database were references for diagnostic data
  (`EventTranscript.db`); Plaso's test database is in Juntei's tests.
- **Plaso**'s `windows_push_notification` parser and Velocidex's **SQLiteHunter** notification
  service definition, with Zane Gittins' `Windows.Forensics.NotificationsDatabase` artifact for
  **Velociraptor**, were references for the Windows notification database, with Microsoft's
  documentation of the toast, tile and badge schemas; Plaso's test database is in Juntei's tests.
- Fox-IT's **dissect.database** was the independent reading of Active Directory accounts in
  `ntds.dit`, with Fortra's **impacket** ESE reader as a second reading of `link_table`.
  dissect.database's tests supplied the GOAD lab domain controller and AD LDS databases.
- Fortra's **impacket** (its `dpapi` module and `secretsdump`) was the independent reading of
  DPAPI master keys, CREDHIST, credentials, vaults, Wi-Fi keys and `DPAPI_SYSTEM`, and
  Microsoft's documentation of DPAPI and the Credential Manager structures was the reference for
  the formats. The published research on Chromium's app-bound encryption was the reference for
  its key flags.
- Fox-IT's **dissect.database** `certlog` tool and William Billaud's public CA database in its
  tests, Microsoft's
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/), and
  **Velociraptor**'s and **artemis**'s readers of the CA database were references for AD CS
  certification authority databases; dissect.database with Python's **cryptography** package was
  the independent reading. SpecterOps' *Certified Pre-Owned* research described the certificate
  template abuse the identity notes look for.
- **bohops**' research on .NET CLR usage log tampering was a reference for when the runtime writes
  usage logs and for the `NGenAssemblyUsageLog` setting.
- AbdulRhman Alfaifi's **CryptnetURLCacheParser** and Microsoft's documentation of the
  `wincrypt.h` URL cache structures were references for CryptnetUrlCache.
- Andrew Rathbun's write-up on AboutDFIR and his **PCAParser**, **Sygnia**'s research and
  **Plaso**'s PCA parsers were references for the Program Compatibility Assistant logs; the DFIR
  Artifact Museum supplied public files.
- **Plaso**'s PowerShell transcript parser and its English and German test transcripts were
  references for PowerShell transcripts, with the PowerShell source code that writes them.
- **Plaso**'s bash, zsh and fish history parsers and their test files were references for shell
  histories, with the source code of bash, zsh, fish, ksh93, CPython, libedit and Node.js, which
  write and read them.
- **Plaso**'s Windows Firewall parser and its test log were references for Windows Firewall
  logs, with Microsoft's documentation of the log's fields; plaso's test log is in Juntei's tests.
- ogmini's **Notepad-State-Library** (MIT) and blog posts were the reference for Windows 11
  Notepad's tab and window files, with AbdulRhman Alfaifi's write-up *Exploring Windows Artifacts:
  Notepad Files*, his **notepad_parser** (MIT or Apache-2.0) and **Velociraptor**'s
  `Windows.Forensics.NotepadParser` artifact. Public test files of Notepad-State-Library and
  notepad_parser are in Juntei's tests, and notepad_parser was an independent reading.
- Microsoft's Task Scheduler schema was the reference for scheduled task files; the DFIR Artifact
  Museum supplied public task files from Windows 10 and Windows Server 2022. Microsoft's
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  .JOB file format was the reference for Task Scheduler 1.0 `.job` files, with **Plaso**'s `winjob`
  parser as a second reference; Plaso's `wintask.job` test file is in Juntei's tests.
- The documentation and source code of **Apache httpd**, **Nginx** and **Apache Tomcat** were the
  references for web server access logs, with **Plaso**'s Apache access log parser as an
  independent reading; Plaso's `apache_access.log` test file and an Nginx log from the DFIR
  Artifact Museum are in Juntei's tests.
- Abel Cheung's **rifiuti2** was the reference for Recycle Bin `$I` files, with libyal's
  **dtformats** documentation of the format.
- Alexis Brignoni's **DLEAPP** supplied AnyDesk lab logs with their expected results and measured
  encodings and clocks. **Plaso**'s TeamViewer parsers and test files, Synacktiv's article
  *Legitimate RATs*, with the excerpts of its lab logs in the DFIR Artifact Museum, and Fox-IT's
  **dissect.target** remote access plugins were references for AnyDesk, TeamViewer, Splashtop and
  RustDesk logs. JPCERT/CC and Trend Micro's JSAC 2023 analysis of legitimate tools abused in
  ransomware attacks showed Atera's command log on a Japanese computer.
- Mandiant's **BitsParser** (Apache-2.0) and ANSSI's **bits_parser** (MIT) were references for the
  job and file records of BITS queues. BitsParser was also an independent reading of `qmgr.db`,
  and Fox-IT's **dissect.esedb** read the rows for a second decoding written for the comparison.
- ANSSI's **bmc-tools** and its CERT-FR bulletin on the format, BSI's **RdpCacheStitcher**,
  **Velociraptor**'s RDPCache artifact and **dissect.target**'s RDP cache plugin were references for
  RDP bitmap caches, with **FreeRDP**'s persistent bitmap cache and interleaved RLE decoder.
- Joachim Metz's **libwtcdb** documentation of the Windows Explorer thumbnail cache format, Eric
  Kutcher's **Thumbcache Viewer** and Fox-IT's **dissect.thumbcache** were references for thumbnail
  caches, and dissect.thumbcache was an independent reading. Yogesh Khatri's research, published in
  his **Velociraptor** ThumbCache artifact, described the identifiers of files outside the
  computer's own disks. The DFIR Artifact Museum supplied public Windows 10 and 11 caches, and
  dfirlabs' Greendale specimens supplied Windows 7 caches with their Windows Search index.

## Specifications and research

We thank Microsoft for publishing Open Specifications for Shell Links, Compound Binary Files,
NTFS/SAM protocols, registry/service/task structures, the Remote Desktop Protocol, and API
documentation. We also thank the
authors of AppCompatCache, Amcache, SRUM, Prefetch, registry, and NTFS forensic research that made
these artifacts understandable to practitioners.

Group Policy analysis follows Microsoft's
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) and
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/).

## Test evidence

Public evidence from Andrew Rathbun's
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, Orange Cyberdefense's wddh-parser, parser test repositories, and other properly licensed collections makes regression
testing against real Windows data possible. Juntei keeps attribution/license notes beside included
test files. The domain controller database comes from James Smith's
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/), which
the DFIR Artifact Museum redistributes with his permission.

## Contributors

Thank you to every Juntei and Yamato Security parser contributor, reviewer, issue reporter, and
user who supplied edge cases. Current contributors are listed by GitHub on the
[Juntei contributors page](https://github.com/Yamato-Security/juntei/graphs/contributors).

## License

Juntei is released under the
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) and copyright Shirofune Security Co., Ltd. Its source code was published under the
AGPLv3 before version 1.0.0. The licenses of the crates and other third-party code and data it is
built with are in
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
