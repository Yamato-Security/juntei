# Capability Access Manager(CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## 데이터베이스에 기록되는 내용 { #what-the-databases-record }

Windows의 개인 정보 설정은 어떤 앱이 카메라, 마이크, 위치 및 기타 민감한 기능을 사용할 수 있는지 결정합니다.
Capability Access Manager 서비스(`camsvc`)가 이 설정을 적용하며, 최신 Windows 11 버전에서는 모든 사용을 SQLite
데이터베이스에 기록합니다.

- **`CapabilityAccessManager.db`**에는 기능 사용마다 행이 하나씩 기록됩니다. 패키지 앱의 사용
  (`PackagedUsageHistory`, 패키지 패밀리 이름 포함)과 데스크톱 프로그램의 사용(`NonPackagedUsageHistory`, 경로,
  파일 설명, 파일의 SHA-1 포함)이 있으며, 사용자의 SID와 시작 및 종료 시간이 함께 기록됩니다. 또한 모든 사용자에게
  기능이 꺼져 있을 때 그 기능을 요청한 프로그램(`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`)과,
  프로그램 경로마다 관찰된 파일 및 프로그램 ID(`NonPackagedIdentityRelationship`)도 보관합니다. 그 밖의 값은 모두
  조회 테이블(`Capabilities`, `BinaryFullPaths`, `Users`, `AppNames` 등)에 있으며, 행에는 그 ID가 들어 있습니다.
- **`CapabilityConsentStorage.db`**에는 개인 정보 설정이 들어 있습니다. 컴퓨터 전체의 스위치(`SystemGlobal`),
  사용자별 스위치(`UserGlobal`), 사용자별 데스크톱 앱 스위치(`ClassicGlobal`), 사용자별·패키지 앱별 설정(`App`)입니다.

랩 VM(Windows 11 빌드 26300)에서 Windows는 사용이 끝날 때에만 사용 행을 기록했으며, 사용 한 번에 행 하나였습니다.
위치를 두 번 사용한 프로그램에는 행이 두 개 생겼습니다. 데이터베이스를 복사할 때 아직 진행 중이던 사용은
데이터베이스에 없습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 이 경로의 프로그램 또는 패키지 앱이 시작 시간과 종료 시간
사이에 그 사용자 SID로 해당 기능을 사용했습니다. 행은 프로그램이 카메라, 마이크 또는 위치로 무엇을 했는지, 누가
키보드 앞에 있었는지는 알려 주지 않습니다.

### 레지스트리의 ConsentStore 키 { #the-registrys-consentstore-keys }

같은 설정은 레지스트리의
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` 아래에도 있습니다.
컴퓨터 전체의 설정은 `HKLM`에, 사용자의 스위치는 각 사용자의 `NTUSER.DAT`에 있으며, 그 아래에 데스크톱 앱용
`NonPackaged` 하위 키와 패키지 패밀리마다 하나씩 하위 키가 있습니다. 그 `Value`는 `Allow`, `Deny`
또는 `Prompt`이며, 데이터베이스의 1, 2, 3에 해당합니다. 데이터베이스가 생기기 전에는 Windows가 앱마다 마지막
사용만 이곳에 보관했습니다. 패키지 패밀리 또는 데스크톱 프로그램 경로(`\` 대신 `#`)마다 하위 키가 있고, 그
`LastUsedTimeStart` 및 `LastUsedTimeStop` 값에 FILETIME으로 기록되었습니다.

`parse-sqlite capability-access`는 `ConsentStore` 키를 읽지 않습니다. 이 키는
[`parse-registry read`](registry.md)로 읽으십시오.

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## 위치와 수집 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

데이터베이스 한 쌍에 컴퓨터의 모든 사용자가 들어 있습니다. 두 데이터베이스는 SQLite의 미리 쓰기 로그(WAL) 모드로
운영되며, 서비스가 열어 둡니다. 랩 VM에서는 테스트의 모든 행이 `CapabilityAccessManager.db-wal`에만 있었고, 이
파일이 없으면 데이터베이스 파일의 테이블은 비어 있었습니다. 항상 `-wal` 파일을 함께 수집하십시오. `-shm` 파일은
로그의 인덱스일 뿐이며 필요하지 않습니다. 서비스가 파일을 열어 두므로 볼륨 섀도 복사본에서 복사하거나 잠긴 파일을
읽을 수 있는 수집 도구를 사용하십시오. 디렉터리 입력과 `auto-parse`는 깊이와 관계없이 두 데이터베이스를 그 옆의
파일과 함께 읽습니다. 데이터베이스 하나에는 `-f`를 사용하십시오.

