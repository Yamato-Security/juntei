# 슈퍼 타임라인 { #super-timeline }

`super-timeline`은 파싱된 아티팩트를 공통 스키마의 이벤트로 변환합니다. 출력은
**기본적으로 정렬되지 않습니다**. 작업자가 끝나는 순서와 관계없이, 발견된 입력 파일의 순서와 각 파서가 타임스탬프를
이벤트로 투영하는 순서를 따릅니다. 시간순으로 정렬하고 중복을 통합하려면 `--sort`를 추가하십시오. Prefetch 레코드 하나에는 실행
시간이 여러 개 들어 있을 수 있고, MFT 레코드 하나에는 파일 타임스탬프가 8개 이상 들어 있을 수 있습니다. 이러한
타임스탬프는 각각 별도의 레이블이 붙은 이벤트가 됩니다. 덕분에 각 타임스탬프가 실제로 무엇을 의미하는지 놓치지
않고 서로 다른 출처의 증거를 비교하기가 쉬워집니다.

원본 증거 디렉터리가 아니라 [`auto-parse`](auto-parse.md)의 결과에서 시작하십시오.

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

파싱된 파일, 매니페스트, 원본 증거는 그대로 보관하십시오. 타임라인은 분석을 위해 레코드를 투영한 결과물일 뿐이며,
이러한 레코드를 대체하지 않고 네이티브 Plaso 저장 파일을 만들지도 않습니다.

## 사용법 { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE`은 여러 번 지정하거나 단독으로 사용할 수 있습니다. Hayabusa를 실행하지 않고, 기존 이벤트/경보의
타임스탬프와 규칙 컨텍스트를 가져옵니다. `Details`가 문자열인 정보(informational) 수준 이벤트도 지원합니다.
`--artifact mft,prefetch`는 투영 대상을 선택한 아티팩트 식별자로 제한합니다. 시간 범위의 한계는 경계 시각을
포함하며, 명시적인 UTC 오프셋이나 `Z`가 있어야 합니다.

### 입력 선택 { #choosing-an-input }

| 입력 | 식별 방법 |
|---|---|
| `-d DIR` | `manifest.json`이 성공한 주 작업, 아티팩트 ID, 컴퓨터, 정확한 출력 파일을 제공합니다. 같은 결과의 두 사본을 함께 가져오지 않도록 `auto-parse -j`의 보조 작업은 제외됩니다. `partial`인 WMI 기본 작업의 행도 시간 없는 레코드 수에 포함됩니다. |
| `-f FILE` | 네이티브 JSON/JSONL은 레코드에 포함된 `Artifact` 및 `Comp` 필드를 사용합니다. 이러한 태그가 없는 내보내기에는 `--input-artifact`가 필요하며, 단독 CSV에는 항상 필요합니다. |
| `--computer NAME` | 입력 레코드에 컴퓨터 이름이 없을 때 사용하는 대체 값입니다. 지정하지 않으면 알 수 없는 컴퓨터는 명시적으로 `Unknown`이 됩니다. |
| `--hayabusa FILE` | Hayabusa 타임스탬프, 규칙 메타데이터, 컴퓨터, 그리고 있는 경우 `EvtxFile`을 담은 JSONL입니다. |

현재 매니페스트는 파싱된 디렉터리를 다른 위치로 옮겨도 사용할 수 있습니다. 기록된 절대 출력 경로는 새 디렉터리
아래에서 해석됩니다. 입력은 심볼릭 링크의 대상을 포함하여 모두 이 디렉터리 안에 있어야 합니다. 레거시 형식인
아티팩트별 Amcache, SRUM, Jump Lists 디렉터리도 지원하며, 범주 디렉터리에는 명시적인 `OutputFiles`가 필요합니다.

출력 디렉터리 기준 상대 경로와 평탄화된 다중 테이블 내보내기를 사용하는 현재 매니페스트를 지원합니다. 이 명령은
새로 추가된 브라우저, WebCache, Outlook, UAL 테이블을 포함하여 자동 파싱이 예약하는 모든 아티팩트를 인식합니다.

매니페스트가 VHDX 또는 E01 이미지를 식별하는 경우, 소스 참조에는 이미지와 이미지 내부 경로가 들어가고 이미지
이름은 이벤트 컨텍스트에 유지됩니다. 파싱된 결과를 읽을 때 임시 스테이징 작업 공간은 필요하지 않습니다.

원시 소스는 레코드나 모호하지 않은 매니페스트 명령에서 가져옵니다. `-d`를 사용하면 원시 소스 참조는 증거 디렉터리 기준 상대 경로가 되고, `Details.ParsedFile`은 파싱된 디렉터리 기준 상대 경로가 됩니다. SRUM CSV 테이블은 호스트에서 수집된 SRUDB.dat가 하나뿐이어서 고유하게 식별할 수 있을 때만 그 데이터베이스에 연결됩니다. 그렇지 않으면 `SourceFile`은 파싱된 파일을 가리키고 `Details.RawSourceAvailable`은 `false`가 됩니다.

단독 입력은 파일 이름으로 참조됩니다. 파일 이름이 같은 입력은 서로 다른 `./Inputs/<ID>/<filename>` 참조를
사용합니다. 알려진 증거 루트 밖에 있는 원시 소스의 절대 경로에는 `./Sources/<ID>/<filename>` 식별자를 사용합니다.
이러한 불투명한 참조는 분석가의 절대 디렉터리 이름을 내보내지 않으면서도 소스를 서로 구분합니다. 원래 소스를
확인하려면 `ParsedFile`과 `InputRecord`로 네이티브 레코드를 참조하십시오. Windows 실행 파일 경로처럼 증거에 기록된
경로는 변경되지 않습니다.

