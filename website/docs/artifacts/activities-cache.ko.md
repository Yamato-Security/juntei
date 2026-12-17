# Windows 타임라인(ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## 데이터베이스에 기록되는 내용 { #what-the-database-records }

Windows 10 버전 1803에서 추가된 타임라인은 작업 보기에서 열린 창 아래에 표시되던 활동 기록입니다. Connected Devices Platform 사용자 서비스(`CDPUserSvc`)는 '활동'을 SQLite 데이터베이스인 `ActivitiesCache.db`에 기록하며, 이 데이터베이스는 컴퓨터에 로그인하는 계정마다 하나씩 있습니다.

- 연 애플리케이션, 파일 또는 웹 페이지(`ActivityType` 5, `Open`). 애플리케이션이 보고하는 경우 문서의 경로와 콘텐츠 URI도 기록됩니다.
- 전면에서 사용 중인 애플리케이션(`ActivityType` 6, `AppInUse`). 사용의 시작과 종료, 그리고 사용자가 그 애플리케이션에서 실제로 활동한 초 수가 기록됩니다.
- 복사 또는 붙여넣기(`ActivityType` 16, `CopyPaste`). 클라우드 클립보드를 사용하는 경우 복사된 텍스트 자체(`ActivityType` 10, `Clipboard`)도 기록됩니다.
- Windows가 이곳에 보관하는 설정(`ActivityType` 11, `Settings`). 야간 모드, 펜, 빠른 설정 등이며 이진 페이로드로 저장됩니다.

`Activity` 테이블에는 활동이 들어 있습니다. `ActivityOperation`에는 계정의 클라우드로 업로드하기 위해 대기열에 넣은 변경 사항이 들어 있으며, 대기열에 넣은 삽입, 업데이트, 삭제마다 한 행입니다. `Activity_PackageId`는 각 활동을 찾는 데 쓰이는 애플리케이션 이름을 나열합니다.

'Microsoft에 내 활동 기록 보내기'를 켜면 활동이 업로드되고, 계정의 다른 장치의 활동이 이 데이터베이스로 내려왔습니다. Microsoft는 2021년 7월에 Microsoft 계정의 새 활동 업로드를 중단했으며, 회사 또는 학교 계정은 계속 동기화되었습니다. Windows 11에는 타임라인 보기가 없으며, 2024년 1월 업데이트(KB5034204)에서 Windows 11 22H2와 23H2의 활동 기록 보내기 옵션이 제거되었습니다. Windows 11도 여전히 이 데이터베이스에 기록하지만, 레코드 수가 적고 보존 기간도 짧습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 계정의 활동 기록이 기록된 애플리케이션, 문서, 시간과 함께 그 활동을 기록했습니다. 같은 계정의 다른 장치에서 동기화된 활동도 데이터베이스에 들어 있습니다. 그 존재만으로는 데이터베이스를 가져온 컴퓨터에서 무언가가 실행되었다는 사실을 보여 주지 않습니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

계정 폴더의 이름은 계정을 나타냅니다. 로컬 계정은 `L.<name>`, 회사 또는 학교(Microsoft Entra ID) 계정은 `AAD.<identifier>`, Microsoft 계정은 식별자입니다. 하나의 프로필에 여러 개가 있을 수 있습니다.

데이터베이스는 SQLite의 미리 쓰기 로그(WAL) 모드로 운영되며, 사용자가 로그인해 있는 동안 서비스가 열어 둡니다. 최신 변경 사항은 SQLite가 데이터베이스 파일에 복사할 때까지 `ActivitiesCache.db-wal`에만 있으며, Windows 11에서는 파일 자체가 빈 페이지 하나뿐이고 모든 테이블이 `-wal` 파일에 있을 수 있습니다. 항상 데이터베이스 옆의 `-wal` 파일을 함께 수집하십시오. `-shm` 파일은 로그의 인덱스일 뿐이며 읽는 데 필요하지 않습니다. 디렉터리 입력과 `auto-parse`는 깊이와 관계없이 모든 `ActivitiesCache.db`를 그 옆의 파일과 함께 읽습니다. 데이터베이스 하나에는 `-f`를 사용하십시오.

## 분석 시 주의 사항 { #analyst-cautions }

