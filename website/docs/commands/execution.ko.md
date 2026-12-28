# 파일 명령어 { #file-commands }

`parse-file`는 아티팩트별 파일을 처리합니다: Prefetch, 바로 가기, Jump Lists, .NET Framework의 사용 로그, CryptoAPI의 URL 캐시, Defender
탐지 기록, 로그 및 격리 데이터, Windows 방화벽 로그, Windows 11 메모장이 보관한 탭, PowerShell 기록 및 트랜스크립트, Outlook의 PST, OST, MSG 및 OFT 파일, 휴지통의 인덱스 파일, 작업 스케줄러의 작업 파일, AnyDesk, TeamViewer, Splashtop, RustDesk, Atera 및 ScreenConnect의 로그, IIS, Apache, Nginx 및 Tomcat의 액세스 로그, Unix 셸과 Python 및 Node.js 프롬프트의 기록, 그리고 탐색기의 썸네일 캐시. 자동(Automatic) Jump Lists는 복합 파일(compound file) 컨테이너를 사용하고, 사용자 지정(Custom)
Jump Lists는 다른 바이너리 레이아웃을 사용합니다. 두 가지 모두 같은 아티팩트 명령어에 속합니다.

Windows 11 22H2+ · [프로그램 호환성 관리자 로그](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

로그마다 레코드를 하나씩 출력하며, 로그 이름의 바탕이 된 프로그램, 프로필 경로에서 얻은 사용자, 런타임의
아키텍처, 그리고 로그의 줄에서 얻은 바인딩 컨텍스트, GAC 어셈블리, 네이티브 이미지가 포함됩니다. 로그에는 시간이
없으므로 대신 파일의 `$MFT` 시간을 확인하십시오. 요약에는 사용자와 프로그램이 나열됩니다.
[.NET CLR 사용 로그](../artifacts/clr-usage-logs.md)를 참조하십시오.

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

캐시 엔트리마다 레코드를 하나씩 출력하며, URL, 마지막 동기화 시간(UTC), 서버의 응답 정보, 콘텐츠의 종류와
해시가 포함됩니다. 요약에는 `certutil -urlcache`로 가져온 파일처럼 인증서 데이터가 아닌 다운로드가 나열됩니다.
[CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)를 참조하십시오.

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

각 탐지의 리소스마다 레코드 하나를 출력하며, Defender가 격리하지 않은 위협도 포함합니다.
[Defender 탐지 기록](../artifacts/defender-history.md)을 참조하십시오.

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender의 보호 로그와 탐지 로그가 기록하는 엔트리마다 레코드 하나를 출력합니다. 검사된 프로그램, 탐지와 그에 대해
수행된 조치, 명령줄, 해시가 포함된 클라우드 조회, 차단된 파일, 동작 모니터링, 제외, 서비스 시작과 버전이 포함됩니다.
[Defender 보호 로그](../artifacts/defender-logs.md)를 참조하십시오.

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

추출 시 바이너리 보안 스트림을 보존하며, 소유권, 권한 및 SDDL을 담은 읽기 쉬운 `.security_descriptor.txt`
보고서도 생성합니다. [Defender 격리 데이터](../artifacts/defender-quarantine.md)를 참조하십시오.

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

로그의 줄마다 레코드를 하나씩 출력합니다. 방화벽이 허용한 연결, 드롭한 패킷, 이벤트 손실을 알리는 줄이 해당하며, 각 줄은 로그 자체의 `#Fields` 헤더에 따라 읽고 시간은 컴퓨터의 로컬 시간으로 기록된 그대로 둡니다. 요약에는 드롭된 패킷의 출발지와, 로컬 포트별로 허용된 인바운드 연결이 나열됩니다. [Windows 방화벽 로그](../artifacts/firewall.md)를 참조하십시오.

## `parse-file group-policy` { #parse-file-group-policy }

[그룹 정책 파일](../artifacts/group-policy.md#files) — 로컬 정책, 캐시된 템플릿, 레지스트리 설정, 보안 템플릿, 기본 설정 및 스크립트 등록 정보

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

각 요청에 적용되는 필드 헤더로 IIS W3C 로그를 분석합니다. 접근 시각은 UTC이며 경로와 쿼리는 기록된 인코딩을 유지합니다. 원본 파일과 행 번호로 증거를 확인할 수 있습니다.

`#Fields:` 헤더에 `cs-uri-stem`이 포함된 IIS `.log` 파일을 사용하십시오. Juntei는 지원되는 첫 번째 헤더 앞의 행을 건너뜁니다.

Juntei는 `#Fields:` 헤더에 `cs-uri`와 `s-reason`이 있는 HTTP.sys 오류 로그도 읽습니다. 기본 위치는 `Windows/System32/LogFiles/HTTPERR`입니다. `LogType`을 `HTTPERR`로 필터링한 뒤 `ErrorReason`과 `QueueName`을 확인하십시오. HTTP.sys는 요청이 IIS에 도달하기 전에 오류를 기록할 수 있습니다. 상태 코드가 없으면 결과를 알 수 없습니다. 단일 레코드 Sigma 규칙은 이 오류에도 적용되지만, IIS 상관 분석에서는 제외됩니다.

`LoggedURI`에는 HTTP.sys가 기록한 `cs-uri` 값 전체가 보존됩니다. HTTP.sys가 이미 값을 디코딩하거나 잘랐을 수 있으므로 첫 번째 `?`를 기준으로 구분한 `URIStem`과 `URIQuery`는 추정값입니다.

HTTPERR 레코드가 사용자 지정 상관 분석 규칙에서 참조하는 기본 규칙과 일치하면 스캔당 한 번 억제된 알림 수와 함께 경고가 표시됩니다. 개별 알림을 유지하려면 Sigma의 `correlation` 블록에 `generate: true`를 추가하십시오. HTTPERR 레코드는 계속 상관 분석에서 제외됩니다.

IIS2heal 규칙은 의심스러운 사용자 에이전트, 페이로드 조각, 웹 셸로 의심되는 경로를 탐지합니다. 상관 규칙 중 하나는 동일한 클라이언트와 사이트에서 리디렉션 또는 접근 거부 후 30분이 지나기 전에 `200` 응답이 반환된 경우를 찾습니다. 두 경로는 표기가 달라야 하지만, 정규화하면 같은 값이 되어야 합니다. 두 번째 요청의 `cs-username` 열에 `-`가 기록되어야 하며 열 자체가 없으면 조건을 충족하지 않습니다.

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

선택 사항인 Sigma 검사에는 NemesIIS 및 IIS2Bleed 요청 지표가 포함됩니다. 탐색이나 실패한 시도에서도 경보가 발생할 수 있습니다. 코드 실행 여부는 HTTP 상태와 엔드포인트 증거를 대조해 판단하십시오. `--sigma-rules`로 Sigma 상관 규칙도 불러올 수 있습니다. 내장된 IIS2Bleed 상관 규칙은 8.3 짧은 이름 요청 뒤에 같은 클라이언트로 범위 응답이 이어지면 탐지합니다. Juntei는 서버와 사이트가 같은 요청을 연결합니다. IIS에 해당 필드가 없으면 사이트별로 디렉터리를 나누고 같은 사이트의 순환 로그를 한곳에 모으십시오.

[공통 IIS 규칙](https://github.com/Yamato-Security/iis-sigma-rules)은 디코딩된 URI에서 SQL 삽입, 크로스 사이트 스크립팅, 운영 체제 명령 삽입, 경로 탐색 공격, 서버 측 요청 위조의 흔적을 찾습니다. 페이로드를 검사하는 6개 규칙은 일반적인 `404` 응답을 제외합니다. 하지만 `404.5`, `404.11`, `404.18`, `404.19` 응답은 IIS 요청 필터가 공격 시도를 차단했을 수 있으므로 페이로드가 일치하면 경고합니다. 로그를 내보낼 때 `sc-substatus` 필드를 유지하십시오. 표준 W3C 로그에는 POST 요청 본문이 기록되지 않습니다.

IIS 로그에서 Exchange ProxyShell의 특징적인 라우팅, Exchange 정적 리소스에 대한 비정상적인 POST 요청, SharePoint ToolShell의 흔적, 와일드카드를 이용한 8.3 파일 이름 탐색, F5 iControl Bash 엔드포인트에 대한 POST 요청도 탐지합니다. `cs-uri-query`와 `cs(Referer)` 필드가 있으면 유지하십시오.

다른 규칙은 민감한 경로에 대한 요청, 강제 브라우징, 업로드 폴더의 스크립트, 스캐너의 사용자 에이전트를 탐지합니다. `304` 응답에는 파일 내용이 포함되지 않습니다. 스크립트 경로에 대한 `PUT` 성공은 WebDAV의 `MOVE` 또는 `COPY`보다 우선순위가 높습니다. 파일 작업 기록에서 대상 경로를 확인하십시오. 암호 추측 규칙은 같은 클라이언트가 동일한 사이트에서 5분 이내에 IIS 로그온에 20회 이상 실패하면 경고합니다.

CVE-2026-105519 규칙은 `cs-uri-stem`과 `cs-uri-query`를 결합하여 경로와 쿼리의 경계에서 디렉터리 탐색 패턴을 찾습니다. 서버가 오류를 반환한 시도도 탐지합니다. `200` 응답만으로는 권한 검사를 우회했다고 단정할 수 없습니다.

Juntei는 IIS 로그에서 FTP, SMTP 또는 NNTP로 식별되는 트래픽을 건너뜁니다. 요청이 많은 서버는 수백만 건을 기록할 수 있으므로 [`super-timeline`](super-timeline.md)은 기본적으로 Sigma 경보만 추가합니다. 모든 요청을 추가하려면 `--include-iis-requests`를 지정하십시오.

Apache, Nginx, Tomcat에는 [`parse-file web-access-logs`](#parse-file-web-access-logs)를 사용하십시오. 같은 요청 열을 출력하고 IIS 전용이 아닌 규칙을 실행합니다.

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

[Jump Lists](../artifacts/jump-lists.md)를 참조하십시오.

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

[LNK 바로 가기](../artifacts/lnk.md)를 참조하십시오.

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

탭마다 레코드를 하나씩, WindowState 사본마다 레코드를 하나씩 출력합니다. 탭 레코드에는 저장된 파일의 경로, 인코딩, 줄 끝 형식, 설정, 텍스트가 들어 있으며, 텍스트에는 메모장이 텍스트 뒤에 보관하는 저장되지 않은 편집이 재생되어 있습니다. 창 레코드에는 탭 순서, 활성 탭, 창의 위치와 크기가 들어 있습니다. 요약에는 저장되지 않은 텍스트가 있는 모든 탭이 나열됩니다. [메모장 탭](../artifacts/notepad-tabs.md)을 참조하십시오.

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

테이블은 읽은 파일, 그 폴더, 모든 항목(폴더의 숨겨진 항목과 첨부 파일에 포함된 항목 포함), 받는 사람,
첨부 파일, 연락처, 일정 항목, 작업이며, `--properties`를 사용하면 저장된 그대로의 모든 속성도 포함됩니다.
[Outlook](../artifacts/outlook.md)을 참조하십시오.

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

실행 사전(각 프로그램의 마지막 실행)과 일반 데이터베이스(비정상 종료, 차단된 드라이버, 실패한 설치 프로그램,
리졸버 호출)의 줄마다 레코드를 하나씩, 기록된 그대로의 UTC 시간과 함께 출력합니다.
[프로그램 호환성 관리자 로그](../artifacts/pca.md)를 참조하십시오.

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

`-o` 없이 레코드를 stdout으로 쓰려면 `-t`를 지정하십시오. 둘 다 없으면 요약을 표시합니다. `json`은 읽기 좋게 정렬된 개별 객체를 쓰고 `jsonl`은 한 줄에 객체 하나를 씁니다. 독립 실행 명령에는 `-Z` 옵션이 없습니다. 인코딩 및 해석은 [PowerShell 기록](../artifacts/powershell-history.md)을 참조하십시오.

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

세션 시작, 명령(출력 포함), 세션 종료마다 레코드를 하나씩, PowerShell이 컴퓨터의 로컬 시간으로 기록한 시간과 함께 출력합니다. 명령에는 호출 헤더가 있을 때만 시간이 있습니다. [PowerShell 트랜스크립트](../artifacts/powershell-transcripts.md)를 참조하십시오.

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

[Prefetch](../artifacts/prefetch.md)를 참조하십시오.

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

[RDP 비트맵 캐시](../artifacts/rdp-cache.md)를 참조하십시오.

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

[휴지통](../artifacts/recycle-bin.md)을 참조하십시오.

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

연결, 세션 요청, 원격 ID 또는 주소, 인증, 파일 전송, 명령, 세션 종료마다 레코드를 하나씩 출력하며, 각 레코드에는
기록된 그대로의 줄과 시간, 그리고 UTC 시간의 근거가 포함됩니다.
[원격 액세스 도구 로그](../artifacts/remote-access-logs.md)를 참조하십시오.

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

기록 항목마다 레코드를 하나씩 파일 순서대로 출력하며, 각 레코드에는 사용자, WSL 배포판, 셸이 해당 항목에 기록한
시간(bash 타임스탬프, zsh의 `EXTENDED_HISTORY`, fish)이 UTC로 포함됩니다. 대부분의 항목에는 시간이 없습니다.
[Unix 셸 및 REPL 기록](../artifacts/shell-history.md)을 참조하십시오.

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

각 작업의 동작마다 레코드를 하나씩 출력하며(동작이 없는 작업은 레코드 하나), 각 레코드에는 명령 또는 COM 처리기, 작업을 실행하는 계정, 문장으로 나타낸 트리거, 모든 설정, 등록 정보가 포함됩니다. 작업 스케줄러 1.0 `.job` 파일(`Windows\Tasks\*.job`)도 같은 열을 채우며, 마지막 실행 시간(현지 시간), 종료 코드, 상태를 추가합니다. 이 파일에는 계정이 기록되지 않습니다. 시간은 기록된 그대로 두며, 어떤 시간대를 기준으로 하는지도 함께 표시합니다. 요약에는 `\Microsoft\` 밖의 작업이 실행하는 명령이 표시됩니다.
[예약된 작업 파일](../artifacts/scheduled-tasks.md)을 참조하십시오.

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

캐시된 썸네일마다 레코드를 하나씩 출력하며, 각 레코드에는 캐시 ID, 식별자, 이미지 형식과 크기, SHA-256, Windows의
체크섬이 일치하는지 여부, 그리고 `thumbcache_idx.db`에서 얻은 같은 캐시 ID를 보관한 캐시 목록이 포함됩니다.
`--extract`는 각 이미지를 Windows가 저장한 그대로 캐시 파일마다 폴더를 나누어 저장합니다. 캐시 ID는 Windows
Search의 `System.ThumbnailCacheId`이며, 이를 통해 썸네일을 파일의 경로와 연결할 수 있습니다.
[썸네일 캐시](../artifacts/thumbcache.md)를 참조하십시오.

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common 및 Combined Log Format의 로그에서 요청마다 레코드를 하나씩 `parse-file iis`와 같은 요청 열로 출력합니다. 가상 호스트와 추가 필드의 유무, 일반 텍스트 또는 gzip 압축 여부와 관계없이 읽습니다. 열에는 기록된 오프셋과 함께 UTC로 나타낸 시간, 클라이언트, 메서드·경로·쿼리로 나눈 요청, 상태, 크기, 사용자, 사용자 에이전트, 참조 페이지(Referer)가 포함됩니다. 이스케이프는 디코딩되며 `Raw`에는 기록된 그대로의 행이 남습니다. 액세스 로그 행이 아닌 행도 레코드로 남고, 그 이유가 `Problems`에 표시됩니다. 디렉터리 입력은 내용으로 로그를 인식합니다. `--sigma`는 IIS 전용이 아닌 내장 웹 서버 규칙 21개로 요청을 검사합니다.
[웹 액세스 로그](../artifacts/web-access-logs.md)를 참조하십시오.

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI 리포지토리](../artifacts/wmi-repository.md) · 네임스페이스, 클래스, 인스턴스 및 이벤트 필터와 소비자 간 연결

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
