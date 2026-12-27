# 진단 데이터(EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## 데이터베이스에 기록되는 내용 { #what-the-database-records }

Windows는 Connected User Experiences and Telemetry 서비스(`DiagTrack`)를 통해 진단 데이터를 Microsoft로 보냅니다.
**진단 데이터 뷰어 켜기**(설정 > 개인 정보 및 보안 > 진단 및 피드백의 진단 데이터 보기 아래)를 켜면, 서비스는
진단 데이터 뷰어 앱이 표시할 수 있도록 모든 이벤트의 사본을 SQLite 데이터베이스인 `EventTranscript.db`에도
보관합니다. 이 설정은 기본적으로 꺼져 있으므로 대부분의 컴퓨터에는 이 데이터베이스가 없습니다.

각 이벤트에는 이름(`Win32kTraceLogging.AppInteractivitySummary`, `Microsoft.NotepadApp.ProcessLaunchStart` 등),
시간, 이벤트와 관련된 사용자의 SID(시스템이면 비어 있음), 이벤트를 기록한 바이너리, 생산자(Windows, Microsoft
Edge 등), JSON 페이로드가 있습니다. 페이로드의 `data`에는 이벤트 고유의 필드가, `ext`에는 이벤트가 발생한 장치,
운영 체제, 앱, 사용자가 들어 있습니다. 이벤트는 개인 정보 태그로 분류됩니다. Browsing History, Product and Service
Usage, Product and Service Performance, Software Setup and Inventory, Device Connectivity and Configuration 등이
있습니다. 조사에 쓸 수 있는 이벤트는 다음과 같습니다.

- `Win32kTraceLogging.AppInteractivitySummary`: 전면에 있던 앱입니다. 앱 ID와 버전별로 `AggregationStartTime`,
  포커스를 받은 시간, 키보드, 마우스 및 기타 입력의 초 수가 기록됩니다.
- Microsoft Edge의 `…HistoryJournal…` 이벤트(Browsing History 태그): 탐색한 페이지입니다. `navigationUrl`, 페이지
  제목, 탭, 참조 페이지가 기록됩니다.
- 앱 실행(`Microsoft.NotepadApp.ProcessLaunchStart` 등), 소프트웨어 설치 및 업데이트 이벤트, 장치와 그 드라이버.

<span class="evidence-strength">가장 타당한 결론:</span> 원격 분석 클라이언트가 자신의 시계로 이벤트 시간에 이
페이로드와 함께 이 이벤트를 기록했습니다. 이벤트가 무엇을 보여 주는지는 생산자와 페이로드에 따라 다릅니다. 많은
이벤트는 동작이 아니라 주기적인 요약이나 상태 보고입니다.

## 위치와 수집 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

데이터베이스는 뷰어가 켜져 있는 동안에만 존재하며, 뷰어를 끄면 데이터베이스가 삭제됩니다. 서비스는 데이터베이스를
SQLite의 미리 쓰기 로그(WAL) 모드로 열어 두므로, 최신 이벤트는 SQLite가 데이터베이스 파일에 복사할 때까지
`EventTranscript.db-wal`에만 있습니다. 항상 `-wal` 파일을 함께 수집하십시오. `-shm` 파일은 로그의 인덱스일 뿐이며
필요하지 않습니다. 볼륨 섀도 복사본에서 파일을 복사하거나 잠긴 파일을 읽을 수 있는 수집 도구를 사용하십시오.
디렉터리 입력과 `auto-parse`는 깊이와 관계없이 모든 `EventTranscript.db`를 그 옆의 파일과 함께 읽습니다.
데이터베이스 하나에는 `-f`를 사용하십시오.

설정은 레지스트리에 있습니다. `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(뷰어가 켜져 있는 동안 `EnableEventTranscript`가 1)와, 진단 데이터 수준을 나타내는
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection`(선택적 진단 데이터이면 `AllowTelemetry`가
3)입니다. Juntei는 이 값들을 읽지 않습니다.

## 분석 시 주의 사항 { #analyst-cautions }

- `Time`은 이벤트의 `timestamp` 열로, UTC 기준의 FILETIME입니다. 테스트한 모든 데이터베이스에서 페이로드의
  `time`과 같은 시점이었습니다. 다만 이 시간은 원격 분석 클라이언트의 시계이며, 시스템 시계와 다를 수 있습니다.
  일시 중지와 재개를 거친 랩 VM에서는 모든 이벤트 시간이 시스템 시계보다 4일 10시간 늦었습니다. 재개할 때마다
  Windows가 시스템 시계를 앞으로 맞췄지만 원격 분석 클라이언트의 시계는 따라가지 않았기 때문입니다. 시간에
  의존하기 전에 몇몇 이벤트를 다른 출처와 비교하십시오. `AppInteractivitySummary` 이벤트가 도움이 됩니다. 그
  이벤트의 시간은 집계의 끝이므로 `AggregationStartTime`에 `AggregationDurationMS`를 더한 값이 이벤트 시간에
  가까워야 하며, 랩 VM의 데이터베이스에서 `AggregationStartTime`은 시스템 시계에서 온 값이었습니다.
