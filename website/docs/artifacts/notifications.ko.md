# Windows 알림(wpndatabase.db) { #windows-notifications-wpndatabasedb }

## 데이터베이스에 기록되는 내용 { #what-the-database-records }

앱은 Windows 푸시 알림 플랫폼을 사용하여 토스트 알림을 띄우고, 시작 메뉴의 타일과 배지를 업데이트하고, 원시 푸시 알림을 받습니다. 사용자마다 실행되는 Windows 푸시 알림 사용자 서비스(`WpnUserService_<id>`)는 이를 사용자 프로필에 있는 SQLite 데이터베이스 `wpndatabase.db`에 보관합니다.

- `Notification`: Windows가 보관하는 알림마다 한 행입니다. 유형(`toast`, `tile`, `badge` 또는 `raw`이며, `toastCondensed`는 자리 표시자로 축약된 토스트를 나타냄), 앱이 제공한 XML 페이로드(토스트에 표시된 제목과 텍스트, 시작 인수, 이미지, 단추), 앱의 태그와 그룹, 도착 시간과 만료 시간이 기록됩니다.
- `NotificationHandler`: 플랫폼에 등록된 앱마다 한 행입니다. 앱 ID(AppUserModelID, 패키지 패밀리 이름과 그 앱, 또는 데스크톱 프로그램의 경로), 유형, 행이 생성된 시간과 마지막으로 변경된 시간이 기록됩니다.
- `HandlerSettings` 및 `HandlerAssets`: 각 앱의 알림 설정과 자산입니다.
- `NotificationData`: 앱이 토스트에 바인딩한 값입니다. 진행률 표시줄의 값과 제목 등이 해당합니다.
- `WNSPushChannel`: 앱이 Windows 푸시 알림 서비스로 연 클라우드 푸시 채널과 그 URI 및 시간입니다.
- `TimedNotification`(Windows 11) 및 `TransientTable`: 타이머와 전달 세부 정보이며, 보통 비어 있습니다.
- `Metadata`: Windows가 앱마다 보관하는 유형별 알림 수입니다.

알림은 만료되거나, 사용자나 앱이 제거하거나, 앱의 한도에 따라 제거될 때까지 테이블에 남습니다. 실습용 VM에서는 앱이 다른 시간을 설정하지 않는 한 토스트가 도착 3일 후에 만료되었고, 토스트를 닫거나 제거하면 그 행이 삭제되었습니다. 또한 앱별 토스트가 20개(`toast:maxCount`)를 넘으면 Windows는 가장 오래된 토스트를 `toastCondensed` 행으로 바꾸었습니다. 이 행에는 ID, 태그, 그룹, 시간은 남지만 페이로드는 없습니다. 토스트를 태그와 그룹이 같은 토스트로 바꾸면 이전 행이 삭제되고 새 ID를 가진 새 행이 기록되었습니다. 예약된 토스트는 Windows가 전달한 시점에야 기록되었습니다. 패키지되지 않은 데스크톱 앱의 타일과 배지는 저장되지 않았습니다.

<span class="evidence-strength">가장 타당한 결론:</span> Windows는 도착 시간에 앱으로부터 알림을 받았으며, 그 알림에는 앱이 지정한 텍스트와 작업이 들어 있었습니다. 알림이 있다고 해서 사용자가 그것을 보았거나, 읽었거나, 그에 따라 조작했다는 사실이 증명되지는 않으며, 텍스트는 앱이 작성한 내용입니다.

## 위치와 수집 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

데이터베이스는 SQLite의 미리 쓰기 로그(WAL) 모드로 운영되며, 사용자가 로그인해 있는 동안 서비스가 열어 둡니다. 최신 변경 사항은 SQLite가 데이터베이스 파일에 복사할 때까지 `wpndatabase.db-wal`에만 있으며, 이 복사는 기본적으로 로그가 약 1,000페이지가 되면 일어납니다. 실습용 VM에서는 테스트 세션의 토스트가 모두 아직 `-wal` 파일에만 있었습니다. 항상 데이터베이스 옆의 `-wal` 파일을 함께 수집하십시오. `-shm` 파일은 로그의 인덱스일 뿐입니다. 열려 있는 파일의 파일 시스템 시간은 내용보다 늦게 갱신될 수 있으므로, 이 시간으로 알림의 날짜를 판단하지 마십시오. 디렉터리 입력과 `auto-parse`는 깊이와 관계없이 모든 `wpndatabase.db`를 그 옆의 파일과 함께 읽습니다. 데이터베이스 하나에는 `-f`를 사용하십시오.