현재 Juntei 입력은 `Comp`, `Filename`, `Args`, `Attr` 같은 약식 레이블을 사용합니다. MFT CSV는 현재의 `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN`, `HasADS` 헤더도 받으며, 시퀀스 번호에 따른 세대 구분과 DOS/ADS 구분을 그대로 유지합니다. 이전에 내보낸 레이블도 계속 받으며, `SourceField`에는 실제 입력의 철자가 그대로 남습니다. Hayabusa 입력은 자체 `Computer` 필드를 유지합니다. 이벤트 타임스탬프가 없는 부트 섹터 및 보안 설명자 메타데이터는 원래 파싱 결과에 남으며, 타임라인 이벤트를 만들지 않습니다.

## 공통 이벤트 필드 { #common-event-fields }

| 필드 | 의미 |
|---|---|
| `Timestamp` | UTC RFC 3339 형식이며, 일관된 정렬을 위해 소수부를 9자리로 기록합니다. 자릿수를 채운다고 정밀도가 높아지지는 않습니다. |
| `Comp` | 입력 레코드와 연관된 컴퓨터입니다. |
| `Artifact` | `mft`, `prefetch`, `srum`, `hayabusa` 같은 고정된 아티팩트 식별자입니다. |
| `TimestampType` | `MFT SI Data modified`처럼 타임스탬프가 무엇을 의미하는지 나타내는 설명입니다. |
| `User` | 어댑터에 해당 정보가 있으면 기록된 계정 또는 SID입니다. 비어 있을 수 있습니다. |
| `Path` | 영향을 받은 파일, 레지스트리 키 또는 그 밖의 아티팩트별 개체입니다. |
| `Message` | 타임라인 뷰어에 표시할 짧은 설명입니다. 네이티브 프로필은 이 값이 `TimestampType: Path`를 반복할 뿐이면 비워 두고, Timesketch 프로필은 항상 채웁니다. |
| `SourceFile` | 증거 디렉터리 기준 상대 경로로 나타낸 원시 소스 참조이며, 루트를 알 수 없으면 상대 소스 식별자입니다. 둘 다 아니면 위에서 설명한 대로 파싱된 파일을 대신 가리킵니다. |
| `SourceField` | 타임스탬프를 가져온 정확한 파싱 필드 또는 중첩 위치입니다. |
| `RecordID` | 아티팩트별 레코드 식별자입니다. 반드시 EVTX의 Record ID인 것은 아닙니다. |
| `Details` | 원래 타임스탬프, 정밀도, 시간 기준, 시간 역할, 파싱된 파일, 입력 레코드/위치, 그리고 가능한 경우 복구/규칙 메타데이터를 담은 구조화된 컨텍스트입니다. 기본값 그대로인 값은 아래에 나열한 대로 생략됩니다. |