## 분석 시 주의 사항 { #analyst-cautions }

- 시간은 UTC 기준의 FILETIME입니다. `StartTime`은 사용이 시작된 시간, `StopTime`은 끝난 시간이며,
  `DurationSeconds`는 그 차이입니다. 종료가 시작보다 앞서는 경우에도 그대로 유지되며 `Problems`에 표시됩니다.
- 행은 사용이 끝날 때 기록됩니다. 컴퓨터를 수집할 때 아직 녹음이나 녹화를 하고 있던 프로그램에는 그 사용의 행이
  없으며, 비정상적으로 종료된 프로그램에도 없을 수 있습니다.
- `AccessBlocked`가 1이면 설정에 의해 차단된 사용입니다. 테스트에서 이런 행에는 종료 시간만 있었고 지속 시간은
  없었습니다.
- 서비스처럼 SYSTEM으로 실행된 사용은 랩 VM의 데이터베이스에서 `UserSid`가 0이므로, 그 레코드에는 사용자 SID가
  없습니다. Windows가 서비스 이름을 기록한 경우 `ServiceName`에 들어 있습니다. 잘 알려진 SID는 `User`에 이름이
  기록됩니다. 로컬 또는 도메인 계정의 SID는 데이터베이스에 이름이 없으므로 이름으로 변환되지 않습니다.
- `AppName`은 Windows가 파일에서 읽은 프로그램의 파일 설명입니다. 이름을 바꾸거나 위조한 파일에서는 바뀌어 있을
  수 있습니다. `SHA1`(`FileID`에서 가져옴)은 실행된 파일을 식별합니다.
- 전역 프롬프트 행은 모든 사용자에게 기능이 꺼져 있을 때 프로그램이 요청했다는 뜻입니다. 랩 VM에서 컴퓨터 전체의
  위치가 꺼져 있을 때 요청하자 `ShownTime`이 없는 행이 기록되었습니다. 프롬프트는 표시되지 않았습니다.
- 데스크톱 앱을 거부해도 프로그램의 요청은 막히지 않았습니다. 랩 VM에서 요청하자 조회 테이블에 프로그램의 문자열만
  기록되었고, 사용 행이나 프롬프트 행은 없었습니다.
- `Label`, `Context`, `AccessGUID`, `ProgramID`는 저장된 그대로 유지됩니다. 그 의미는 문서화되어 있지 않으며,
  랩 VM의 사용에서는 0이었습니다. `ProgramID`는 Amcache의 프로그램 ID와 같은 형식입니다.
- 이름이 `WithConsentID` 및 `ShowGlobalPrompts`로 끝나는 테이블은 랩 VM에서 비어 있었습니다. 그 값은 범위나 설정
  이름 없이 숫자로 유지됩니다.
- `-wal` 파일에는 이전 버전의 페이지가 남아 있습니다. 그곳이나 여유 공간에 남아 있는 삭제된 행은 `Status`가
  `Deleted`인 행으로, 신뢰도 및 발견된 위치와 함께 복구됩니다. 테이블에 아직 있는 행의 이전 버전(변경되기 전의
  설정 등)은 기록되지 않습니다. 테이블이 담을 수 없는 값을 가진 카빙 레코드(테이블 구조로부터 재구성한 것)는
  제외되며, 데이터베이스의 문제로 집계됩니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로
출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도
출력이 데이터베이스나 그 `-wal` 또는 `-shm` 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 SQLite를 사용하지 않고 데이터베이스를 변경하지 않은 채 읽으며, 각 `-wal` 파일의 커밋된 프레임을 SQLite와
같은 방식으로 적용합니다. 사용, 프롬프트, ID 행마다, 그리고 설정마다 레코드를 하나씩 기록하며 모든 ID를 조회
테이블의 값으로 바꾼 다음, 복구된 삭제 행을 기록합니다. 테이블과 열은 이름으로 찾으므로 이전 스키마(`Context` 및
`BinaryName` 열과 `PackagedGlobalPromptHistory` 및 `BinaryNames` 테이블이 없는 스키마)도 읽을 수 있습니다.
해석하지 않는 열의 값은 `OtherColumns`에 유지됩니다.