초기 빌드의 Windows 10은 같은 폴더에 있는 다른 파일인 `appdb.dat`에 알림을 보관했습니다. Juntei는 이 파일을 읽지 않습니다.

## 분석 시 주의 사항 { #analyst-cautions }

- `ArrivalTime`은 Windows가 알림을 저장한 시간입니다. 실습용 VM에서는 앱의 호출 직전과 직후에 기록한 시간 사이에 있었습니다. 예약된 토스트의 경우에는 전달된 시간입니다.
- `ExpiryTime`은 예정된 기한입니다. 앱의 `ExpirationTime`이며, 없으면 (실습용 VM에서는) 도착 3일 후입니다. 수집 시점에 이미 지난 시간이라면 Windows가 아직 그 행을 제거하지 않았다는 뜻입니다.
- `BootTime`은 알림이 도착한 부팅을 나타냅니다(`BootId`. 실습용 VM에서 WMI가 보고한 부팅 시간과 일치한 FILETIME입니다). `ExpiresOnReboot`는 앱이 다음 다시 시작할 때 알림을 알림 센터에서 제거하도록 요청한 경우에 설정됩니다.
- 처리기의 `HandlerCreatedTime`은 앱이 플랫폼에 처음 등록한 시간(실습용 VM에서는 새 앱 ID의 첫 번째 토스트)이고, `HandlerModifiedTime`은 그 행이 마지막으로 변경된 시간입니다. 이 시간들은 UTC 텍스트로 기록되어 있습니다. 처리기는 알림보다 오래 남으므로, 알림이 사라진 지 오래된 뒤에도 그 앱이 알림을 보냈다는 사실을 보여 줄 수 있습니다.
- 제목, 본문, 이미지는 앱이 페이로드에 넣은 내용입니다. 앱 ID는 알림을 띄운 프로그램이 정합니다. 실습용 테스트 데이터가 그렇듯이, 어떤 프로그램이든 PowerShell의 ID나 임의로 만든 ID로 토스트를 띄울 수 있습니다.
- `DisplayTimestamp`는 앱이 표시하려고 정한 시간이며, 알림이 도착한 시간이 아닙니다. 표준 시간대가 없는 값은 작성된 그대로 유지됩니다.
- `toastCondensed` 행에는 텍스트가 없습니다. 이 행이 대체한 원래의 토스트가 삭제 행으로 남아 있을 수 있습니다.
- 사용자나 앱이 제거한 알림은 테이블에 없습니다. 여유 공간이나 `-wal` 파일의 이전 페이지에 남아 있는 삭제 행은 `Status`가 `Deleted`인 행으로, 신뢰도 및 발견된 위치와 함께 복구됩니다. 신뢰도는 보통 `Low`이며, 행의 형태에는 맞지만 유효한 시간이 없는 것은 그 사실이 `Problems`에 표시됩니다. 아직 현재 행으로 있는 행(ID와 유형이 같은 행)의 이전 버전은 기록되지 않습니다.
- `HandlerSettings`의 키는 Microsoft가 문서화하지 않았으며 저장된 그대로 유지됩니다. 실습용 VM에서 새로 알림을 보낸 데스크톱 앱에는 `s:toast`와 `s:banner`가 1로 설정되어 있었습니다.
- 푸시 채널 URI에는 앱의 클라우드 서비스에 대한 액세스 토큰이 들어 있습니다. 민감한 정보로 취급하십시오.
- `DataVersion`은 저장된 그대로 유지됩니다. 실습용 VM에서는 데이터를 바인딩한 토스트 뒤에 Windows가 모든 행에서 이 값을 다시 썼습니다.

## Juntei로 파싱하기 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 데이터베이스나 그 `-wal` 또는 `-shm` 파일 위에 덮어쓰이는 일은 없습니다.

Juntei는 SQLite를 사용하지 않고 데이터베이스를 변경하지 않은 채 읽으며, `-wal` 파일의 커밋된 프레임을 SQLite와 같은 방식으로 적용합니다. `RecordType` 열이 있는 파일 하나에 다음 레코드를 기록합니다.