CSV에서 `Details`는 따옴표로 묶인 JSON 셀이고, JSONL에서는 개체입니다. Timesketch 프로필은 나머지 출처 필드를
그대로 두고 `Timestamp`, `TimestampType`, `Message`를 각각 `datetime`, `timestamp_desc`, `message`로 바꿉니다.
이 세 필드가 [Timesketch 가져오기의 필수 필드 세 가지](https://timesketch.org/guides/user/import-from-json-csv/)입니다.

`Details`에는 전체 바이너리 데이터나 네이티브 레코드의 모든 필드가 아니라, 선별한 컨텍스트만 의도적으로 담습니다.
긴 문자열, 배열, 개체는 크기를 제한하고 `ProjectionOmitted`로 표시합니다. 네이티브 레코드 전체를 확인하려면
`Details.ParsedFile`, `InputRecord`, 그리고 있는 경우 `Location`을 찾아보십시오. CSV의 레코드 번호는 따옴표로 묶인
셀 안의 물리적 줄이 아니라 머리글 다음의 CSV 레코드를 셉니다. JSONL에서는 줄 번호이고, JSON에서는 최상위 문서
번호와 중첩 위치입니다.

`-j` 통합 출력과 `super-timeline -d`는 한 수집 내 같은 볼륨과 경로의 동일한 레코드를 묶습니다. 현재 레코드를 우선하고 없으면 가장 최근 과거 복사본을
남깁니다. `AlsoInShadowCopies`는 다른 원본 ID를, 개별 표의 `DuplicateOf`는 남긴 원본을 가리킵니다. 개별 표에 `-f`를 사용하면 모든 행을 볼 수
있습니다. `--include-collection-times`는 동일한 바로 가기와 점프 목록도 파일 자체의 시각을 원본별로 보존합니다.

### `Details`에서 생략되는 값 { #values-left-out-of-details }

타임라인을 작게 유지하기 위해 `Details`는 기본값 그대로이거나 다른 열과 중복되는 값을 생략합니다. 키가 없으면
다음을 의미합니다.

| 키 | 없을 때의 의미 |
|---|---|
| `Location` | 비어 있습니다. |
| `RawSourceAvailable` | `true`입니다. |
| `TimeBasis` | `Explicit UTC offset`입니다. 원래 값에 UTC 오프셋이나 `Z`가 있었다는 뜻입니다. |
| `Image` | `SourceFile`의 시작 부분에서 `!/` 앞에 적힌 이미지입니다. |
| `OriginalTimestamp` | `Timestamp`의 소수부를 `TimePrecision`이 나타내는 자릿수만큼 쓰고 끝에 `Z`를 붙인 값입니다. |
| MFT `EntryNum`, `SN` | `RecordID`(`MFT:<entry>:<sequence>`)에 들어 있는 엔트리 번호와 시퀀스 번호입니다. |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`입니다. |
| MFT `InUse` | `True`입니다. |
| MFT `SI-Flags` | `None`입니다. |

이러한 MFT 기본값은 항상 해당 열이 있는 Juntei의 MFT CSV에 적용됩니다. 네이티브 MFT JSON 레코드에는 이러한 필드가
없으므로, 그 이벤트에는 이 값들이 나열되지 않습니다.

`TimePrecision`은 마지막으로 기록된 자릿수의 단위를 나타냅니다. `1s`, `100ms`, `10ms`, `1ms`, `100us`,
`10us`, `1us`, `100ns`, `10ns`, `1ns` 중 하나이며, 날짜인 경우 `day`입니다. 이 값은 기록된 값을 설명하며, 그 값을
기록한 시계의 해상도를 나타내지 않습니다.

## 타임스탬프의 의미 { #what-the-times-mean }

타임스탬프는 기록된 개체에 관한 증거입니다. 그것만으로 실행이나 공격이 증명되지는 않습니다. 어댑터는 다음과 같은
구분을 의도적으로 유지합니다.

| 아티팩트 | 타임라인에서의 해석 |
|---|---|
| MFT | SI와 FN의 수정, 액세스, 메타데이터 변경, 생성 시간을 각각 따로 다루며, FN 속성은 이름별로 구분되어 유지됩니다. `--sort`를 사용하면 파일 이름 행마다 반복되는 SI 필드가 통합됩니다. ADS 행이 기본 파일과 공유하는 시간은 두 모드 모두에서 제외됩니다. FILE 레코드 슬랙에서 복구한 이름은 복구된 FN 이벤트로 따로 유지됩니다. 같은 디렉터리에 있는 긴 이름과 FN 시간이 모두 일치하는 8.3 짧은 이름은 별도의 이벤트로 기록되지 않고, 긴 이름의 이벤트에 `Details.ShortName`으로 기록됩니다. 시간이 하나라도 다른 짧은 이름은 자체 이벤트를 유지하며, 디렉터리에 짧은 이름이 있는 해당 엔트리의 하드 링크가 여러 개 있으면 각 짧은 이름도 자체 이벤트를 유지합니다. |
| I30 | 저장된 FN/인덱스 메타데이터이며, 가능한 경우 슬랙/복구 컨텍스트를 함께 담습니다. 이는 디렉터리 인덱스가 기록된 시각이 아닙니다. |
| USN 저널 | 저널 레코드의 타임스탬프와 업데이트 이유입니다. 레코드 하나가 여러 변경을 설명할 수 있으며, 그 변경이 정확히 언제 시작되었는지를 반드시 기록하지는 않습니다. |
| LogFile | redo/undo에 저장된 타임스탬프 스냅샷과 파일 이름 메타데이터입니다. redo와 undo는 별도로 유지됩니다. LSN과 파일 오프셋은 식별자이므로 날짜로 변환하지 않습니다. |
| Prefetch | 기록된 실행 시간입니다. `--sort`를 사용하면 일치하는 Prefetch 타임라인 내보내기의 항목과 통합됩니다. 참조된 볼륨의 생성 메타데이터에는 별도의 레이블이 붙습니다. |
| 브라우저 SQLite 데이터베이스 | 기록된 방문, 복구된 페이지의 마지막 방문 메타데이터, 다운로드 시작/종료, 쿠키 생성/액세스/만료, 양식 기록의 최초/마지막 사용 또는 삭제 기록(tombstone)입니다. 다운로드 종료만으로는 성공이나 실행이 증명되지 않으며, 쿠키 만료는 설정된 기한일 뿐입니다. 복구 상태, 신뢰도, 출처는 컨텍스트에 유지됩니다. |
| Internet Explorer / 레거시 Edge WebCache | 저장된 항목의 액세스, 생성/수정, 만료, 동기화, 다운로드 시작, 쿠키 메타데이터, 컨테이너 액세스/정리입니다. 캐시 관리 기록이 곧 사용자가 페이지를 열었다는 증거가 되지는 않습니다. |
| Outlook PST, OST, MSG, OFT | 메시지 제출/배달, 폴더·항목·첨부 파일의 생성/수정, 일정 시작/종료/미리 알림, 작업 시작/기한/완료/미리 알림, 그리고 시간 유형으로 명시적으로 선언된 속성입니다. 예정된 시각은 모임이 실제로 열렸거나, 미리 알림이 표시되었거나, 프로그램이 실행되었다는 증거가 아닙니다. 저장된 배달 시각은 메시지를 읽었다는 증거가 아닙니다. |
| 사용자 액세스 로깅(UAL) | 최초/마지막 액세스 메타데이터, 데이터베이스 삽입/생성, 최초/마지막 확인 시간, 저장된 운영 체제 부팅 시간입니다. 역할, 계정, 소스 주소, 일별 카운터는 컨텍스트로 유지됩니다. 일별 날짜/횟수를 자정에 일어난 로그온으로 지어내지 않습니다. 시간 정보가 없는 ID 및 DNS 행은 원래 파싱 결과에 남습니다. |
| 그룹 정책 분석 | GPO 및 WMI 필터의 생성과 변경, 그리고 복제 메타데이터에서 가져온 각 GPO·링크·WMI 필터 특성의 마지막 변경(그 버전 및 도메인 컨트롤러 포함)입니다. 기본 설정 편집과 그룹 정책 처리는 그룹 정책 파일 및 레지스트리의 그룹 정책 상태에서 나오는 이벤트입니다. 변경 시간은 누가 변경했는지 알려 주지 않습니다. SYSVOL 파일의 시간은 `$MFT`에 맡깁니다. |
| [그룹 정책](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | 타임라인은 기본 설정 편집 시각(UTC), 키의 마지막 쓰기 시각, 처리 시작 및 종료 시각을 구분합니다. 새로 고침 시각 문자열은 시차가 불분명하여 시각이 없는 스크립트 등록 정보와 함께 타임라인에서 제외됩니다. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | 개체 생성과 삭제, 암호 변경, 계정 만료, 그룹 구성원 변경 및 마지막 로그온 시각(이 도메인 컨트롤러의 기록과 복제된 기록). 복제된 마지막 로그온 시각은 최대 14일 늦을 수 있습니다. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | 인증서 요청 제출, 처리 결과 확정 및 인증서 해지 시각과 CRL의 최초 게시 시도 및 시각이 다른 마지막 게시 시도. 인증서 유효 기간만으로는 실제 사용 시각을 알 수 없습니다. |
| [BITS](../artifacts/bits.md#timeline-behavior) | 작업 생성, 마지막 수정 및 전송 완료 시각. 원본 파일 시각은 세부 정보에 남습니다. |
| Amcache | 인벤토리 키의 마지막 쓰기 시간, 상위 볼륨 키 컨텍스트, 기록된 설치 날짜, PE 링크 메타데이터입니다. 인벤토리에 있다는 사실이나 LinkDate만으로는 실행이 증명되지 않습니다. |
| ShimCache | 저장된 파일 수정 시간, 캐시 업데이트 메타데이터, 캐시 키의 마지막 쓰기 시간입니다. 이 중 어느 것도 그 자체로 실행 시각은 아닙니다. |
| SRUM | 공급자 타임스탬프/버킷, 연결 시작, 명시적인 시작/종료 구간 필드, 애플리케이션 식별자 메타데이터입니다. 바이트 수, 지속 시간 등의 카운터는 날짜가 아닙니다. |
| LNK | 대상의 MAC 타임스탬프, 추적 식별자 생성 시간, 셸 항목 시간입니다. 이는 저장된 대상 메타데이터를 나타내며, 바로 가기가 열린 시각을 반드시 의미하지는 않습니다. |
| Jump Lists | 항목의 마지막 사용 메타데이터, 추적 식별자 생성 시간, 포함된 LNK의 대상 시간입니다. 기본적으로 수집 측 컨테이너 파일의 시간은 생략합니다. |
| 메모장 탭 | 각 탭에 보관된 파일 시간으로, `Notepad tab stored file modification` 레이블과 파일 경로가 붙습니다. 메모장이 파일을 읽거나 저장했을 때의 파일 마지막 쓰기 시간이며, 탭에 저장되지 않은 변경 사항이 있는 동안 메모장이 보관합니다. 텍스트를 입력한 시간이 아니며, 탭 파일 자체의 시간은 `$MFT`에서 얻습니다. |
| RDP 비트맵 캐시 | 이벤트 없음: 캐시된 타일에는 시간이 없습니다. 해당 레코드는 파싱된 입력에 그대로 남습니다. |
| Windows 알림 | 각 알림이 도착한 시간과 만료되도록 설정된 시간, 앱의 처리기가 생성된 시간(앱이 알림을 받도록 등록한 시간)과 마지막으로 변경된 시간, 푸시 채널이 열린 시간과 만료되는 시간입니다. 도착은 Windows가 알림을 받았다는 뜻일 뿐, 사용자가 그 알림을 보았다는 뜻은 아닙니다. 만료 시간은 예정된 기한입니다. |
| Windows 타임라인 | 활동의 시작과 종료, 서비스와 기록한 장치가 마지막으로 변경한 시간, 클라우드가 생성한 시간, 예정된 만료 시간, 업로드 대기 중인 작업의 생성 및 만료 시간이며, 각각 의미를 나타내는 레이블이 붙습니다. 동기화된 활동은 계정의 다른 장치에서 왔을 수 있으므로 그것만으로는 이 컴퓨터에서 무언가가 실행되었음을 보여 주지 않습니다. 만료 시간은 예정된 기한입니다. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | 각 사용의 시작과 종료(`Capability use started (webcam)`, `Capability use stopped (webcam)`)이며, 프로그램 경로 또는 패키지 패밀리 이름을 경로로 사용합니다. 프롬프트, ID, 설정 행은 파싱된 입력에 그대로 남습니다. 사용 기록은 프로그램이 무엇을 녹음하거나 녹화했는지 보여 주지 않습니다. |
| [진단 데이터](../artifacts/event-transcript.md#timeline-behavior) | 각 이벤트의 시간이며, `Diagnostic data event (<event name>)` 레이블이 붙고 로깅 바이너리를 경로로 사용합니다. 페이로드는 파싱된 입력에 그대로 남습니다. 이 시간은 원격 분석 클라이언트의 시계이며, 시스템 시계와 다를 수 있습니다. |
| .NET CLR 사용 로그 | 이벤트 없음: 로그에는 시간이 없습니다. 각 로그 파일의 `$MFT` 및 USN 저널 레코드를 사용하십시오. 해당 레코드는 파싱된 입력에 그대로 남습니다. |
| PowerShell 기록 | 이벤트 없음: 기록의 줄에는 시간이 없으며, `FileLastWriteTime`은 명령이 아니라 파일의 시간입니다. 해당 레코드는 파싱된 입력에 그대로 남습니다. |
| 휴지통 | 각 항목이 휴지통으로 옮겨진 시각과 함께 휴지통의 사용자, 원래 경로, 삭제된 콘텐츠의 수집 여부를 담습니다. 휴지통을 비운 시각이 아니며, 항목 자체의 파일 시간도 아닙니다. |
| 원격 액세스 도구 로그 | 도구와 이벤트로 레이블을 붙인 각 이벤트의 시간(`AnyDesk session request`, `TeamViewer connection`)과 연결의 종료를 담습니다. 오프셋 없는 로컬 시간에는 `--assume-offset`이 필요합니다. Splashtop의 `SPLog.txt`는 연도를, ScreenConnect의 `user.config`는 시간을 기록하지 않으므로 그 레코드는 시간이 없는 상태로 남습니다. |
| Windows Search 색인 | 인덱서가 각 항목에서 복사한 생성, 수정, 액세스 시간, 항목을 색인한 시간, Internet Explorer 방문 기록 항목의 방문 시간, 활동의 시작과 종료를 담습니다. 수집기의 수정 시간은 속성 저장소에 수정 시간이 없는 항목에 대해서만 사용됩니다. ESE 색인과 SQLite 색인 모두 마찬가지입니다. 색인 시간은 인덱서가 항목을 읽은 시간이지 사용자가 연 시간이 아닙니다. |
| [썸네일 캐시](../artifacts/thumbcache.md#timeline-behavior) | 시간이 있는 것은 Windows Vista의 인덱스뿐이며, 원본 파일의 마지막 수정 시간을 썸네일을 보관한 캐시마다 한 번씩 담습니다. 썸네일이 만들어지거나 표시된 시간이 아닙니다. Windows 7 이후의 캐시로는 이벤트를 만들지 않습니다. |
| Defender 탐지 기록 | 각 리소스 레코드에 있는 최초 탐지, 마지막 상태 변경 및 치료 시간입니다. 추적 시작 시간은 FILETIME으로 읽은 정수이며, `--include-interpreted-times`를 지정한 경우에만 사용됩니다. |
| Defender 격리 데이터 | 항목 타임스탬프와 저장된 리소스의 생성/액세스/쓰기 시간입니다. 추출 시간은 엔드포인트 활동의 증거가 아닙니다. |
| BAM, UserAssist, FeatureUsage | 기록된 활동 필드가 있으면 사용하며, 키의 마지막 쓰기 컨텍스트는 별도로 구분합니다. 시간이 없는 카운터로는 이벤트를 만들지 않습니다. |
| RecentDocs, MRU, Open/Save MRU, ShellBags, Office | 기록된 사용/신뢰/셸 항목 시간과 키 컨텍스트입니다. 목록 키의 시간은 목록에 있는 각 항목의 개별 마지막 사용 시간이 아닙니다. |
| SAM 및 LSA 비밀 정보 | 기록된 계정 로그온/암호/만료 메타데이터 또는 비밀 정보 설정 메타데이터와 관련 키 시간입니다. 인증 이벤트 로그를 대체하지 않습니다. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | 자격 증명 관리자 자격 증명의 마지막 쓰기 시간(시간이 암호화되어 있으므로 연 경우에만), 볼트 자격 증명의 마지막 쓰기 시간, 우선 마스터 키의 만료 시점이며, 대상 또는 파일을 경로로 사용합니다. `--reveal`로 만든 출력에서도 비밀 정보를 담은 이벤트는 없습니다. 마스터 키와 CREDHIST 항목에는 자체 시간이 기록되어 있지 않습니다. |
| [WMI 리포지토리](../artifacts/wmi-repository.md#timeline-behavior) | 타임라인에 넣지 않습니다. 리포지토리 헤더 시각은 WMI 서비스가 리포지토리를 연 시각이며 개체를 만들거나 변경한 시각이 아닙니다. 행은 시각 없는 레코드로 집계합니다. |
| 서비스, TaskCache, 레지스트리 자동 실행, BCD | 키/구성 메타데이터와 명시적으로 기록된 작업 시간입니다. 서비스 키의 쓰기만으로는 서비스 실행이 증명되지 않습니다. |
| 네트워크 및 USB | 네트워크 프로필/임대 필드와 장치 설치/연결/제거 필드이며, 레지스트리 키 컨텍스트를 함께 담습니다. 네이티브 USB 출력의 사용자 MountPoints2 시간은 해당 사용자 하이브를 소스로 유지합니다. |
| 시스템 정보, 설치된 프로그램, AppCompat, 애플리케이션 기록 | 명시적인 설치, 종료, 인벤토리/활동 필드와 키 메타데이터 필드입니다. 네이티브 시스템 정보 출력의 프로필/버전 배열은 중첩된 시간을 유지합니다. |
| 감사 정책, 보안 설정, MuiCache, 일반 레지스트리 | 제공된 경우 키의 마지막 쓰기 시간입니다. 시간 정보가 없는 값/카운터는 네이티브 입력에서 계속 확인할 수 있습니다. |
| Persistence Hunter | 근거가 되는 키의 마지막 쓰기 시간과 상관된 변경 시간입니다. 탐지 결과 자체는 타임스탬프가 있는 설치 기록도, 침해 판정도 아닙니다. |
| Windows 방화벽 로그 | 각 줄의 시간입니다. 방화벽이 한 일(`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) 또는 `INFO-EVENTS-LOST` 줄의 경우 `Windows Firewall could not log every event`를 레이블로 붙이고, 프로토콜, 주소, 포트를 경로로 사용합니다. 시간은 오프셋 없는 로컬 시간이므로 `--assume-offset`이 필요합니다. 허용된 연결이 세션의 성공을 보여 주지는 않습니다. |
| IIS | Sigma 규칙과 일치한 각 요청의 기록 시간이며, 규칙 제목이 타임스탬프 유형이 됩니다. `--include-iis-requests`를 지정하면 경보와 함께 `IIS-Requests`의 모든 행이 추가됩니다. 탐색이나 실패한 시도도 일치할 수 있으므로 HTTP 상태를 확인하십시오. |
| Apache, Nginx 및 Tomcat 액세스 로그 | `WebAccessLogs-SigmaAlerts`도 같습니다. 일치한 각 요청을 요청 시간에 추가하며, 이 시간은 기록된 오프셋을 사용해 UTC로 변환됩니다. `--include-web-requests`를 지정하면 `WebAccessLogs-Requests`의 모든 행이 추가됩니다. 액세스 로그 행이 아닌 행은 시간이 없으므로 제외됩니다. |
| Hayabusa | 규칙, 수준, 채널, 이벤트 ID, 가능한 세부 컨텍스트를 포함한 이벤트/경보 타임스탬프입니다. 여러 규칙과 서로 다른 상관 규칙 행은 각각 별도로 유지됩니다. |