요약에는 데이터베이스 수(및 `-wal` 파일이 적용된 수), 사용 수, 기능별 사용 수, 앱과 프로그램 수, 사용자 SID 수,
차단된 사용 수, 사용 시간의 범위, 프롬프트 및 ID 행 수, 설정 수, 복구된 삭제 행 수, 커밋되지 않았거나 유효하지
않은 로그 프레임의 행 수, 문제 수가 집계됩니다. `-wal` 파일이 없거나 읽을 수 없거나 손상된 데이터베이스는 보고한
뒤 가능한 범위까지 읽습니다. 이름은 같지만 이 데이터베이스가 아닌 파일은 보고한 뒤 건너뜁니다. 다른 파일은 계속
읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SourceFile` | 읽은 데이터베이스로, 입력 디렉터리 기준 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `RecordType` | `Usage`(기능 사용), `GlobalPrompt`(모든 사용자에게 기능이 꺼져 있을 때의 요청), `Identity`(프로그램 경로의 파일 및 프로그램 ID) 또는 `Consent`(개인 정보 설정)입니다. |
| `Table` | 행이 들어 있는 테이블입니다. |
| `Status` | `Live`는 현재 행, `Deleted`는 복구한 삭제 행을 나타냅니다. `Uncommitted`는 커밋되지 않은 트랜잭션에서, `InvalidWAL`은 유효하지 않은 로그 프레임에서 가져온 행입니다. 두 유형 모두 내보내기에는 포함되지만 삭제 건수와 `super-timeline`에서는 제외됩니다. |
| `StartTime`, `StopTime` | `LastUsedTimeStart`와 `LastUsedTimeStop`에서 가져온, 사용이 시작되고 끝난 시간(UTC)입니다. 0이면 비어 있습니다. |
| `DurationSeconds` | 두 시간이 모두 설정되어 있고 종료가 시작보다 앞서지 않을 때, `StopTime`에서 `StartTime`을 뺀 초 수입니다. |
| `ShownTime` | 프롬프트 행의 `ShownTime`(UTC)으로, 프롬프트가 표시된 시간입니다. 0이면 비어 있습니다(프롬프트가 표시되지 않음). |
| `LastObservedTime` | ID 행의 `LastObservedTime`(UTC)입니다. |
| `Capability` | Windows가 부르는 기능 이름입니다. `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` 등이 있습니다. |
| `AppType` | `Packaged`(패키지 앱) 또는 `NonPackaged`(데스크톱 프로그램)입니다. |
| `PackageFamilyName` | 패키지 앱의 패키지 패밀리 이름입니다. |
| `BinaryPath`, `BinaryName` | 데스크톱 프로그램의 전체 경로, 그리고 프롬프트 행에 있는 프로그램의 파일 이름입니다. |
| `AppName` | 앱의 이름으로, 데스크톱 프로그램은 파일 설명, 패키지 앱은 표시 이름입니다. |
| `ServiceName` | Windows가 기록한 경우, 기능을 사용한 서비스입니다. |
| `UserSID`, `User`, `UserSource` | 저장된 그대로의 사용자 SID입니다. `User`는 잘 알려진 SID에만 이름을 붙이며(`UserSource`는 `WellKnownSID`), 그 밖의 SID에서는 비어 있습니다. |
| `AccessBlocked` | 설정에 의해 사용이 차단되었으면 1, 그렇지 않으면 0입니다. |
| `Scope`, `Setting`, `SettingValue` | 설정의 범위(`System`, `User`, 사용자의 모든 데스크톱 앱에 대한 `DesktopApps`, 패키지 앱 하나에 대한 `App`), 그 이름(`Allow`, `Deny`, `Prompt`)과 숫자입니다. 그 밖의 숫자에는 이름이 없습니다. |
| `ConsentID` | `WithConsentID` 테이블에 있는 행의 동의 ID입니다. |
| `FileID`, `SHA1` | 프로그램 파일의 ID(`0000` 뒤에 파일의 SHA-1)와 그 SHA-1입니다. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | 저장된 그대로입니다. ID 열은 0이면 비어 있습니다. |
| `RowID` | 테이블에서 행의 ID입니다. 설정 테이블에는 행 ID가 없습니다. |
| `OtherColumns` | 행에서 해석되지 않는 열과 그 값입니다. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 복구된 행에 대해, 테이블과의 대응이 얼마나 확실한지, 레코드가 발견된 위치(페이지, 오프셋, 여유 공간 또는 이전 `-wal` 프레임), 값이 손실된 열입니다. |
| `Problems` | 조회 테이블에 없는 ID, 시간이 아닌 시간, 시작보다 앞서는 종료 및 손상입니다. 숨기지 마십시오. |

1980년 이후의 FILETIME이 아닌 시간은 필드에서 제외되고 `Problems`에 표시됩니다. JSON과 JSONL은 같은 필드를 같은
순서로, 타입이 지정된 값으로 유지합니다. 숫자는 숫자 그대로이고 누락된 값은 `null`입니다. `OtherColumns`는 개체,
`LostColumns`는 목록입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ProcessExecution/CapabilityAccess.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j`
타임라인에 추가합니다. `super-timeline`은 사용의 시간마다 이벤트를 하나씩 만듭니다.