- `Notification`: `Notification` 행마다 레코드 하나. 처리기의 앱 ID, 유형, 시간과 `NotificationData` 값이 함께 들어갑니다.
- `Handler`: `NotificationHandler` 행마다 레코드 하나. 알림이 없는 앱도 포함하며, 현재 알림의 수와 설정 및 자산이 함께 들어갑니다.
- `PushChannel` 및 `TimedNotification`: 해당 테이블의 행마다 레코드 하나. 처리기의 앱 ID가 함께 들어갑니다.

그다음 복구된 삭제 행을 기록합니다. 처리기와 채널은 수가 적으며, 알림과 같은 파일에 두면 각 앱의 맥락을 테이블 하나에서 볼 수 있습니다. 나누어 보려면 `RecordType`으로 필터링하십시오. 테이블과 그 열은 이름으로 찾으므로 Windows 10과 Windows 11의 스키마를 모두 읽을 수 있습니다. 해석하지 않는 열의 값은 `OtherColumns`에 유지됩니다.

페이로드 XML은 문서 형식 선언을 제외하고, 크기, 깊이, 요소 수의 제한 안에서 읽습니다. 제목은 텍스트가 있는 첫 번째 바인딩의 첫 번째 텍스트이고, 본문은 그 바인딩의 나머지 텍스트입니다. 출처 표시(attribution) 위치에 놓인 텍스트는 따로 보관합니다. 타일은 크기별 바인딩마다 같은 텍스트를 반복하므로 첫 번째 바인딩만 읽지만, 템플릿은 모두 나열합니다. 형식이 올바르지 않은 페이로드는 손상 지점 전까지 읽은 내용을 유지하고 `Problems`에 그 사실을 적습니다. 원시 알림에는 앱 고유의 데이터가 들어 있으므로 저장된 그대로 유지하며 XML로 읽지 않습니다.

