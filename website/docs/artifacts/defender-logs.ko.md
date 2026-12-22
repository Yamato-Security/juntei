# Microsoft Defender 보호 로그 { #microsoft-defender-protection-logs }

## 로그에 기록되는 내용 { #what-the-logs-record }

Microsoft Defender는 이벤트 로그와는 별도로 문제 해결을 위한 자체 텍스트 로그를 기록합니다. 이벤트 로그가 덮어쓰이거나 지워진 뒤에도 이 로그에는 무엇이 실행되었고 무엇이 발견되었는지가 남아 있는 경우가 많습니다. `parse-file defender-logs`는 다음 로그를 읽습니다.

- **보호 로그**(`MPLog-<date>-<time>.log`):
  - Defender가 파일을 검사하게 만든 프로그램과 각 프로그램의 프로세스 ID, 검사에 가장 오래 걸린 파일(`EstimatedImpact`), 그리고 프로세스 검사의 개수(`ProcessCounts`)
  - 탐지(`DetectionAdd`, `DetectionEvent`), 그에 대해 수행된 조치(`DetectionClean`, `ThreatAction`), 그리고 탐지를 찾아낸 검사(`ResourceScan`)
  - Defender가 보고한 명령줄(`Threat`, `Lowfi`), 그리고 프로세스 메모리에서의 검사와 탐지(`EmsScan`, `EmsDetection`)
  - 클라우드에서 조회된 파일과 그 SHA-1 및 SHA-256(`SdnQuery`), 파일 시스템 필터가 차단했거나 검사하지 못한 파일(`BlockedFile`, `UnsuccessfulScan`), Defender가 판정 캐싱을 중단한 파일(`FilterCachingDisabled`), 그리고 파일의 원래 이름(`OriginalFileName`)
  - 동작 모니터링 원격 분석: 프로세스와 그 ID, 이미지 경로, SHA-256, 일치한 동작 시그니처(`BmTelemetry`)
  - 경로 및 프로세스 제외(`Exclusion`, `ProcessExclusion`), 실시간 보호 설정과 그 변경(`RtpPerf`, `RtpConfigChange`), 그리고 서비스 로그 헤더(`LogHeader`)
- **탐지 로그**(`MPDetection-<date>-<time>.log`): 서비스의 시작과 중지, 그리고 제품, 엔진, 시그니처의 버전(`ServiceStarted`, `ServiceStopped`, `Version`)

이 로그에 있는 줄 대부분은 Defender 자체의 문제 해결용 메시지입니다. Juntei는 위에 나열한 엔트리를 내보냅니다.

<span class="evidence-strength">가장 타당한 결론:</span> Defender가 기록된 시간에 해당 엔트리를 기록했습니다. `EstimatedImpact` 또는 `BmTelemetry` 엔트리에 있는 프로그램은 Defender가 그 프로그램 때문에 검사할 때 실행 중이었습니다. 탐지는 제품의 판정이며 위협이 실행되었다는 사실을 보여 주지 않습니다. 또한 치료 엔트리는 위협이 완전히 제거되었다는 사실을 보여 주지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

디렉터리 입력과 `auto-parse`는 어느 폴더에 있든 이 로그를 이름으로 찾습니다. `Support`에 있는 Defender의 다른 파일(예: `MpCmdRun.log`)은 형식이 달라 읽지 않습니다. Defender는 시간이 지나면서 새 로그를 시작하고 그중 일부만 보관하므로, 로그가 얼마나 이전까지 남아 있는지는 경우에 따라 다릅니다. `Support` 폴더 전체를 수집하십시오. Kumade는 Defender 폴더의 나머지 부분과 함께 이 폴더를 기본으로 수집합니다.

탐지 기록과 격리 데이터는 별도의 아티팩트입니다. [Defender 탐지 기록](defender-history.md)과 [Defender 격리 데이터](defender-quarantine.md)를 참조하십시오.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간 표기.** `TimeZone`은 각 `Time`이 어떻게 기록되었는지 나타냅니다.
  - `UTC`: 줄에 `Z`로 끝나는 시간 또는 오프셋이 있는 시간이 기록되어 있으며, Juntei는 이를 UTC로 바꿉니다. 최신 로그는 `Z` 없는 시간도 기록합니다. 이러한 시간은 헤더(`Current time: … UTC`)가 첫 번째 시간이 있는 줄과 60초 이내인 서비스 로그 안에서는 UTC로 읽습니다.
  - `Local`: 리소스 검사 블록과 위협 조치 블록은 컴퓨터의 로컬 시간을 월이 먼저 오는 형식으로 기록합니다(`03-10-2022 14:49:22`). 이때 `Time`에는 오프셋이 없으며, `super-timeline`은 `--assume-offset`을 지정한 경우에만 이 시간을 사용합니다.
  - `Unknown`: 시간대 없이 기록된 그 밖의 시간입니다. 예를 들어 탐지 로그의 시간이나, 헤더로는 UTC임을 알 수 없는 로그의 줄에 있는 시간이 여기에 해당합니다.

  Juntei는 파일 자체의 시간에서 시간을 가져오지 않습니다.