- 데이터베이스는 기본적으로 최대 1GB 또는 30일분의 이벤트 중 먼저 도달하는 쪽까지 보관하며, 그보다 오래된
  이벤트는 제거됩니다(Microsoft의 진단 데이터 뷰어 문서 기준이며, 뷰어 앱에서 이 한도를 바꿀 수 있습니다).
  `TelClientSynthetic.EventTranscriptEnabled_0`은 뷰어가 켜진 시점을 기록하며, 랩 VM에서는 첫 번째 이벤트였습니다.
- 시스템 이벤트에서는 `UserSID`가 비어 있습니다. 잘 알려진 SID는 `User`에 이름이 기록됩니다. 로컬 또는 도메인
  계정의 SID는 데이터베이스에 이름이 없으므로 이름으로 변환되지 않습니다. 페이로드의 `ext.user.localId`와
  `ext.device.localId`는 원격 분석용 사용자 및 장치 식별자이며, 이름이 아닙니다.
- `LoggingBinary`는 이벤트를 기록한 프로그램 또는 DLL입니다(`svchost.exe` 안의 서비스이면 `svchost_?<dll>?`,
  패키지 앱이면 패키지 전체 이름, Windows가 알지 못했으면 `?unknown?`). 이벤트가 다루는 프로그램과 항상 같지는
  않으므로 페이로드를 읽으십시오.
- 태그는 데이터베이스 자체의 테이블(`event_tags`와 `tag_descriptions`)에서 가져오며, 데이터베이스에 영어 이름이
  있으면 영어로 표시됩니다.
- 페이로드는 JSON 개체 그대로 유지됩니다. JSON 개체가 아니거나 1MiB보다 긴 페이로드는 텍스트로 유지되고(1MiB에서
  잘림) `Problems`에 표시됩니다.
- `-wal` 파일에는 이전 버전의 페이지가 남아 있습니다. 그곳이나 여유 공간에 남아 있는 삭제된 이벤트는 `Status`가
  `Deleted`인 행으로, 신뢰도 및 발견된 위치와 함께 복구됩니다. 테이블에 아직 있는 이벤트의 사본은 기록되지
  않습니다. 시간이 없는 카빙 레코드(테이블 구조로부터 재구성한 것)는 제외되며, 데이터베이스의 문제로 집계됩니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로
출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도
출력이 데이터베이스나 그 `-wal` 또는 `-shm` 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 SQLite를 사용하지 않고 데이터베이스를 변경하지 않은 채 읽으며, `-wal` 파일의 커밋된 프레임을 SQLite와
같은 방식으로 적용합니다. `events_persisted`의 행마다 레코드를 하나씩 기록하며, 생산자, 공급자 그룹, 태그,
범주를 각 테이블에서 가져와 넣은 다음, 복구된 삭제 이벤트를 기록합니다. 열은 이름으로 찾으므로 `user_version`
11(`producer_id_text`)과 12(`producer_id_name`)의 생산자 이름을 모두 읽을 수 있으며, 조회 테이블이 없는
데이터베이스에서는 ID가 그대로 유지됩니다. 데이터베이스 하나에서 최대 5,000,000개의 이벤트를 읽습니다.

요약에는 데이터베이스 수(및 `-wal` 파일이 적용된 수), 이벤트 수, 이벤트 이름 수, 생산자별 이벤트 수, 사용자 SID
수, 이벤트 시간의 범위, 시간이 없는 이벤트 수, 복구된 삭제 이벤트 수, 커밋되지 않았거나 유효하지 않은 로그
프레임의 행 수, 문제 수가 집계됩니다. `-wal` 파일이 없거나 읽을 수 없거나 손상된 데이터베이스는 보고한 뒤 가능한
범위까지 읽습니다. 이름이 `EventTranscript.db`이지만 이 데이터베이스가 아닌 파일은 보고한 뒤 건너뜁니다. 다른
데이터베이스는 계속 읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SourceFile` | 읽은 데이터베이스로, 입력 디렉터리 기준 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `Status` | `Live`는 현재 행, `Deleted`는 복구한 삭제 행을 나타냅니다. `Uncommitted`는 커밋되지 않은 트랜잭션에서, `InvalidWAL`은 유효하지 않은 로그 프레임에서 가져온 행입니다. 두 유형 모두 내보내기에는 포함되지만 삭제 건수와 `super-timeline`에서는 제외됩니다. |
| `Time` | `timestamp`에서 가져온 이벤트의 시간(UTC)으로, 원격 분석 클라이언트의 시계 기준입니다. |
| `EventName`, `EventNameHash` | `full_event_name`(공급자의 이름과 이벤트의 이름)과, 태그 테이블이 사용하는 그 해시입니다. |
| `Producer`, `ProducerID` | `producers`에서 가져온 생산자의 이름(Windows, Microsoft Edge 등)과 그 ID입니다. |
| `ProviderGroupGUID`, `ProviderGroupID` | `provider_groups`에서 가져온 공급자 그룹의 GUID와 그 ID입니다. |
| `LoggingBinary`, `FriendlyLoggingBinary` | 이벤트를 기록한 바이너리와 그 표시 이름입니다. 일부 행의 끝에 붙은 NUL 문자는 제거됩니다. |
| `UserSID`, `User`, `UserSource` | 저장된 그대로의, 이벤트와 관련된 SID입니다. `User`는 잘 알려진 SID에만 이름을 붙이며(`UserSource`는 `WellKnownSID`), 그 밖의 SID에서는 비어 있습니다. |
| `Tags` | `event_tags`와 `tag_descriptions`에서 가져온 이벤트의 개인 정보 태그입니다(CSV에서는 `, `로 구분). 설명이 없는 태그는 번호를 유지합니다. |
| `Categories` | 데이터베이스에 있는 경우, `event_categories`와 `categories`에서 가져온 이벤트의 범주입니다. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | 저장된 그대로입니다. 이벤트의 키워드 비트, 핵심 이벤트인지 여부, 전송할 때의 페이로드 압축 크기입니다. |
| `Payload` | JSON 페이로드입니다. CSV에서는 압축된 JSON 텍스트, JSON과 JSONL에서는 개체 자체입니다. JSON 개체가 아니거나 너무 길면 텍스트입니다(`Problems` 참조). |
| `RowID` | 이벤트의 행 ID입니다. |
| `OtherColumns` | 행에서 해석되지 않으며 값이 있는 열입니다(`extra1`~`extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 복구된 행에 대해, 테이블과의 대응이 얼마나 확실한지, 레코드가 발견된 위치(페이지, 오프셋, 여유 공간 또는 이전 `-wal` 프레임), 값이 손실된 열입니다. |
| `Problems` | 시간이 아닌 시간, 테이블에 없는 ID, JSON 개체가 아니거나 잘린 페이로드 및 손상입니다. 숨기지 마십시오. |