- 동기화된 활동은 계정의 다른 장치에서 왔을 수 있습니다. `PlatformDeviceID`는 활동을 기록한 장치를 식별합니다. 한 번도 동기화하지 않은 컴퓨터에서는 모든 활동이 같은 값을 가집니다. `CreatedInCloud`에 시간이 설정되어 있으면 그 레코드가 계정의 클라우드를 거쳤다는 뜻입니다. `IsLocalOnly`가 1이면 이 장치에만 보관되고 한 번도 업로드되지 않은 활동입니다.
- `Open` 활동의 `StartTime`은 애플리케이션이 활동을 보고한 시간이며, 보통 파일이나 페이지를 연 시간입니다. `AppInUse` 활동의 `EndTime`은 전면에서 사용한 기간의 끝을 나타내며, 이 기간에는 짧은 중단이 포함될 수 있습니다(페이로드의 `MergedGap`, 샘플에서는 600초). `ActiveDurationSeconds`는 그 기간 중 사용자가 실제로 활동한 초 수이며, `EndTime`에서 `StartTime`을 뺀 값보다 짧을 수 있습니다.
- `LastModifiedTime`과 `LastModifiedOnClient`는 각각 서비스와, 활동을 기록한 장치에서 레코드가 마지막으로 변경된 시간입니다. 사용 중인 활동은 지속되는 동안 갱신되므로 이 시간들은 시작이 아니라 끝에 가깝습니다.
- `ExpirationTime`은 Windows가 레코드를 삭제하는 시간입니다. 보통 다른 시간들보다 뒤이며, 샘플에서는 연 파일과 사용 중인 애플리케이션은 활동 30일 후, 복사와 붙여넣기는 7일 후, 설정은 몇 년 후였습니다. 만료된 레코드는 삭제되므로 연 파일과 사용 중인 애플리케이션은 최근 약 30일분만 남습니다.
- 셸은 시작되어 사용된 모든 프로그램을 기록합니다. 연 파일과 페이지는 메모장, Office, 레거시 Edge처럼 이를 보고하는 애플리케이션에 대해서만 나타납니다.
- `Clipboard` 활동에는 복사된 텍스트가 들어 있으며, 여기에는 암호나 기타 민감한 데이터가 포함될 수 있습니다.
- `App`은 기록된 그대로의 애플리케이션 식별자입니다. 알려진 폴더 GUID로 시작하는 경로(`{1AC14E77-…}\notepad.exe`)는 `AppPath`에서 그 폴더의 기본 경로(`%windir%\system32\notepad.exe`)로 변환됩니다. 실제 폴더는 다를 수 있습니다.
- `ActivityStatus` 3과 대기 중인 `OperationType` 3(`Deleted`)은 아직 완료되지 않은 삭제를 기록한 것입니다.
- `-wal` 파일에는 이전 버전의 페이지가 남아 있습니다. 그곳이나 여유 공간에 남아 있는 삭제된 `Activity` 및 `ActivityOperation` 행은 `Status`가 `Deleted`인 행으로, 신뢰도 및 발견된 위치와 함께 복구됩니다. 테이블에 아직 있는 활동의 이전 버전(기간이 늘어나기 전의 사용 기간 등)은 기록되지 않습니다. GUID 열에는 바이트가 들어 있는데 SQLite는 `GUID`로 선언된 열에서 이를 예상하지 않으므로, 복구 신뢰도는 보통 `Low`입니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 데이터베이스나 그 `-wal` 또는 `-shm` 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 SQLite를 사용하지 않고 데이터베이스를 변경하지 않은 채 읽으며, `-wal` 파일의 커밋된 프레임을 SQLite와 같은 방식으로 적용합니다. `Activity` 행과 `ActivityOperation` 행마다 레코드를 하나씩 기록하고 같은 활동의 `Activity_PackageId` 행을 함께 넣은 다음, 복구된 삭제 행을 기록합니다. 테이블과 그 열은 이름으로 찾으므로 열이 더 적은 이전 Windows 10 스키마와 열이 더 많은 최신 스키마도 읽을 수 있습니다. 해석하지 않는 열의 값은 `OtherColumns`에 유지됩니다.

