# 명령어 목록 { #command-list }

개별 파서는 소스 유형별로 그룹화되어 있습니다. `juntei --help`,
`juntei <SOURCE> --help` 또는 `juntei <SOURCE> <ARTIFACT> --help`를 실행하여 살펴보십시오.

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

여러 컴퓨터의 Windows 증거 수집 데이터에는
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md)를 사용하십시오. 이 명령은 같은 그룹화된
명령어를 호출하고, 결과와 로그를 컴퓨터 및 조사 범주별로 정리합니다.

파싱된 아티팩트 전체를 아우르는 타임라인이 필요하면
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md)를 사용하십시오. 이 명령은
타임스탬프를 확장하고 각각의 의미를 레이블로 표시합니다. 출력은 기본적으로 정렬되지 않습니다. 시간순으로 정렬하고
중복을 통합하려면 `--sort`를 추가하십시오. `auto-parse -j`는 계속해서 네이티브 레코드를 그대로 보존합니다.

## [디스크 이미지](mount.md) { #disk-images }

| 명령어 | 입력 | 상세 가이드 |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 디스크 이미지 | [디스크 이미지 마운트](mount.md) |

## [ESE 명령어](user-activity.md) { #ese-commands }

| 명령어 | 입력 아티팩트 | 상세 가이드 |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db`(Windows 10 이상) | [BITS 작업](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog`의 ESE `<CA name>.edb` | [AD CS 인증 기관 데이터베이스](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit`(도메인 컨트롤러의 Active Directory 데이터베이스) | [Active Directory 계정](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [사용자 액세스 로깅 (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer와 레거시 Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb`(Windows 7부터 Windows 11 21H2까지) | [Windows Search 색인](../artifacts/windows-search.md) |

`parse-ese` 명령어는 더티 데이터베이스 옆에 있는 트랜잭션 로그를 메모리에서 재생합니다.
`juntei ese-recover -f <FILE> -o <FILE>`는 다른 도구에서 사용할 수 있도록 더티 데이터베이스의 복구된 사본을
기록합니다. [ESE 로그 재생](ese-recover.md)을 참조하십시오.

## [파일 명령어](execution.md) { #file-commands }

| 명령어 | 입력 아티팩트 | 상세 가이드 |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR 사용 로그](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` 및 `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender 탐지 기록](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender 보호 로그](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender 격리 트리 또는 항목 | [Defender 격리 데이터](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` 및 다른 경로의 로그 | [Windows 방화벽 로그](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [그룹 정책 파일](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C 및 HTTPERR 로그](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK 바로 가기](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | 메모장의 `TabState` 및 `WindowState` 파일 | [메모장 탭](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell 기록](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell 트랜스크립트](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [프로그램 호환성 관리자 로그](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP 비트맵 캐시](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [휴지통](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk 로그, Atera의 `log.txt`, ScreenConnect의 `user.config` | [원격 액세스 도구 로그](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, 내보낸 작업 XML | [예약된 작업 파일](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix 셸 및 REPL 기록](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [썸네일 캐시](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` 및 순환되었거나 gzip으로 압축된 사본 | [웹 액세스 로그](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI 리포지토리](../artifacts/wmi-repository.md) |

## [NTFS 명령어](filesystem.md) { #ntfs-commands }

| 명령어 | 입력 아티팩트 | 상세 가이드 |
|---|---|---|
| `parse-ntfs boot` | `$Boot` 또는 NTFS 볼륨 이미지 | [부트 섹터 ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30`(`$INDEX_ALLOCATION`) 또는 디스크 이미지 | [디렉터리 인덱스 ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS 트랜잭션 로그](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [마스터 파일 테이블](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS`(`$Secure_$SDS`) | [보안 설명자 ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN 저널](../artifacts/usn-journal.md) |

## [레지스트리 명령어](security-registry.md) { #registry-commands }

| 명령어 | 입력 아티팩트 | 상세 가이드 |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [네트워크](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA 비밀 정보](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD`(및 `BCD-Template`) | [부팅 구성 데이터 (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [애플리케이션 호환성](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [감사 정책](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps 및 작업 표시줄 고정 항목](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [레지스트리의 그룹 정책 상태](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [애플리케이션 기록](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [MRU(최근 사용) 목록](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM`(사용자 이름 확인용 `SAM`, `SOFTWARE` 포함) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [설치된 프로그램](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [열기 및 다른 이름으로 저장 대화 상자](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [레지스트리 자동 실행](../artifacts/persistence.md) |
| `parse-registry read` | 모든 기본 레지스트리 하이브 | [레지스트리 하이브](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT`(사용자 SID 확인용 `SOFTWARE` 포함) | [원격 액세스 (사용자 측)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM 로컬 계정](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [보안 설정](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows 서비스](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` 또는 내보낸 AppCompatCache 값 | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | 한 시스템의 `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` | [시스템 정보](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [작업 스케줄러 캐시](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`(`SOFTWARE` 및 `NTUSER.DAT`와 함께) | [USB 장치](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite 명령어](sqlite.md) { #sqlite-commands }

| 명령어 | 입력 아티팩트 | 상세 가이드 |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db`(`-wal` 파일 포함) | [Windows 타임라인](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db`(`-wal` 파일 포함) | [Windows 알림](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [웹 브라우저](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db`(각 `-wal` 파일 포함) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db`(`-wal` 파일 포함) | [진단 데이터](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db`(Windows 11 22H2 이후) | [Windows Search 색인](../artifacts/windows-search.md) |

## 소스 유형과 형식 변경 { #source-types-and-format-changes }

그룹은 Juntei가 현재 지원하는 형식을 나타냅니다. `parse-registry amcache`는 `Amcache.hve`를 읽으며,
SQLite Amcache 인벤토리 데이터베이스를 지원한다는 의미는 아닙니다. 아티팩트 파서 크레이트는 분리되어
있으므로 다른 저장 형식에 대한 지원을 독립적으로 추가할 수 있습니다.

이전의 평면적인 파서 이름은 위의 소스 및 아티팩트 경로로 대체되었습니다. 기존 파서 옵션은 아티팩트 이름
뒤에 그대로 지정하십시오. `auto-parse`와 기존 레지스트리 하위 명령어는 이름이 유지됩니다.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter`는 여러 소스 형식에 걸쳐 헌팅을 수행하므로 최상위 분석 명령어입니다.
`parse-registry persistence`의 전체 구성 인벤토리를 보완하여 131개의 검사, 허용/차단 분류, 페이로드
메타데이터, 적용 범위 및 타임스탬프 상관 분석을 제공합니다.

## [그룹 정책 분석](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>`는 도메인 컨트롤러의 데이터베이스에서 그룹 정책을 오프라인으로 재구성하며, SYSVOL과 수집된 컴퓨터가 있으면 함께 사용합니다. GPO와 그 변경 사항, 링크, 권한, WMI 필터, 각 GPO가 적용되는 대상, SYSVOL 폴더에 있는 설정, 그리고 각 컴퓨터가 적용했다고 기록한 내용을 보여 줍니다.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>`는 DPAPI 마스터 키, CREDHIST, 자격 증명 관리자 파일, 볼트, Wi-Fi 프로필, 그리고 Chromium 계열 브라우저의 `Local State` 파일에 있는 키를 하나의 명령어로 함께 읽습니다. 보호된 항목은 저마다 해당 마스터 키가 있어야 열 수 있기 때문입니다. 키 자료가 없으면 평문으로 저장된 내용과 수집된 `DPAPI_SYSTEM`으로 열 수 있는 항목을 보고하며, 나머지는 `--password`, `--ntlm-hash`, `--pvk`, `--master-key`, `--dpapi-system`으로 엽니다. 비밀 정보는 `--reveal`을 지정한 경우에만 기록됩니다.

## [이벤트 로그 카빙](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>`는 로그가 지워지거나 삭제된 뒤에도 남아 있는 이벤트 로그 청크를 디스크 이미지, 비할당 영역, 페이지 파일 또는 메모리 이미지에서 복구하고, Hayabusa에서 사용할 수 있도록 채널마다 `.evtx` 로그를 하나씩 기록합니다. NTFS 디스크 이미지에서는 사용 중인 로그의 청크를 제외하고, 삭제된 로그를 `$MFT`로부터 재구성합니다.

## [YARA 검사](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>`는 복원된 격리 페이로드와 `$MFT`의 상주 데이터를 포함한 수집 파일을 YARA 규칙으로 검사합니다. 기본적으로 YARA Forge Core 패키지를 내려받습니다. `--ruleset extended` 또는 `--ruleset full`로 더 넓은 패키지를 선택하고, `--rules <FILE_OR_DIRECTORY>`로 로컬 규칙을 사용해 오프라인으로 검사할 수 있습니다. 이 검사는 선택 사항이며 `auto-parse`와 별도로 실행됩니다.

## 최상위 사용법 { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

소스 페이지에는 명령어 사용법과 간단한 예가 수록되어 있습니다. 아티팩트 가이드는 증거, 출력 필드, 제한
사항 및 조사 전략을 설명합니다.