시간이 0이면 필드가 비어 있습니다. 1980년 이후의 FILETIME이 아닌 시간은 필드에서 제외되고 `Problems`에 표시됩니다.
JSON과 JSONL은 같은 필드를 같은 순서로, 타입이 지정된 값으로 유지합니다. 숫자는 숫자 그대로이고 누락된 값은
`null`입니다. `Tags`, `Categories`, `LostColumns`는 목록이고 `Payload`와 `OtherColumns`는 개체입니다.
`auto-parse -Z`는 `Time`을 변환하고 페이로드는 저장된 그대로 둡니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `SystemInformation/EventTranscript.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j`
타임라인에 추가합니다. `super-timeline`은 시간이 있는 이벤트마다 이벤트를 하나씩 만듭니다.

| 필드 | 이벤트 |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

이 이벤트는 `recorded_activity`입니다. 이벤트의 경로는 로깅 바이너리이며, 사용자는 잘 알려진 이름이고 없으면
SID입니다. 페이로드는 파싱된 출력에만 남습니다. 시간이 없는 이벤트는 파싱된 출력에 남으며 시간이 없는 레코드로
집계됩니다.

## 조사 전략 { #investigation-strategy }

1. 먼저 시계를 확인하십시오. 첫 번째와 마지막 이벤트 시간을 수집 시간과 비교하고, `AppInteractivitySummary`
   이벤트의 `AggregationStartTime`을 그 이벤트 시간과 비교하십시오.
2. `Tags`를 Browsing History로 필터링하고 `Payload.data.navigationUrl`에서 Edge가 탐색한 페이지를 읽으십시오.
3. `AppInteractivitySummary` 이벤트에서 전면에 있던 앱과 그 시간 및 입력량을 읽고, 앱 실행 이벤트에서 시작된
   프로그램을 읽으십시오.
4. `Tags`가 Software Setup and Inventory인 이벤트에서 설치, 업데이트 또는 제거된 소프트웨어를 살펴보십시오.
5. [웹 브라우저](browser.md), [Windows 타임라인](activities-cache.md), [SRUM](srum.md), [Prefetch](prefetch.md) 및
   이벤트 로그로 교차 검증하십시오.

## 테스트한 버전 { #tested-versions }

- Plaso의 공개 데이터베이스: Windows 10 빌드 19041, `user_version` 11, Windows와 Microsoft Edge의 이벤트 2,526개.
  값이 Plaso의 테스트와 일치합니다.
- 랩 VM의 데이터베이스: Windows 11 빌드 26300, `user_version` 12, `-wal` 파일 포함. 그중 이벤트 6개를 식별자를
  바꾸어 테스트에 보관합니다.
- 합성 데이터베이스: 두 언어의 태그, 범주, 아무것도 가리키지 않는 생산자와 공급자 그룹, JSON이 아니거나 너무 긴
  페이로드, 누락된 시간, 삭제된 이벤트와 커밋되지 않은 이벤트, 조회 테이블이 없는 이벤트 테이블, 손상된 파일,
  누락된 파일, 다른 종류의 파일.

결과는 Python `sqlite3` 모듈이 독립적으로 읽은 결과와 비교했습니다.
[파서 검증](../resources/validation.md#diagnostic-data)을 참조하십시오.

## 추가 정보 { #further-details }

- [Microsoft — 진단 데이터 뷰어 개요](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — 미리 쓰기 로그](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