- **동작 모니터링 엔트리의 날짜는 해당 프로세스의 생성 시간입니다.** 이 시간은 Defender가 기록하는 FILETIME(`ProcessCreationTime`)에서 가져옵니다. 이 블록에는 Defender가 기록한 로컬 시간(`Details`의 `CreationTime`)도 남아 있습니다.
- **프로세스 검사의 개수에는 자체 시간이 없습니다.** `ProcessCounts`는 그 앞에 있는 시간이 있는 줄의 시간, 즉 검사 시작 시간을 사용합니다.
- **제외 줄에는 Defender 자체의 제외도 나열됩니다.** 실시간 보호가 시작될 때마다 Defender는 자신의 프로그램과 Windows 오류 보고를 위한 기본 제외를 포함하여 제외 목록을 기록합니다. 제외 줄의 시간은 Defender가 그 줄을 기록한 시간이며, 제외가 추가된 시간이 아닙니다.
- **경로는 Defender가 기록한 그대로입니다.** 드라이브 문자 경로, `\Device\HarddiskVolume<n>` 경로 또는 `\\?\` 경로이며, 아카이브 멤버(`->`)가 포함되기도 합니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 집계한 로그와 엔트리 수, 가장 자주 나타난 위협 이름, 기록된 제외가 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 엔트리마다 레코드를 하나씩 파일과 줄 순서대로 기록합니다. 손상이 있어도 실행은 중단되지 않습니다. 바이트 순서 표시만 있는 탐지 로그처럼 빈 로그는 보고한 뒤 건너뜁니다. 중간에 잘린 블록이나 유효한 UTF-16 또는 UTF-8이 아닌 텍스트는 레코드를 유지하며, `Problems`에 무엇이 잘못되었는지 표시됩니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `Time` | 엔트리의 시간입니다. UTC(RFC 3339, `Z`로 끝남)이거나, 로그에 시간대가 기록되지 않은 경우 오프셋 없는 시간(`YYYY-MM-DD HH:MM:SS`)입니다. 정밀도는 기록된 그대로입니다. 보호가 시작되기 전에 기록된 실시간 보호 로그(`RTP Start:N/A`)처럼 엔트리에 시간이 없으면 비어 있습니다. |
| `TimeZone` | `UTC`, `Local` 또는 `Unknown`입니다. 위의 주의 사항을 참조하십시오. |
| `Log` | `MPLog` 또는 `MPDetection`입니다. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` 또는 `Version`입니다. |
| `ThreatName` | `Trojan:BAT/Vigorf.A` 같은 위협 이름 또는 시그니처 이름입니다. |
| `Process` | 프로세스입니다: Defender가 파일을 검사하게 만든 프로그램, 차단된 파일을 연 프로세스, 메모리에서 검사된 프로세스 또는 동작 모니터링 엔트리의 이미지 경로. |
| `ProcessID` | Defender가 기록한 프로세스 ID입니다. |
| `Path` | 엔트리가 다루는 파일입니다: 탐지, 검사, 차단, 조회 또는 제외된 파일. |
| `CommandLine` | `Threat` 또는 `Lowfi` 엔트리의 명령줄입니다. 탐지 대상이 `CmdLine:` 으로 시작하면 `;internalCmdLine:` 표시가 있는 경우 그 앞까지 명령줄을 표시합니다. 전체 대상은 `Details` 에 남습니다. |
| `SHA1` | 파일의 SHA-1입니다: 클라우드에서 조회된 파일 또는 위협 조치가 적용된 파일의 값. |
| `SHA256` | 파일의 SHA-256입니다: 클라우드에서 조회된 파일 또는 동작 모니터링 엔트리의 이미지 값. |
| `Action` | `MP_THREAT_ACTION_QUARANTINE` 또는 `quarantine` 같은 수행된 조치입니다. |
| `Details` | 그 밖의 모든 값을 Defender가 기록한 레이블과 함께 기록된 순서대로 나타냅니다(CSV에서는 `Label: value; …`). JSON에서는 그 값들의 객체이며, 블록의 리소스처럼 두 번 이상 기록된 레이블은 모든 값을 목록으로 가집니다. |
| `SourceFile` | 읽은 파일로, 입력 디렉터리 기준 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `Line` | 엔트리가 시작되는 줄입니다. |
| `Problems` | 중간에 잘린 블록, 잘못된 텍스트 또는 유니코드가 아닌 경로입니다. 숨기지 마십시오. |