기본 내보내기는 반복되는 메타데이터를 포함하여 모든 타임스탬프 투영을 유지합니다. 단, 위에서 설명한 대로 긴 이름의
시간과 같은 8.3 짧은 이름의 FN 시간은 한 번만 기록됩니다. 전역 정렬이나 중복 통합은 수행하지 않습니다. `--sort`를
사용하면 중복된 투영이 통합되므로, 같은 입력을 정렬하지 않고 내보낼 때보다 행 수가 적을 수 있습니다. 값은 같지만 의미나 증거 소스가 다른 타임스탬프는 두 모드 모두에서 유지됩니다. 중복을 판별하는 식별
기준에는 컴퓨터, 소스, 아티팩트, 레코드, 시간의 의미, 복구 상태가 포함됩니다. 통합된 행에는 `DuplicateCount`와
개수가 제한된 대체 경로/소스 필드가 기록됩니다. 경로와 타임스탬프가 비슷해 보인다는 이유만으로 서로 다른 소스를
병합하는 일은 없습니다. 원시 소스를 확인할 수 없으면 서로 다른 수집본이 하나로 합쳐지지 않도록 입력 레코드의 식별
정보를 유지합니다.

`--merge-times`는 한 레코드에서 시각이 같은 이벤트들이 의미와 소스 필드 외에는 다른 점이 없을 때 이를 한 행으로
기록합니다. 이때 `TimestampType`과 `SourceField`에는 병합된 모든 값이 투영 순서대로 ` | `로 구분되어 나열됩니다.
예를 들면 `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`와 같습니다. 한 가지 의미로 필터링하려면
이 목록 안에서 해당 의미를 찾아야 합니다. 경로, 소스 또는 `Details`가 다른 이벤트는 각자의 행에 남습니다.

