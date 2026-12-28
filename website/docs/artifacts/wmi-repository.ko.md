# WMI 리포지토리 { #wmi-repository }

**어떤 이벤트가 저장된 명령이나 스크립트를 트리거하며, 이때 무엇이 실행되도록 설정되어 있는가?**

Windows Management Instrumentation(WMI)을 사용하면 관리자는 특정 조건에서 작업이 수행되도록 설정할 수 있습니다. 예를 들어 서비스 상태가 바뀌면 메시지가 기록됩니다. 다시 시작한 뒤에도 구독이 유지될 수 있으므로 조건, 작업, 계정을 함께 확인해 정상 여부를 판단합니다.

**인덱스에 구독이 남아 있어도 활성화되었거나 실행되었다고 단정할 수 없습니다.**

## 일관된 사본 수집 { #collection }

같은 컴퓨터의 같은 스냅샷에서 데이터 파일, 인덱스와 모든 매핑 파일을 한 폴더에 모읍니다. 읽을 수 있는 매핑이 하나 이상 필요합니다. 다른 시점의 백업은 다른 페이지를 가리킬 수 있습니다. 리포지토리를 다시 빌드하지 말고 사본을 분석하세요.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Juntei로 분석 { #parsing }

`-d`로 재귀 검색하거나 `-f`로 데이터 파일 하나를 지정합니다. 한 컴퓨터에서 수집한 것이 확실할 때만 `--computer`를 지정합니다. `-o` 없이 `-t`를 지정하면 표준 출력에 씁니다. 파일 출력의 기본값은 CSV이며 여러 줄 스크립트에는 JSONL이 편리합니다.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## 구독 추적 { #subscriptions }

`Binding` 행에서 시작합니다. 같은 호스트와 원본 파일 안에서 `FilterRecordID` 및 `ConsumerRecordID`를 각각 `RecordID`와 대조합니다. 필터는 감시할 조건, 소비자는 수행할 작업을 정의합니다. 감시하는 네임스페이스와 구독을 저장하는 네임스페이스가 다를 수 있습니다.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | 필드 |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

대상이 없거나 원격이거나 여러 개이거나 지원하지 않는 참조도 원문을 보존합니다. 수집 누락으로 대상이 없을 수도 있습니다. 이름이 비슷하다는 이유만으로 연결하거나 다른 사본의 레코드와 연결하지 마세요.

생성자에 개인 대신 관리자 그룹이 기록될 수 있습니다. 생성자, 작업을 실행할 계정, 로그인한 사용자가 서로 다를 수 있습니다.

정상 소프트웨어 목록과 비교하세요. WMI Activity 로그나 Sysmon 이벤트 19~21에서 등록 흔적을 찾습니다. 실행 여부는 Security 4688이나 Sysmon 1 같은 프로세스 생성 기록으로 별도 확인합니다. 추출한 스크립트는 신뢰하지 마세요.

## 출력 필드 { #fields }

| 필드 | 해석 방법 |
| --- | --- |
| `RecordType`, `State` | 행 종류와 디코딩 상태입니다. 클래스는 구조를 정의하고 인스턴스는 값을 담습니다. |
| `Comp`, `CompSource` | 호스트와 이름의 출처입니다. 자동 분석 시 호스트를 식별한 방법을 기록하고, 알 수 없으면 비워 둡니다. |
| `User`, `UserSource`, `CreatorSID` | 생성자 SID와 확인 가능한 알려진 이름입니다. 이름을 확인할 수 없으면 SID를 그대로 표시합니다. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | 네임스페이스, 확인 근거 및 네임스페이스 항목의 전체 하위 경로입니다. |
| `NamespaceOwnerSID`, `NamespaceDACL` | 네임스페이스 보안 설명자 소유자와 기록 순서대로 나열한 임의 액세스 권한입니다. 액세스 마스크는 WMI 권한을 숫자로 표시합니다. 속성에 원본 바이트가 남습니다. |
| `Class`, `SuperClass`, `Name` | 클래스, 부모 클래스와 인스턴스 이름(있는 경우)입니다. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | 필터가 지정한 이벤트 원본, 쿼리 언어, 조건 및 액세스 제한입니다. |
| `ExecutablePath`, `CommandLineTemplate` | 저장된 실행 파일과 명령 템플릿입니다. 인수에는 실행 시 대체되는 값이 있을 수 있습니다. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | 스크립트 엔진, 참조 파일과 인라인 내용입니다. 파일 이름만 있으면 그 내용은 포함되지 않습니다. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | 필터 및 소비자의 원래 참조 경로와 보안 컨텍스트 유지 여부입니다. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | 각 참조의 확인 상태와 대상이 하나일 때 해당 로컬 레코드 ID입니다. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC 헤더 시각입니다. 생성 시각이 아닙니다. [타임라인 처리](#timeline-behavior)를 참조하세요. |
| `Properties` | 클래스에 선언된 속성 형식 또는 인스턴스의 형식별 값입니다. CSV에서는 같은 객체를 셀 하나에 JSON으로 저장합니다. `CIMObjectOffset`은 데이터 영역 안의 위치입니다. 내장 객체는 재귀 디코딩하지 않습니다. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | 상대 원본 경로와 같은 폴더의 관련 파일 이름입니다. 읽을 수 있는 최신 매핑 세대를 선택합니다. |
| `IndexKey`, `IndexPage`, `RecordID` | 인덱스 경로, 논리 인덱스 페이지와 객체 식별자(논리 객체 페이지와 항목 ID)입니다. 원본 파일도 함께 식별에 사용하세요. |
| `LogicalPage`, `Offset`, `Size` | 논리 객체 페이지, 첫 조각의 물리 바이트 오프셋과 인덱스에 기록된 바이트 길이입니다. 뒤따르는 페이지가 연속적이지 않을 수 있습니다. |
| `Problems` | 읽기 또는 디코딩 오류입니다. 값이 없다고 판단하기 전에 확인하세요. |

## 타임라인 처리 { #timeline-behavior }

헤더 시각은 개체를 만들거나 변경한 시각이 아닙니다. Windows 11에서 테스트한 결과, WMI 서비스가 실행되는 동안 기록된 클래스와 인스턴스에는 서비스가 리포지토리를 연 시각에 쓰기마다 100나노초를 더한 값이 기록되었습니다. 서비스 시작 며칠 후에 만든 개체에도 시작 시각이 기록되었습니다. `InstanceTime2UTC`는 인스턴스 클래스의 `ClassTimeUTC`와 같은 값입니다.

`ClassTimeUTC`와 `InstanceTime1UTC`로 알 수 있는 것은 Windows가 그 시각 이후에 개체를 마지막으로 기록했다는 사실뿐입니다. 따라서 `super-timeline`은 WMI 행을 타임라인에 넣지 않고 시각 없는 레코드로 집계합니다. 등록 시점은 WMI Activity 로그나 Sysmon 이벤트 19~21에서 확인하세요.

## 범위와 제한 { #limits }

Juntei는 같은 파일에 있는 개체 맵과 인덱스 맵을 한 쌍으로 사용합니다. 같은 세대의 복사본이 서로 다르면 완전한 쌍을 우선하고, 그다음으로 디코딩한 레코드가 가장 많은 쌍을 선택합니다. 최신 세대에서 개체를 하나도 디코딩할 수 없을 때만 이전 세대를 시도합니다. 읽을 수 없는 매핑 파일이 있어도 결과를 불완전한 것으로 처리합니다. 그 파일의 세대를 알 수 없고 최신 세대일 수 있기 때문입니다. 선택한 파일과 이유는 `MappingFile` 및 `Problems`에서 확인합니다.

Juntei는 복사본을 비교할 때 타임스탬프, 생성자 SID, 네임스페이스 권한을 검사합니다. 레코드 수와 문제 수가 같으면 양쪽 참조를 모두 확인한 바인딩이 많은 복사본을 우선하고, 그다음으로 확인한 참조 대상의 총수를 비교합니다. 그래도 같으면 파일 이름순으로 첫 번째 복사본을 선택하고 동점임을 보고합니다.

`Indexed`는 선택한 인덱스에서 찾았음을 뜻합니다. `IndexWithWarnings`는 리포지토리 문제, `Partial`은 일부 필드만 읽힌 상태, `Undecoded`는 입력이나 객체의 문제를 나타냅니다. 활성 구독인지 삭제된 구독인지는 구별할 수 없습니다.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription)는 삭제 후 남을 수 있는 문자열을 별도로 검색합니다. 리포지토리를 다시 빌드하거나 페이지를 재사용하면 이전 증거가 사라질 수 있습니다. 두 방법 모두 실행 중인 WMI 공급자를 열거하지 않습니다.

64자 식별자를 사용하는 Vista 세대의 2.2 형식을 지원합니다. 이전 XP 형식은 지원하지 않습니다. 인덱스 탐색량과 디코딩 양의 한도는 리포지토리 파일 크기에 따라 늘어나므로 큰 서버 리포지토리도 끝까지 읽습니다. 상속 깊이에도 한도가 있습니다. 한도에 도달하면 출력에 기록합니다.

Windows 7, Windows 10 22H2, Windows 11, Windows Server 2016 및 2019에서 수집한 데이터로 테스트했습니다.

## 추가 자료 { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI 리포지토리](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