| 필드 | 이벤트 |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

둘 다 `recorded_activity`입니다. 이벤트의 경로는 프로그램 경로이며, 없으면 패키지 패밀리 이름입니다. 사용자는 잘
알려진 이름이며, 없으면 SID입니다. 프롬프트, ID, 설정 레코드는 파싱된 출력에만 남습니다.

## 조사 전략 { #investigation-strategy }

1. `RecordType`을 `Usage`로 필터링하고 `StartTime`으로 정렬하십시오. 인시던트 기간에 어떤 프로그램이 카메라, 마이크
   또는 위치를 얼마나 오래, 어떤 SID로 사용했는지 확인할 수 있습니다.
2. 일반적이지 않은 폴더(`Users\<name>\AppData`, `ProgramData`, `Temp`)에 있는 데스크톱 프로그램과, 마이크나 카메라를
   사용하는 원격 액세스 도구를 찾으십시오. `SHA1`을 Amcache 및 알려진 파일과 대조하십시오.
3. `Consent` 레코드에서 수집 시점의 설정을 확인하고, `GlobalPrompt` 레코드에서 액세스가 꺼져 있을 때 요청한
   프로그램을 확인하십시오.
4. `Status`가 `Deleted`인 행을 살펴보십시오. Windows가 테이블에서 제거한 이전 사용입니다.
5. [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md) 및 프로세스 생성 이벤트로
   교차 검증하십시오.

## 테스트한 버전 { #tested-versions }

- Windows 11 빌드 26300(스키마 버전 1538 및 257) 랩 VM의 데이터베이스: PowerShell과 테스트 프로그램이 사용자 및
  SYSTEM으로 위치를 사용한 기록, 위치가 꺼져 있을 때의 요청, 레지스트리의 `ConsentStore` 키와 대조한 설정 14개.
  행은 VM의 테이블 정의로 재구성했으며, VM에서처럼 모두 `-wal` 파일에 있습니다.
- 합성 데이터베이스: 모든 테이블, 패키지 앱, 아무것도 가리키지 않는 참조, 차단된 사용, 서비스의 사용, 삭제된 행과
  커밋되지 않은 행, 이전 스키마(1537), 손상된 파일, 누락된 파일, 다른 종류의 파일.
- 로컬에서 사용한 dissect.target의 테스트 데이터베이스(Edge 및 녹음기 사용): 값이 그 테스트와 일치합니다.

결과는 Python `sqlite3` 모듈이 독립적으로 읽은 결과와 비교했습니다.
[파서 검증](../resources/validation.md#capability-access-manager)을 참조하십시오.

## 추가 정보 { #further-details }

- [Microsoft — Policy CSP: Privacy(기능별 앱 액세스 설정)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — 미리 쓰기 로그](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager 플러그인](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