### 정밀도, 로컬 시간과 가정 { #precision-local-times-and-assumptions }

UTC로 알려진 필드와 명시적인 오프셋이 있는 타임스탬프는 UTC로 정규화됩니다. 100 ns 단위의 FILETIME을 포함하여
원래 값과 기록된 정밀도는 유지됩니다. 소스 파서나 다운스트림 뷰어가 이미 시간을 반올림했을 수 있으며, 이 명령은
손실된 정밀도를 복원할 수 없습니다.

일부 셸 항목/FAT 필드는 업스트림 파서가 `Z`를 붙여 직렬화하더라도 로컬 시간을 의미합니다. 타임라인은 파싱된 값과
필드의 출처를 보존하지만, 누락된 엔드포인트의 표준 시간대를 복구하거나 업스트림 변환을 검증할 수는 없습니다.
이러한 시간을 정밀한 호스트 간 상관 분석에 사용하기 전에 원시 아티팩트와 엔드포인트 설정을 확인하십시오.

아티팩트가 시간대를 정의하지 않는, 오프셋 없는(naive) 타임스탬프는 임의로 UTC로 처리되지 않고 해결되지 않은 것으로 집계됩니다. 증거로 뒷받침된다면 부호(+/-)가 있는 고정 오프셋을 지정하십시오.

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