요약에는 데이터베이스 수(및 `-wal` 파일이 적용된 수), 계정 수, 활동 수, 대기 중인 작업 수, 복구된 삭제 행 수, 유형별 활동 수, 로컬 전용 활동 수, 클라우드에서 생성된 활동 수, 장치 식별자 수, 시작 시간의 범위, 시간이 전혀 없는 레코드 수, 문제 수가 집계됩니다. `-wal` 파일이 없거나 읽을 수 없거나 손상된 데이터베이스는 보고한 뒤 가능한 범위까지 읽습니다. 이름이 `ActivitiesCache.db`이지만 타임라인 데이터베이스가 아닌 파일은 보고한 뒤 건너뜁니다. 다른 데이터베이스는 계속 읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SourceFile` | 읽은 데이터베이스로, 입력 디렉터리 기준 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `User`, `UserSource` | 사용자입니다. 데이터베이스 경로에 있는 프로필 폴더(`ProfilePath`)이며, 없으면 `L.<name>` 계정 폴더의 이름(`AccountFolder`)입니다. |
| `AccountFolder` | 데이터베이스가 들어 있는 `ConnectedDevicesPlatform` 안의 폴더로, `L.<name>`, `AAD.<identifier>` 또는 Microsoft 계정 식별자입니다. |
| `RecordType` | `Activity` 또는 `ActivityOperation`(업로드 대기열에 넣은 변경 사항)입니다. |
| `Status` | `Live`는 현재 행, `Deleted`는 복구한 삭제 행을 나타냅니다. `Uncommitted`는 커밋되지 않은 트랜잭션에서, `InvalidWAL`은 유효하지 않은 로그 프레임에서 가져온 행입니다. 두 유형 모두 내보내기에는 포함되지만 삭제 건수와 `super-timeline`에서는 제외됩니다. |
| `StartTime`, `EndTime` | 활동이 시작되고 끝난 시간(UTC)입니다. 설정되지 않은 경우 `EndTime`은 비어 있습니다. |
| `ActiveDurationSeconds` | 페이로드의 `activeDurationSeconds`: 사용 중인 애플리케이션에서 사용자가 실제로 활동한 초 수입니다. |
| `ActivityType`, `ActivityTypeName` | 유형 번호와, 알려진 경우 그 이름입니다. 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`이며, 그 밖의 번호에는 이름이 없습니다. |
| `App`, `AppPlatform` | `AppId`에서 가져온 애플리케이션입니다. 플랫폼 순서(`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, 그다음 기타)에 따른 첫 번째 비어 있지 않은 항목과 그 플랫폼입니다. |
| `AppPath` | 앞부분의 알려진 폴더 GUID를 폴더의 기본 경로로 변환한 `App`입니다. 전체 경로는 그대로 두며, `Microsoft.Windows.Explorer` 같은 애플리케이션 이름이면 비어 있습니다. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | 페이로드의 `appDisplayName`, `displayText`, `description`(대개 문서의 경로), `contentUri`(파일 또는 페이지, 파일의 경우 볼륨 및 개체 식별자 포함)입니다. |
| `PayloadType`, `UserTimezone` | 페이로드의 `type`(사용 중인 애플리케이션은 `UserEngaged`)과, 기록 당시의 표준 시간대 설정인 `userTimezone`입니다. |
| `ClipboardText` | base64에서 디코딩한 `ClipboardPayload`의 텍스트입니다. |
| `Group`, `Tag` | 저장된 그대로의 `Group`(복사 또는 붙여넣기의 경우 `Copy` 또는 `Paste`)과 `Tag`입니다. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`입니다. |
| `OperationType`, `OperationTypeName` | 대기 중인 작업에 대해, 업로드가 수행할 동작을 같은 이름으로 나타냅니다. |
| `OperationOrder` | 업로드 대기열에서 대기 중인 작업의 순서입니다. 대기열이 비면 SQLite가 번호를 재사용합니다. |
| `IsLocalOnly` | 이 장치에만 보관되는 활동이면 1입니다. |
| `CreatedInCloud` | 클라우드 서비스가 레코드를 생성한 시간(UTC)입니다. 클라우드를 거치지 않은 레코드는 비어 있습니다. |
| `PlatformDeviceID` | 활동을 기록한 장치의 식별자입니다. |
| `LastModifiedTime` | 서비스가 레코드를 마지막으로 변경한 시간(UTC)입니다. |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | 활동을 기록한 장치에서 레코드가 마지막으로 변경된 시간과, 그와 함께 보관된 이전의 같은 종류의 시간(UTC)입니다. |
| `ExpirationTime`, `LocalExpirationTime` | Windows가 레코드를 삭제하는 시간으로, 각각 모든 곳에서의 시간과 이 장치에서만의 시간(UTC)입니다. |
| `CreatedTime`, `OperationExpirationTime` | 대기 중인 작업이 대기열에 들어간 시간과 그 만료 시간(UTC)입니다. |
| `ID` | 활동의 식별자로, Windows가 저장하는 방식대로 읽은 GUID입니다(처음 세 그룹은 리틀 엔디언). 바이트를 파일에 있는 순서대로 출력하는 도구에서는 이 그룹들이 뒤집혀 표시됩니다. |
| `ParentActivityID` | 이 활동이 속한 활동(예: 복사가 속한 사용 기간)입니다. 없으면 비어 있습니다. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | 애플리케이션이나 서비스가 활동에 부여한 식별자로, 저장된 그대로입니다. |
| `PackageID-Hash` | 애플리케이션 ID의 해시인 `PackageIdHash`입니다. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | 저장된 그대로입니다. `ETag`는 데이터베이스에서 변경이 있을 때마다 증가하므로, 값이 건너뛴 곳은 그 이후 변경되거나 삭제된 행이 있음을 보여 줍니다. |
| `AppID` | 저장된 그대로의 `AppId` JSON입니다. |
| `PackageIDs` | 활동의 `Activity_PackageId` 행으로, CSV에서는 `platform: name`을 ` \| `로 연결합니다. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | 저장된 그대로의 페이로드입니다(JSON, 또는 설정 활동의 base64 텍스트). |
| `OtherColumns` | 행에서 해석되지 않는 열과 그 값입니다(예: `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 복구된 행에 대해, 테이블과의 대응이 얼마나 확실한지, 레코드가 발견된 위치(페이지, 오프셋, 여유 공간 또는 이전 `-wal` 프레임), 값이 손실된 열입니다. |
| `Problems` | 디코딩되지 않은 값, 시간이 아닌 시간 및 손상입니다. 숨기지 마십시오. |

시간은 저장된 그대로 UTC 기준의 Unix 초로 기록됩니다. 0은 설정되지 않았음을 뜻하며 필드가 비어 있게 됩니다. 시간이 아닌 값(음수이거나 초로 보기에는 너무 큰 값)은 필드에서 제외되고 `Problems`에 표시됩니다.

JSON과 JSONL은 같은 필드를 같은 순서로, 타입이 지정된 값으로 유지합니다. 숫자는 숫자 그대로이고 누락된 값은 `null`입니다. `PackageIDs`는 `Platform`, `PackageName`, `ExpirationTime`을 가진 개체의 목록이고, `OtherColumns`는 개체, `LostColumns`는 목록입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ProcessExecution/ActivitiesCache.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `super-timeline`은 설정된 시간마다 이벤트를 하나씩 만듭니다.

| 필드 | 이벤트 |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>`은 유형 이름 또는 `type <number>`입니다. 대기 중인 작업의 활동 시간에는 `Windows Timeline pending operation: activity start (<type>)` 등의 레이블이 붙습니다. 시작과 종료는 `recorded_activity`, 수정 및 클라우드 시간은 `activity_metadata`, 만료는 `configuration_metadata`입니다. 만료는 예정된 시간이며 실제로 일어난 일을 나타내지 않습니다. 이벤트의 경로는 콘텐츠 URI이며, 없으면 애플리케이션입니다. 시간이 전혀 없는 레코드는 파싱된 출력에 남으며 시간이 없는 레코드로 집계됩니다.

## 조사 전략 { #investigation-strategy }

1. 먼저 `AccountFolder`와 `PlatformDeviceID`를 확인하십시오. 장치 식별자의 수를 세고, 다른 장치의 활동과 `CreatedInCloud`가 있는 활동을 따로 떼어 둔 다음 나머지를 이 컴퓨터에서의 활동으로 읽으십시오.
2. `ActivityTypeName`을 `Open`으로 필터링하고, `Description`과 `ContentURI`에서 열린 파일을, `App` 또는 `AppPath`에서 그 애플리케이션을 읽으십시오.
3. `AppInUse` 기간, `ActiveDurationSeconds`, 그 `EndTime`으로 프로그램을 얼마나 오래 사용했는지 확인한 다음, `CopyPaste` 활동의 `ParentActivityID`를 그 활동이 속한 기간과 대조하십시오.
4. `Status`가 `Deleted`인 행과 `ActivityStatusName`이 `Deleted`인 행을 살펴보십시오. 타임라인에서 또는 서비스에 의해 제거된 활동입니다.
5. [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) 및 `$MFT`로 교차 검증하십시오. 콘텐츠 URI의 볼륨 및 개체 식별자는 LNK 파일이 기록하는 개체 식별자와 비교할 수 있습니다.

## 테스트한 버전 { #tested-versions }

테스트에는 DFIR Artifact Museum의 공개 데이터베이스를 사용하며, 그 결과는 Python의 `sqlite3` 모듈, dissect.database, Plaso가 독립적으로 읽은 결과와 대조합니다.

- 모든 내용이 데이터베이스 파일에 있는 Windows 10(스키마 버전 29)과, 대부분의 활동이 `-wal` 파일에 있는 Windows 10(스키마 버전 28).
- 데이터베이스 파일이 빈 페이지이고 테이블이 모두 `-wal` 파일에 있는 Windows 11(스키마 버전 29).
- 합성 데이터베이스: Windows 10 1803 스키마, 대기 중인 작업, 클립보드 텍스트, 삭제된 활동과 작업, 알 수 없는 열과 유형, 손상된 파일, 누락된 파일, 다른 종류의 파일.

## 추가 정보 { #further-details }

- [Microsoft — Windows 활동 기록 및 개인 정보](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — 미리 쓰기 로그](https://www.sqlite.org/wal.html)
- [Plaso — Windows 타임라인 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter ActivitiesCache 정의](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache 데이터베이스](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 타임라인 포렌식 아티팩트](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