요약에는 데이터베이스 수(및 `-wal` 파일이 적용된 수), 사용자 수, 스키마 버전, 유형별 알림 수, 알림이 있는 앱 수, 처리기 수, 푸시 채널 수, 복구된 삭제 행 수, 도착 시간의 범위, 시간이 전혀 없는 레코드 수, 문제 수가 집계됩니다. `-wal` 파일이 없거나 읽을 수 없거나 손상된 데이터베이스는 보고한 뒤 가능한 범위까지 읽습니다. 이름이 `wpndatabase.db`이지만 알림 데이터베이스가 아닌 파일은 보고한 뒤 건너뜁니다. 다른 데이터베이스는 계속 읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `SourceFile` | 읽은 데이터베이스로, 입력 디렉터리 기준 상대 경로이며 `-f`에서는 파일 이름입니다. |
| `User`, `UserSource` | 사용자입니다. 데이터베이스 경로에 있는 프로필 폴더(`ProfilePath`)이며, 프로필 폴더 밖에 있는 데이터베이스에서는 비어 있습니다. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` 또는 `TimedNotification`입니다. |
| `Status` | `Live`는 현재 행, `Deleted`는 복구한 삭제 행을 나타냅니다. `Uncommitted`는 커밋되지 않은 트랜잭션에서, `InvalidWAL`은 유효하지 않은 로그 프레임에서 가져온 행입니다. 두 유형 모두 내보내기에는 포함되지만 삭제 건수와 `super-timeline`에서는 제외됩니다. |
| `ArrivalTime`, `ExpiryTime` | 알림이 도착한 시간과 만료되는 시간(UTC)입니다. |
| `NotificationType` | 저장된 그대로의 `toast`, `tile`, `badge`, `raw` 또는 `toastCondensed`입니다. |
| `AppID`, `HandlerType` | 처리기의 앱 ID와 유형입니다. 유형은 `app:desktop`(데스크톱 프로그램 또는 그 프로그램이 등록한 앱 ID), `app:immersive`(패키지 앱), `app:system`(Windows 구성 요소)입니다. |
| `Title`, `Body`, `Attribution` | 페이로드의 텍스트입니다. 첫 줄, 줄 바꿈으로 연결한 나머지 줄, 출처 표시 위치에 놓인 텍스트입니다. |
| `Launch`, `ActivationType`, `Scenario` | 루트 요소의 `launch` 인수(토스트를 클릭하면 열리거나 앱에 전달되는 것), `activationType`, `scenario`(예: `reminder`, `alarm`, `incomingCall`)입니다. |
| `Template` | 각 바인딩의 템플릿을 `, `로 연결한 것입니다. 대부분의 토스트는 `ToastGeneric`이고, 타일은 `TileSmall, TileMedium, TileWide`처럼 크기가 나열됩니다. |
| `ImageSources` | 모든 이미지의 `src`이며, CSV에서는 ` \| `로 연결합니다. |
| `Actions` | 각 단추 또는 메뉴 항목의 `Content`, `Args`(그 `arguments`), `ActivationType`입니다. CSV에서는 `content (arguments)`를 ` \| `로 연결합니다. |
| `BadgeValue` | 배지의 `value`로, 숫자 또는 문자 모양 이름입니다. |
| `DisplayTimestamp` | 페이로드의 `displayTimestamp`(UTC)이며, 표준 시간대가 없으면 작성된 그대로입니다. |
| `Tag`, `Group` | 앱이 알림에 붙인 태그와 그룹으로, 저장된 그대로입니다. 태그와 그룹이 같은 새 알림은 이전 알림을 대체합니다. |
| `NotificationData` | 페이로드의 `{placeholders}`에 바인딩된 값을 키별로 나타냅니다. |
| `ExpiresOnReboot` | 다음 부팅 때 알림이 제거되는지 여부입니다. |
| `BootTime` | `BootId`: 알림이 도착한 부팅이 시작된 시간(UTC)입니다. |
| `HandlerCreatedTime`, `HandlerModifiedTime` | 처리기 행이 생성된 시간과 마지막으로 변경된 시간(UTC)입니다. 알림 레코드와 채널 레코드에서는 그 레코드의 처리기를 나타냅니다. |
| `NotificationCount` | 처리기 레코드에서, 그 처리기의 현재 알림 수입니다. |
| `HandlerSettings`, `HandlerAssets` | 처리기 레코드에서, 그 처리기의 `HandlerSettings` 및 `HandlerAssets` 행을 키별로 나타냅니다. |
| `WNSID`, `ParentID` | 처리기의 `WNSId`(샘플에서 데스크톱 프로그램은 `NonImmersivePackage`, Windows 구성 요소는 `System` 또는 패키지 이름, 패키지 앱은 비어 있음)와 `ParentId`입니다. |
| `ChannelID`, `ChannelURI` | 푸시 채널의 ID와 URI입니다. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | 푸시 채널이 열린 시간과 만료되는 시간(UTC)입니다. |
| `URL` | 예약된 알림의 `Url`입니다. |
| `NotificationID`, `Order` | 알림의 `Id`(Windows가 축약해도 유지됨)와, 행의 키인 `Order`(새 행마다 새 값)입니다. |
| `HandlerID` | 처리기의 `RecordId`입니다. |
| `ActivityID` | 알림의 `ActivityId` GUID입니다. 모두 0이면 비어 있습니다. |
| `PayloadType`, `DataVersion` | 저장된 그대로입니다. |
| `TransientTable` | 알림의 `TransientTable` 행을 개체로 나타냅니다. |
| `Payload` | 저장된 그대로의 페이로드입니다. XML 텍스트, 바이트 순서 표시가 있어 디코딩한 UTF-16 텍스트, 또는 그 밖의 바이트를 나타낸 16진수입니다. |
| `OtherColumns` | 행에서 해석되지 않는 열과 그 값입니다(예: 처리기의 `WNFEventName`과 `ContainerSid`, 푸시 채널의 `DeviceVersion`, 예약된 알림의 `TimerEventId`와 `WnfStateName`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 복구된 행에 대해, 테이블과의 대응이 얼마나 확실한지, 레코드가 발견된 위치(페이지, 오프셋, 여유 공간 또는 이전 `-wal` 프레임), 값이 손실된 열입니다. |
| `Problems` | 디코딩되지 않은 값, 시간이 아닌 시간, 페이로드 손상, 누락된 처리기 및 기타 손상입니다. 숨기지 마십시오. |

`ArrivalTime`, `ExpiryTime`, `BootTime`과 푸시 채널의 시간은 FILETIME으로 저장되어 있으며, 100나노초 정밀도를 유지한 채 UTC로 기록됩니다. 처리기의 시간은 SQLite가 UTC로 기록하는 텍스트(`YYYY-MM-DD HH:MM:SS`)로 저장되어 있습니다. 0은 설정되지 않았음을 뜻하며 필드가 비어 있게 됩니다. 시간이 아닌 값은 필드에서 제외되고 `Problems`에 표시됩니다.

JSON과 JSONL은 같은 필드를 같은 순서로, 타입이 지정된 값으로 유지합니다. 숫자는 숫자 그대로이고, `ExpiresOnReboot`는 `true` 또는 `false`이며, 누락된 값은 `null`입니다. `ImageSources`, `Actions`, `TransientTable`, `LostColumns`는 목록이고, `NotificationData`, `HandlerSettings`, `HandlerAssets`, `OtherColumns`는 개체이며 그 키는 저장된 그대로 유지됩니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `Communication/Notifications.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j` 타임라인에 추가합니다. `super-timeline`은 설정된 시간마다 이벤트를 하나씩 만듭니다.

| 레코드 | 필드 | 이벤트 |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified`(생성 시간과 다를 때만) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>`은 알림 유형입니다. 도착은 `recorded_activity`, 처리기의 생성과 마지막 변경 및 채널의 생성은 `activity_metadata`, 만료는 `configuration_metadata`입니다. 만료는 예정된 시간이며 실제로 일어난 일을 나타내지 않습니다. 이벤트의 경로는 앱 ID입니다. 처리기의 시간은 각 알림이 아니라 처리기 자신의 레코드에 한 번만 나타납니다. `BootTime`과 `DisplayTimestamp`는 이벤트를 만들지 않습니다. 시간이 전혀 없는 레코드는 파싱된 출력에 남으며 시간이 없는 레코드로 집계됩니다.

## 조사 전략 { #investigation-strategy }

1. `Handler` 레코드를 나열하여 어떤 앱이 언제부터 알림을 받도록 등록되어 있었는지 확인하십시오. 예상하지 못한 데스크톱 프로그램이나 임의로 만든 것처럼 보이는 앱 ID는 자세히 살펴볼 필요가 있습니다.
2. `Notification` 레코드를 `ArrivalTime` 순으로 읽으십시오. 채팅과 메일 미리 보기, 보안 제품의 경고, 브라우저 알림, 미리 알림, 토스트가 열게 될 시작 인수를 확인할 수 있습니다.
3. `Status`가 `Deleted`인 행에서 그 후 제거된 알림을, `toastCondensed` 행에서 토스트를 많이 보낸 앱을 확인하십시오.
4. `ExpiryTime`을 수집 시간과 비교하십시오. 테이블에는 아직 만료되거나 제거되지 않은 알림만, 그리고 앱별 최신 알림만 남아 있습니다.
5. 앱 자체의 데이터, [SRUM](srum.md)의 푸시 알림 테이블, 이벤트 로그, `AppID`에 나온 프로그램의 [Prefetch](prefetch.md)로 교차 검증하십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 Plaso의 공개 Windows 10 데이터베이스(스키마 버전 7)와 테스트용으로 만든 데이터베이스를 사용합니다. 그중 2개는 실습용 VM에서 PowerShell로 세 가지 앱 ID를 사용해 띄운 가상의 토스트에 대해 Windows 11 빌드 26300(스키마 버전 8)이 저장한 행을 재현한 것으로, 하나는 변경 사항이 아직 `-wal` 파일에 있고, 다른 하나는 축약, 제거, 체크포인트를 거친 것입니다. 합성 데이터베이스에는 모든 알림 유형, 특이한 값, 손상된 페이로드, 롤백된 트랜잭션, 최소한의 테이블, 다른 프로그램의 데이터베이스가 들어 있습니다. 테스트에서는 페이지를 손상시키고, 파일을 잘라내고, 로그를 깨뜨리기도 합니다. 결과는 Python `sqlite3` 모듈과 ElementTree를 사용한 독립적인 판독 결과, 각 `-wal` 파일의 커밋된 모든 상태, Plaso의 테스트 값과 대조했으며, 실습용 VM에서는 토스트를 띄운 시간과 부팅 시간과도 대조했습니다.

## 추가 정보 { #further-details }

- [Microsoft — 타일, 토스트, 배지 스키마](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — 토스트 스키마](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — 앱 알림 콘텐츠 스키마](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — 토스트 진행률 표시줄과 데이터 바인딩](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — WNS(Windows 푸시 알림 서비스) 개요](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — 미리 쓰기 로그](https://www.sqlite.org/wal.html)
- [Plaso — Windows 푸시 알림 파서](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter 알림 서비스 정의](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