날짜만 있는 값에도 이 옵션이 필요합니다. 이러한 값의 기준 시각인 자정은 **일 단위 정밀도**의 가정으로 레이블이
붙으며, 실제로 관찰된 자정의 이벤트가 아닙니다. 표준 시간대 이름과 일광 절약 시간 규칙은 받지 않습니다. 누락된
값, 0, 유효하지 않은 값, 범위를 벗어난 값으로 에포크 시각의 합성 이벤트를 만들지 않습니다. 명시적으로 기록된
유효한 1970년 날짜는 유지됩니다.

다음 네 가지 선택적 범주는 기본적으로 제외됩니다.

- `--include-collection-times`: 수집/분석용 파일 시스템에 있는 LNK/Jump List 소스 파일의 메타데이터입니다. 이
  이벤트에는 `collection_filesystem` 레이블이 붙어 엔드포인트 활동과 구분됩니다.
- `--include-interpreted-times`: 레지스트리 리더가 FILETIME으로 해석해 표시한 일반 레지스트리 QWORD 값입니다.
  이러한 값 중 상당수는 실제로는 카운터이므로 `interpreted_value` 레이블이 붙습니다.
- `--include-iis-requests`: 경보를 생성한 요청을 포함하여 모든 IIS 요청을 추가합니다. `IIS HTTP request` 레이블이 붙습니다. 요청이 많은 웹 서버에서는 수백만 건이 될 수 있습니다.
- `--include-web-requests`: 경보를 생성한 요청을 포함하여 모든 Apache, Nginx 및 Tomcat 요청을 추가합니다.
  `Apache HTTP request`, `Nginx HTTP request` 또는 `Tomcat HTTP request` 레이블이 붙으며, 서버를 알 수 없으면
  `Web server HTTP request` 레이블이 붙습니다.