자체 열이 있는 값은 `Details`에 반복되지 않습니다. 엔트리가 같은 레이블을 두 번 이상 기록하면 첫 번째 값은 열에 들어가고 나머지 값은 `Details`에 남습니다. JSON과 JSONL에는 같은 필드가 있습니다. `Line`은 숫자, `Problems`는 목록이며, 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `SecurityProducts/DefenderLogs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `-Z`를 지정하면 UTC 시간이 해당 오프셋으로 표시되며, 로컬 시간과 알 수 없는 시간은 그대로 둡니다. `super-timeline`은 각 레코드의 `Time`으로 이벤트를 하나 만들고, `Defender detection added`, `Defender scanned files for a process` 또는 `Process created (Defender behavior monitoring)`처럼 Defender가 기록한 내용으로 레이블을 붙입니다. 오프셋 없는 시간은 `--assume-offset`을 지정한 경우에만 이벤트가 됩니다.

## 조사 전략 { #investigation-strategy }

1. 탐지(`DetectionAdd`, `DetectionEvent`)와 그 위협 및 경로, 그에 대해 수행된 조치(`DetectionClean`, `ThreatAction`)를 나열하십시오. 이를 [탐지 기록](defender-history.md)과 비교하십시오. 기록 파일이 사라진 탐지가 로그에는 남아 있을 수 있습니다.
2. `Threat`와 `Lowfi` 명령줄을 읽으십시오. Defender는 자격 증명 덤프나 작업 예약 같은 의심스러운 명령줄을 보고합니다. 낮은 충실도 보고(`Lowfi`)는 아무것도 차단하지 않습니다.
3. `EstimatedImpact` 및 `BmTelemetry` 엔트리에 있는 프로그램을 나열하십시오. 각 프로그램은 그 시간에 해당 프로세스 ID로 실행 중이었습니다. 다른 흔적이 없는 도구를 찾으십시오.
4. `SdnQuery` 및 `BmTelemetry` 엔트리의 SHA-1과 SHA-256 값을 지표로 삼아 다른 컴퓨터의 로그에서 검색하십시오.
5. `Exclusion` 및 `ProcessExclusion` 엔트리에서 Defender 자체의 것이 아닌 경로를 확인하십시오. 공격자가 추가한 제외가 있으면 공격자의 도구는 검사되지 않습니다.
6. Defender 이벤트 로그, Prefetch, Amcache 및 USN 저널로 확인하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 공개 파일을 사용하며, 로그 자체의 텍스트에 있는 엔트리를 셉니다.

- DFIRArtifactMuseum에 있는, APT Simulator를 실행한 뒤의 Windows 10 및 Windows Server 2022 보호 로그와 Belkasoft CTF의 로그. 파서는 세 보호 로그에서 Intrinsec의 `mplog_parser`가 읽는 모든 행과 함께, 그 도구가 놓치는 엔트리(번호가 붙은 `DETECTION_ADD#1` 줄, 다른 소스의 탐지 이벤트, 그 밖의 검사 실패와 EMS 검사)도 읽습니다.
- 같은 CTF의 탐지 로그와 빈 탐지 로그.
- CrowdStrike, Intrinsec, artefacts.help가 문서화한 줄 형식으로 파서 테스트를 위해 작성한 보호 로그로, 공개 로그에 없는 엔트리를 포함합니다.
- 중간에 잘린 블록, UTF-16에서 홀수로 남은 마지막 바이트, `Support` 폴더의 다른 파일.

## 추가 정보 { #further-details }

- [Defender 탐지 기록](defender-history.md): 탐지마다 하나의 파일
- [Defender 격리 데이터](defender-quarantine.md): 격리된 파일
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