## 출력 및 건너뛴 레코드 { #output-and-skipped-records }

이 명령은 `-o`로 선택한 **타임라인**만 `-t`로 선택한 형식(기본값 `csv`, 또는 `jsonl`)으로 씁니다. 시간 정보 없는 레코드용, 진단용, 요약용 동반 파일이나 레코드별 진단 스풀은 생성되지 않습니다. 이전 실행의 기존 동반 파일은 그대로 유지됩니다.

기본 출력은 간결한 형식이며 gzip으로 압축합니다. `-o SuperTimeline.csv`는 `SuperTimeline.csv.gz`를 만듭니다. 압축하지 않으려면 `.gz`가 없는 파일명에 `--no-compression`을 지정합니다. `--full`은 원래 메시지와 세부 정보, MFT 짧은 이름의 개별 행을 보존합니다. 두 옵션은 독립적입니다.

간결한 출력은 짧은 이름과 긴 이름의 대응이 양방향 모두 유일하고 날짜 필터를 적용하기 전의 FN 타임스탬프가 일치할 때만 MFT 짧은 이름을 긴 이름에 병합합니다. 대응이 모호한 이름은 별도 행으로 유지합니다.

병합된 이름에는 긴 이름 행의 파싱된 파일, 입력 레코드, 위치, 소스 필드가 사용됩니다. 짧은 이름의 참조가 이와 다르면 `Details`의 `ShortNameInputRecord`, `ShortNameLocation`, `ShortNameSourceField`를 읽어 짧은 이름을 찾으십시오. Timesketch 프로필은 두 모드 모두에서 필수 메시지를 유지합니다.

터미널 요약은 타임라인 이벤트 및 시간 정보 없는 레코드의 수를 보고합니다. 0이 아닌 유효하지 않은 타임스탬프와 확인되지 않은 시간대 수는 별도로 표시됩니다. `--sort`를 사용하면 통합된 중복 항목 수도 보고됩니다. 긴 이름에 함께 기록된 짧은 이름 시간의 수와, `--merge-times`를 사용한 경우 다른 이벤트의 행에 병합된 이벤트 수도 보고됩니다. 타임라인 이벤트를 만들지 않는 레코드와 전체 아티팩트 컨텍스트를 위해 원래 파싱 결과를 보관하십시오.

근거 있는 시간대 가정을 기다리는 유효한 날짜는 유효하지 않은 타임스탬프가 아니라 해결되지 않은 시간대로 집계됩니다. 타임스탬프를 지어내지 않으며, 사용할 수 있는 매핑된 시간이 없는 레코드를 합성 에포크 이벤트로 타임라인에 넣지 않습니다.

요청한 범위 밖의 유효한 시간이 있는 레코드는 시간 정보 없음이 아니라 필터링된 것으로 집계됩니다. 내보내기에 성공했다는 것은 선택한 파싱된 입력이 정상적으로 처리되었다는 뜻일 뿐, 모든 아티팩트가 수집되었거나 모든 필드에 타임스탬프가 있거나 모든 공격을 탐지할 수 있다는 뜻은 아닙니다.

CSV 내보내기는 중첩된 메타데이터를 평탄화할 수 있습니다. 시스템 정보 프로필, USB 사용자 마운트 지점, 셸 항목 및
그 밖의 구조화된 컨텍스트는 네이티브 JSON/JSONL 쪽이 더 풍부할 수 있습니다. 이러한 필드가 중요하면 네이티브 입력을
사용하십시오. CSV 내보내기에서 생략된 데이터는 타임라인에서 재구성할 수 없습니다. 지원되지 않는 아티팩트 ID나
잘못된 형식의 입력 파일은 일부 결과만 담은 채 성공으로 처리되지 않고 오류가 됩니다.

## 성능과 출력 안전성 { #performance-and-output-safety }

입력은 스트리밍 방식으로 병렬 처리됩니다. 기본적으로 각 작업자는 서식이 적용된 이벤트 조각을 기록하며, 이 조각들은
정렬하거나 이벤트 구조를 다시 읽지 않고 입력 파일 순서대로 이어 붙여집니다. 여러 파일을 처리해도 CSV의 머리글은
하나뿐입니다. 출력 순서는 작업자 수가 달라도 동일하지만, 시간순을 의미하지는 않습니다.

`Input files`는 선택한 파싱된 입력과 Hayabusa 타임라인을 합한 크기를 보여 줍니다. `Results saved`는 저장된 타임라인 파일의 크기를 보여 줍니다. 둘 다 `auto-parse`와 같은, 사람이 읽기 쉬운 `KiB`/`MiB`/`GiB` 단위를 사용합니다.

`--sort`를 사용하면 버퍼 내용을 비공개 임시 디렉터리에 임시로 기록(spill)한 뒤, 제한된 병합 패스를 거쳐
시간순 출력을 만듭니다. 정렬에는 1970년 이전 날짜를 포함하여 정수 초와 나노초 전체를 사용합니다. 시각이 같은 이벤트의
순서는 작업자 수와 정렬 예산이 달라도 동일합니다. 진행률 표시줄은 반복되는 패스를 포함하여 중간 병합과 최종
병합에서 처리되는 이벤트마다 진행됩니다. 터미널에서는 표시되고, 출력이 리디렉션되면 숨겨집니다.

`--memory-limit` 옵션은 `--sort`와 함께 사용할 때만 적용되며, 프로세스 RSS 상한이 아니라 전체 **정렬 버퍼 예산**을
의미합니다. 입력 레코드, JSON 개체/문자열 오버헤드, CSV 버퍼, 병합 레코드에는 추가 메모리가 필요합니다. 예산이
작으면 작업자 수가 줄어듭니다. `--max-record-size`는 파싱된 입력 레코드 하나의 크기를 제한합니다(기본값 16 MiB).
들여쓰기된(pretty) JSON 배열/보고서는 최상위 입력 문서 하나로 계산됩니다. 그보다 큰 문서는 제한을 높여야 할 수
있으며, 가능하면 JSONL을 사용하는 편이 좋습니다. CSV 파서의 미리 읽기도 이 제한에 포함됩니다.

임시 디스크 공간에는 최종 결과 외에도 서식이 적용된 이벤트 조각(기본값) 또는 확장된 정렬 레코드와 병합
패스(`--sort`)를 담을 여유가 있어야 합니다. 두 모드 모두 임시 출력 스테이징과, 실패한 입력의 결과가 반영되지
않도록 하는 보호 장치를 유지합니다. 레코드 하나가 여러 이벤트를 만들 수 있으므로 타임라인은 입력보다 훨씬 커질 수
있습니다. 필요에 따라 시간 범위/아티팩트를 필터링하고, 여유 공간이 충분한 임시 볼륨을 선택하십시오.

Ctrl+C는 작업을 협조적으로 취소하고 비공개 정렬/스테이징 디렉터리를 제거한 뒤 코드 `130`으로 종료합니다. Linux와 macOS에서는 SIGTERM과 SIGHUP도 마찬가지입니다. 취소 여부는 결과 게시가 시작되기 전, 타임라인을 읽고 정규화하고 병합하고 쓰는 동안 확인합니다. 포착할 수 없는 강제 종료나 전원 차단이 일어나면 임시 파일이 남을 수 있습니다.

기존 출력이 있으면 `-C`가 필요합니다. 타임라인이 입력, 매니페스트, 참조된 로컬 증거 또는 그 보호된 증거 디렉터리를 덮어쓰는 것은 허용되지 않습니다. 입력 오류나 정렬 실패가 발생해도 기존 타임라인은 그대로 남습니다. 완성된 타임라인은 대상 옆에 스테이징된 뒤 대상을 원자적으로 대체합니다. 이전의 완전한 내보내기를 남겨 두어야 한다면 실행할 때마다 새 출력 파일 이름을 사용하십시오.

## 새로운 다중 테이블 파서 { #newer-multi-table-parsers }

네이티브 JSON/JSONL에는 각 테이블 이름이 들어 있습니다. 단독 CSV의 경우 브라우저, WebCache, Outlook 어댑터가 열 스키마로 테이블을 식별하므로, CSV 이름을 바꾸거나 자동 파싱이 붙이는 소스 접미사를 사용해도 타임스탬프 해석은 달라지지 않습니다. UAL은 명시적으로 알려진 타임스탬프 필드를 유지하며, 액세스 카운터나 날짜처럼 보이는 관련 없는 텍스트를 날짜로 추측하지 않습니다.

Outlook 속성 행은 선언된 유형이 시간 또는 다중 시간 유형일 때만 이벤트로 투영됩니다. 날짜를 담은 문자열은 문자열로 남습니다. 첨부된 메시지는 항목 ID와 상위 항목 참조를 유지하며, 첨부 파일을 추출한 시각을 저장된 첨부 파일 타임스탬프 대신 사용하지 않습니다. 시간 정보가 없는 파일, 받는 사람, 연락처, 속성 행은 네이티브 출력에 남으며, 터미널 요약은 이를 시간 정보 없는 레코드로 집계합니다.

이러한 파서에도 같은 CSV 및 JSONL 출력 스키마가 적용됩니다. 새 아티팩트를 추가해도 CSV 열이 수백 개씩 늘어나지 않습니다. 아티팩트별 컨텍스트는 `Details`에 담깁니다.

## 자세한 내용 { #further-details }

- [Timesketch CSV/JSONL 가져오기](https://timesketch.org/guides/user/import-from-json-csv/)
- [Plaso 타임스탬프 확장과 레거시 CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Plaso 출력과 서식](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [증거와 해석](../overview/evidence-model.md)
- [출력 형식](../getting-started/output-formats.md)
